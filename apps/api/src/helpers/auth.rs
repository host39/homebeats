//! The rsauth adapter: the only module that names `rsauth`, so a library upgrade touches one
//! place. See rsauth's `docs/integration.md`.

use std::future::ready;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::extract::{FromRequestParts, Query, Request, State};
use axum::http::Method;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use futures_util::{StreamExt, stream};
use homebeats_core::{
    AccountKeys, Actor, BoxError, DomainError, DomainResult, PlayerPassword, UserId,
};
use homebeats_database::{DbPool, Env};
use homebeats_middleware::HttpError;
use homebeats_security::{MediaTickets, SecretKey};
use jiff::Timestamp;
use rsauth::{
    ACCESS_TOKEN_PREFIX, AuthConfig, AuthError, ConfigError, Principal, Role, RsAuth, Scope, User,
    bearer,
};
use serde::Deserialize;
use tokio_util::sync::CancellationToken;
use utoipa_axum::router::OpenApiRouter;

/// How often expired sessions and stale sign-in failures are deleted.
const PURGE_INTERVAL: Duration = Duration::from_secs(60 * 60);

/// rsauth's settings from the `AUTH_*` variables (`docs/env.md`).
#[derive(Clone, Debug)]
pub struct IdentityConfig(AuthConfig);

impl IdentityConfig {
    /// Fails with the name of every variable that is invalid or has no effect. Personal access
    /// tokens are on unless `AUTH_ACCESS_TOKENS` says otherwise: the MCP server and scripts sign
    /// in with them. So is the vault unless `AUTH_VAULT` says otherwise: play histories need its
    /// key.
    pub fn parse(env: &Env) -> Result<Self, Vec<String>> {
        let mut variables = env.vars().clone();
        for wanted in ["AUTH_ACCESS_TOKENS", "AUTH_VAULT"] {
            if env.get(wanted).is_none() {
                variables.insert(wanted.to_owned(), "true".to_owned());
            }
        }
        let config = AuthConfig::parse(&variables).map_err(names)?;
        // rsauth's Postgres storage needs it, and would only say so once the server starts.
        if config.encryption().is_none() {
            return Err(vec!["AUTH_ENCRYPTION_KEY".to_owned()]);
        }
        Ok(Self(config))
    }
}

/// The names in `error`, and why a setting has no effect.
fn names(error: ConfigError) -> Vec<String> {
    let invalid = error.fields.into_iter().map(str::to_owned);
    let ignored = error.ignored.into_iter().map(|setting| {
        let reason = match setting.closest {
            Some(closest) => format!("unknown, did you mean {closest}?"),
            None => "nothing enabled uses it".to_owned(),
        };
        format!("{} ({reason})", setting.name)
    });
    invalid.chain(ignored).collect()
}

/// New values for every secret the server needs, as lines of an environment file.
pub fn generate_secrets() -> String {
    format!(
        "SECRET_KEY={}\nAUTH_ENCRYPTION_KEY={}\nAUTH_OPAQUE_SETUP={}",
        SecretKey::generate(),
        SecretKey::generate(),
        rsauth::opaque::generate_setup()
    )
}

/// rsauth on the application's database. Cheap to clone.
#[derive(Clone, Debug)]
pub struct Identity(RsAuth);

impl Identity {
    /// Checks that the `auth` schema is migrated. While no administrator exists and
    /// `AUTH_SETUP_TOKEN` is unset, logs a setup token (`rsauth.setup.token-issued`).
    pub async fn start(pool: DbPool, config: &IdentityConfig) -> Result<Self, BoxError> {
        let auth = RsAuth::builder()
            .pool(pool)
            .config(config.0.clone())
            .build()
            .await?;
        Ok(Self(auth))
    }

    /// rsauth's own routes: `/auth/*` and `/admin/*`.
    pub fn router<S: Clone + Send + Sync + 'static>(&self) -> OpenApiRouter<S> {
        self.0.router()
    }

    /// Deletes expired sessions and stale records every hour until `shutdown`.
    pub async fn purge(self, shutdown: CancellationToken) {
        let mut hourly = tokio::time::interval(PURGE_INTERVAL);
        loop {
            tokio::select! {
                () = shutdown.cancelled() => return,
                _ = hourly.tick() => {}
            }
            if let Err(error) = self.0.service().purge().await {
                tracing::warn!(error = %error, "api.auth.purge.failed");
            }
        }
    }

    /// The caller behind an `Authorization` header: a session, or an access token whose scope
    /// covers the method.
    async fn verify(&self, header: Option<&str>, method: &Method) -> Result<Caller, AuthError> {
        let token = header.and_then(bearer).ok_or(AuthError::Unauthorized)?;
        let principal = if token.starts_with(ACCESS_TOKEN_PREFIX) {
            let scope = if method.is_safe() {
                Scope::Read
            } else {
                Scope::Write
            };
            let tokens = self.0.access_tokens().ok_or(AuthError::Unauthorized)?;
            tokens.verify(token, scope).await?
        } else {
            self.0.service().verify(token).await?
        };
        Ok(Caller(actor(&principal)))
    }

    /// The name an account signs in with.
    pub async fn username(&self, account: UserId) -> DomainResult<String> {
        let user = self.0.service().user(rsauth::UserId::from(account.0)).await;
        let user = user.map_err(|error| DomainError::internal("api.auth.user.failed", error))?;
        let user = user.ok_or_else(|| DomainError::not_found("Account", account.0))?;
        Ok(user.username.to_string())
    }

    /// The caller for a link that an account made earlier, while the account is active.
    pub async fn active(&self, account: UserId) -> DomainResult<Option<Caller>> {
        known(self.holder(account, User::is_active).await)
    }

    /// The caller behind a player's password, while the account is active. A password from before
    /// the account's password was changed or recovered no longer counts.
    pub async fn admitted(&self, password: &PlayerPassword) -> DomainResult<Option<Caller>> {
        let admits = |user: &User| user.admits(password.created_at);
        known(self.holder(password.user_id, admits).await)
    }

    /// The caller behind a personal access token that a player sends as its API key.
    pub async fn api_key(&self, key: &str, writes: bool) -> DomainResult<Option<Caller>> {
        if !key.starts_with(ACCESS_TOKEN_PREFIX) {
            return Ok(None);
        }
        let method = if writes { Method::POST } else { Method::GET };
        known(self.verify(Some(&format!("Bearer {key}")), &method).await)
    }

    /// The caller for an account that passes the check.
    async fn holder(
        &self,
        account: UserId,
        admits: impl FnOnce(&User) -> bool,
    ) -> Result<Caller, AuthError> {
        let user = self
            .0
            .service()
            .user(rsauth::UserId::from(account.0))
            .await?;
        let user = user.filter(admits).ok_or(AuthError::Unauthorized)?;
        Ok(Caller(Actor {
            user_id: account,
            manages_library: user.role >= Role::Manager,
        }))
    }
}

#[async_trait]
impl AccountKeys for Identity {
    async fn admit(&self, account: UserId, kid: &str) -> DomainResult<()> {
        let status = match self.0.vault() {
            Some(vault) => vault
                .status(rsauth::UserId::from(account.0))
                .await
                .map_err(|error| DomainError::internal("api.auth.vault.failed", error))?,
            None => None,
        };
        rsauth::admit(status.as_ref(), Some(kid))
            .map_err(|refusal| DomainError::business_rule(refusal.to_string(), refusal.code()))
    }
}

/// Tells a refused caller (`None`) from a check that failed.
fn known(result: Result<Caller, AuthError>) -> DomainResult<Option<Caller>> {
    match result {
        Ok(caller) => Ok(Some(caller)),
        Err(error @ AuthError::Internal { .. }) => {
            Err(DomainError::internal("api.auth.verify.failed", error))
        }
        Err(_) => Ok(None),
    }
}

fn actor(principal: &Principal) -> Actor {
    Actor {
        user_id: UserId(principal.user_id.as_uuid()),
        manages_library: principal.has_role(Role::Manager),
    }
}

/// The signed-in caller, for handlers behind [`guard`] or [`media_guard`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Caller(pub Actor);

impl<S: Send + Sync> FromRequestParts<S> for Caller {
    type Rejection = HttpError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts.extensions.get::<Self>().copied().ok_or_else(|| {
            DomainError::internal("api.auth.guard.missing", "the route has no guard").into()
        })
    }
}

/// The session or access token of a request behind [`guard`].
pub struct Token(pub String);

impl<S: Send + Sync> FromRequestParts<S> for Token {
    type Rejection = HttpError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(bearer)
            .map(|token| Self(token.to_owned()))
            .ok_or_else(|| {
                DomainError::internal("api.auth.guard.missing", "the route has no guard").into()
            })
    }
}

/// Refuses access tokens, for what must not outlive the token that made it.
pub struct SignedIn;

impl<S: Send + Sync> FromRequestParts<S> for SignedIn {
    type Rejection = HttpError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Token(token) = Token::from_request_parts(parts, state).await?;
        if token.starts_with(ACCESS_TOKEN_PREFIX) {
            return Err(DomainError::forbidden(
                "An access token cannot do this. Sign in with your account.",
            )
            .into());
        }
        Ok(Self)
    }
}

/// Answers `401` without a valid session or access token.
pub async fn guard(State(identity): State<Identity>, request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let caller = identity.verify(authorization(&request), &method).await;
    enter_until_read(identity, caller, method, request, next).await
}

/// Whether the caller's token may change things. Set by [`mcp_guard`].
#[derive(Clone, Copy, Debug)]
pub struct MayWrite(pub bool);

/// [`guard`] for the MCP route, which gets reads and writes by `POST`: a token that may only read
/// comes in, and the tools that write check [`MayWrite`].
pub async fn mcp_guard(
    State(identity): State<Identity>,
    mut request: Request,
    next: Next,
) -> Response {
    let token = authorization(&request);
    let writer = identity.verify(token, &Method::POST).await;
    let (caller, needed) = match writer {
        Err(AuthError::Internal { .. }) | Ok(_) => (writer, Method::POST),
        Err(_) => (identity.verify(token, &Method::GET).await, Method::GET),
    };
    let may_write = MayWrite(needed == Method::POST);
    request.extensions_mut().insert(may_write);
    enter_until_read(identity, caller, needed, request, next).await
}

#[derive(Deserialize)]
struct TicketQuery {
    ticket: Option<String>,
}

/// [`guard`] that also takes a media ticket from the query, which counts as long as the session or
/// access token it was made with.
pub async fn media_guard(
    State((identity, tickets)): State<(Identity, MediaTickets)>,
    request: Request,
    next: Next,
) -> Response {
    let ticket = Query::<TicketQuery>::try_from_uri(request.uri())
        .ok()
        .and_then(|Query(query)| query.ticket);
    let caller = match ticket {
        Some(ticket) => match tickets.open(&ticket, Timestamp::now()) {
            Some(token) => {
                let header = format!("Bearer {token}");
                identity.verify(Some(&header), request.method()).await
            }
            None => Err(AuthError::Unauthorized),
        },
        None => {
            identity
                .verify(authorization(&request), request.method())
                .await
        }
    };
    enter(caller, request, next).await
}

fn authorization(request: &Request) -> Option<&str> {
    request.headers().get(AUTHORIZATION)?.to_str().ok()
}

/// Why a body did not end well.
type Refused = Arc<Mutex<Option<AuthError>>>;

/// [`enter`] for requests that may change something. A client chooses when its body arrives, so
/// the token is checked again at the end of the body. When it is no longer good for `needed`, the
/// body breaks off, so that no handler can use it.
async fn enter_until_read(
    identity: Identity,
    caller: Result<Caller, AuthError>,
    needed: Method,
    request: Request,
    next: Next,
) -> Response {
    let refused = Refused::default();
    let reason = Arc::clone(&refused);
    let header = authorization(&request).map(str::to_owned);
    let check = async move {
        let error = identity.verify(header.as_deref(), &needed).await.err()?;
        let broken = axum::Error::new(error.to_string());
        *reason.lock().unwrap_or_else(PoisonError::into_inner) = Some(error);
        Some(Err(broken))
    };
    let request = request.map(|body| {
        let check = stream::once(check).filter_map(ready);
        Body::from_stream(body.into_data_stream().chain(check))
    });
    let response = enter(caller, request, next).await;
    let error = refused
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    match error {
        Some(error) => rsauth::HttpError::from(error).into_response(),
        None => response,
    }
}

async fn enter(caller: Result<Caller, AuthError>, mut request: Request, next: Next) -> Response {
    match caller {
        Ok(caller) => {
            request.extensions_mut().insert(caller);
            next.run(request).await
        }
        // rsauth's answer has the same error body as every other route.
        Err(error) => rsauth::HttpError::from(error).into_response(),
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use homebeats_database::Env;
    use rsauth::base64url;
    use rsauth::opaque::{Login, Registration};
    use rsauth::testing::{Fakes, SERVER};
    use rsauth::vault::{Keys, OsRandom, RecoveryKey, new_id};
    use rsauth::{AuthConfig, ClientInfo, NewAccessToken, RsAuth, Scope, bind_to_server};

    use crate::helpers::auth::{Identity, IdentityConfig};

    pub const ENCRYPTION_KEY: &str = "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc";
    const SETUP_TOKEN: &str = "test-setup-token-0123456789";
    const PASSWORD: &str = "correct horse battery staple";

    pub fn opaque_setup() -> String {
        rsauth::opaque::generate_setup()
    }

    pub fn config() -> IdentityConfig {
        IdentityConfig::parse(&Env::from([
            ("AUTH_OPAQUE_SETUP", opaque_setup().as_str()),
            ("AUTH_ENCRYPTION_KEY", ENCRYPTION_KEY),
            ("AUTH_SETUP_TOKEN", SETUP_TOKEN),
            ("AUTH_REGISTRATION", "open"),
            ("AUTH_PUBLIC_URL", SERVER),
        ]))
        .expect("valid auth settings")
    }

    /// rsauth in memory, for tests that need no Postgres.
    pub async fn identity() -> Identity {
        let config = AuthConfig::builder()
            .public_url(SERVER)
            .opaque_setup(Fakes::SETUP)
            .build()
            .expect("valid auth config");
        let auth = RsAuth::builder()
            .ports(Fakes::new().ports())
            .config(config)
            .build()
            .await
            .expect("rsauth on fakes");
        Identity(auth)
    }

    /// Creates an account and returns its session token. The first one is the administrator.
    pub async fn register(identity: &Identity, username: &str) -> String {
        let opaque = identity.0.opaque().expect("password sign-in is on");
        let (registration, request) = Registration::start(PASSWORD).expect("started");
        let step = opaque
            .register_start(username, &request)
            .await
            .expect("answered");
        let record = registration
            .finish(PASSWORD, &step.response)
            .expect("finished");
        let signed_in = opaque
            .register_finish(
                step.token.expose(),
                username,
                Some(SETUP_TOKEN),
                &record.upload,
                &ClientInfo::default(),
            )
            .await
            .expect("registered");
        signed_in.token.expose().to_owned()
    }

    /// A read-only personal access token of the account behind `session`.
    pub async fn read_token(identity: &Identity, session: &str) -> String {
        access_token(identity, session, vec![Scope::Read]).await
    }

    /// A personal access token of the account behind `session`.
    pub async fn access_token(identity: &Identity, session: &str, scopes: Vec<Scope>) -> String {
        let principal = identity
            .0
            .service()
            .verify(session)
            .await
            .expect("signed in");
        let tokens = identity.0.access_tokens().expect("access tokens are on");
        let created = tokens
            .create(&principal, NewAccessToken::new("test", scopes, 1))
            .await
            .expect("created");
        created.token.expose().to_owned()
    }

    /// The body that turns encryption on, as an app sends it to `/api/auth/vault`.
    pub fn new_vault() -> serde_json::Value {
        let keys = Keys::generate(&mut OsRandom);
        let recovery_key = RecoveryKey::generate(&mut OsRandom);
        let slot = keys
            .recovery(
                &mut OsRandom,
                &new_id(&mut OsRandom),
                "Recovery Key",
                &recovery_key,
            )
            .expect("wrapped");
        let vault = keys.create(vec![slot], 1).expect("sealed");
        serde_json::to_value(vault).expect("json")
    }

    /// Signs a session out.
    pub async fn sign_out(identity: &Identity, session: &str) {
        let principal = identity.0.service().verify(session).await;
        let principal = principal.expect("signed in");
        let sessions = identity.0.sessions().expect("sessions are on");
        sessions.logout(&principal).await.expect("signed out");
    }

    /// Resets the password of `username`, as an administrator would, and signs in with a new one.
    pub async fn reset_password(
        identity: &Identity,
        administrator: &str,
        session: &str,
        username: &str,
    ) -> String {
        let service = identity.0.service();
        let actor = service.verify(administrator).await.expect("signed in");
        let account = service.verify(session).await.expect("signed in");
        let admin = identity.0.admin();
        let enrollment = admin.enroll(&actor, account.user_id).await.expect("reset");
        let opaque = identity.0.opaque().expect("password sign-in is on");
        let (registration, request) = Registration::start(PASSWORD).expect("started");
        let step = opaque
            .enroll_start(enrollment.token.expose(), &request)
            .await
            .expect("answered");
        let record = registration
            .finish(PASSWORD, &step.response)
            .expect("finished");
        opaque
            .enroll_finish(step.token.expose(), &record.upload)
            .await
            .expect("enrolled");
        sign_in(identity, username).await
    }

    /// Another session of `username`.
    pub async fn sign_in(identity: &Identity, username: &str) -> String {
        let opaque = identity.0.opaque().expect("password sign-in is on");
        let client = ClientInfo::default();
        let (login, request) = Login::start(PASSWORD).expect("started");
        let step = opaque
            .login_start(username, &request, &client)
            .await
            .expect("answered");
        let proof = login.finish(PASSWORD, &step.response).expect("finished");
        let server_proof = bind_to_server(SERVER, &base64url::encode(&proof.session_key));
        let outcome = opaque
            .login_finish(
                step.token.expose(),
                &proof.finalization,
                &server_proof,
                &client,
            )
            .await
            .expect("signed in");
        let signed_in = outcome.session().expect("no second step");
        signed_in.token.expose().to_owned()
    }

    /// Disables an account, as an administrator would.
    pub async fn disable(identity: &Identity, administrator: &str, session: &str) {
        let service = identity.0.service();
        let actor = service.verify(administrator).await.expect("signed in");
        let account = service.verify(session).await.expect("signed in");
        let changes = rsauth::UserChanges::default().disabled(true);
        identity
            .0
            .admin()
            .update(&actor, account.user_id, changes)
            .await
            .expect("disabled");
    }
}
