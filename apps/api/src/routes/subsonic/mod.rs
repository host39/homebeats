//! The Subsonic protocol with the OpenSubsonic additions, for music players of other makers. See
//! `docs/subsonic.md`.

mod answer;
mod browse;
mod items;
mod media;
mod parameters;
mod playlists;

use axum::Form;
use axum::extract::{DefaultBodyLimit, FromRequest, Query, Request, State};
use axum::http::Method;
use axum::http::header::CONTENT_TYPE;
use axum::response::Response;
use axum::routing::any;
use homebeats_core::{Actor, ScanService};
use homebeats_middleware::PathParams;
use utoipa_axum::router::OpenApiRouter;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::helpers::library::scan;
use crate::routes::subsonic::answer::{Element, Failure, Format, respond};
use crate::routes::subsonic::parameters::{Credentials, Parameters};

/// Room for a playlist of the largest size in one form.
const MAX_FORM_BYTES: usize = 2 * 1024 * 1024;

/// One signed-in request.
struct Call {
    state: AppState,
    actor: Actor,
    parameters: Parameters,
}

type Answer = Result<Element, Failure>;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .route("/{method}", any(handle))
        .layer(DefaultBodyLimit::max(MAX_FORM_BYTES))
}

async fn handle(
    State(state): State<AppState>,
    PathParams(method): PathParams<String>,
    request: Request,
) -> Response {
    let method = method.strip_suffix(".view").unwrap_or(&method).to_owned();
    let (parameters, request) = match read(request).await {
        Ok(read) => read,
        Err(failure) => return respond(Format::default(), Err(failure)),
    };
    let format = parameters.format();
    // Players ask this before they sign in, to learn how they can.
    if method == "getOpenSubsonicExtensions" {
        return respond(format, Ok(extensions()));
    }
    let actor = match sign_in(&state, &method, &parameters).await {
        Ok(actor) => actor,
        Err(failure) => return respond(format, Err(failure)),
    };
    let call = Call {
        state,
        actor,
        parameters,
    };
    let sent = match method.as_str() {
        "stream" => media::stream(&call, request).await,
        "download" => media::download(&call, request).await,
        "getCoverArt" => media::cover_art(&call).await,
        _ => return respond(format, answer(&method, &call).await),
    };
    sent.unwrap_or_else(|failure| respond(format, Err(failure)))
}

/// The parameters, and the request for handlers that read its headers.
async fn read(request: Request) -> Result<(Parameters, Request), Failure> {
    let unreadable = || Failure::new(0, "The parameters could not be read.");
    let Query(mut pairs) =
        Query::<Vec<(String, String)>>::try_from_uri(request.uri()).map_err(|_| unreadable())?;
    let form = request.headers().get(CONTENT_TYPE).is_some_and(|kind| {
        kind.as_bytes()
            .starts_with(b"application/x-www-form-urlencoded")
    });
    if request.method() != Method::POST || !form {
        return Ok((Parameters(pairs), request));
    }
    let (mut parts, body) = request.into_parts();
    let request = Request::from_parts(parts.clone(), body);
    let Form(sent) = Form::<Vec<(String, String)>>::from_request(request, &())
        .await
        .map_err(|_| unreadable())?;
    pairs.extend(sent);
    // From here on the form is like a query, and files are only sent for GET.
    parts.method = Method::GET;
    Ok((
        Parameters(pairs),
        Request::from_parts(parts, axum::body::Body::empty()),
    ))
}

async fn sign_in(
    state: &AppState,
    method: &str,
    parameters: &Parameters,
) -> Result<Actor, Failure> {
    let (caller, refused) = match parameters.credentials()? {
        Credentials::ApiKey(key) => {
            let caller = state.identity.api_key(key, changes(method)).await?;
            (caller, Failure::new(44, "This API key is not valid."))
        }
        Credentials::Player { username, proof } => {
            let caller = match state.players.verify(username, &proof).await? {
                Some(password) => state.identity.admitted(&password).await?,
                None => None,
            };
            let message = "Wrong username or password. Use the player password from Homebeats.";
            (caller, Failure::new(40, message))
        }
    };
    caller.map(|Caller(actor)| actor).ok_or(refused)
}

/// Whether a call needs an access token that may write.
fn changes(method: &str) -> bool {
    matches!(
        method,
        "createPlaylist" | "updatePlaylist" | "deletePlaylist" | "startScan"
    )
}

async fn answer(method: &str, call: &Call) -> Answer {
    match method {
        // Homebeats keeps no play counts, and players repeat a report until it is taken.
        "ping" | "scrobble" => Ok(Element::new()),
        "getLicense" => Ok(Element::new().one("license", Element::new().set("valid", true))),
        "tokenInfo" => token_info(call).await,
        "getUser" => user(call).await,
        "getScanStatus" => scan_status(call).await,
        "startScan" => start_scan(call).await,
        _ => {
            if let Some(answer) = browse::answer(method, call).await {
                return answer;
            }
            if let Some(answer) = playlists::answer(method, call).await {
                return answer;
            }
            nothing_kept(method)
                .ok_or_else(|| Failure::new(0, format!("Homebeats does not support {method}.")))
        }
    }
}

/// Empty answers for lists Homebeats does not keep, so that players show them as empty and not
/// as broken.
fn nothing_kept(method: &str) -> Option<Element> {
    let (name, list) = match method {
        "getStarred" => ("starred", "song"),
        "getStarred2" => ("starred2", "song"),
        "getNowPlaying" => ("nowPlaying", "entry"),
        "getTopSongs" => ("topSongs", "song"),
        "getSimilarSongs" => ("similarSongs", "song"),
        "getSimilarSongs2" => ("similarSongs2", "song"),
        "getBookmarks" => ("bookmarks", "bookmark"),
        "getShares" => ("shares", "share"),
        "getPodcasts" => ("podcasts", "channel"),
        "getNewestPodcasts" => ("newestPodcasts", "episode"),
        "getInternetRadioStations" => ("internetRadioStations", "internetRadioStation"),
        "getArtistInfo" => return Some(Element::new().one("artistInfo", Element::new())),
        "getArtistInfo2" => return Some(Element::new().one("artistInfo2", Element::new())),
        "getAlbumInfo" | "getAlbumInfo2" => {
            return Some(Element::new().one("albumInfo", Element::new()));
        }
        _ => return None,
    };
    Some(Element::new().one(name, Element::new().many(list, [])))
}

fn extensions() -> Element {
    let extension = |name| {
        // Version numbers are a plain list, which only JSON can say in one field.
        Element::new().set("name", name).set("versions", vec![1])
    };
    let names = ["apiKeyAuthentication", "formPost", "songLyrics"];
    Element::new().many("openSubsonicExtensions", names.map(extension))
}

async fn token_info(call: &Call) -> Answer {
    let username = call.state.identity.username(call.actor.user_id).await?;
    Ok(Element::new().one("tokenInfo", Element::new().set("username", username)))
}

async fn user(call: &Call) -> Answer {
    let username = call.state.identity.username(call.actor.user_id).await?;
    if call
        .parameters
        .get("username")
        .is_some_and(|asked| !asked.eq_ignore_ascii_case(&username))
    {
        return Err(Failure::new(50, "You can only read your own account."));
    }
    let user = Element::new()
        .set("username", username)
        .set("scrobblingEnabled", false)
        .set("adminRole", call.actor.manages_library)
        .set("settingsRole", false)
        .set("downloadRole", true)
        .set("uploadRole", false)
        .set("playlistRole", true)
        .set("coverArtRole", false)
        .set("commentRole", false)
        .set("podcastRole", false)
        .set("streamRole", true)
        .set("jukeboxRole", false)
        .set("shareRole", false)
        .set("videoConversionRole", false);
    Ok(Element::new().one("user", user))
}

async fn scan_status(call: &Call) -> Answer {
    let summary = call.state.library.summary().await?;
    let status = Element::new()
        .set("scanning", call.state.scans.status().running)
        .set("count", summary.track_count);
    Ok(Element::new().one("scanStatus", status))
}

async fn start_scan(call: &Call) -> Answer {
    ScanService::authorize(call.actor)?;
    let scans = call.state.scans.clone();
    tokio::spawn(async move { scan(&scans).await });
    scan_status(call).await
}

#[cfg(test)]
mod tests;
