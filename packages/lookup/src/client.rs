use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use homebeats_core::{DomainError, DomainResult};
use reqwest::{StatusCode, redirect};
use rustls::crypto::aws_lc_rs;
use rustls::{ClientConfig, RootCertStore};
use serde::de::DeserializeOwned;

/// Below the server's own deadline for a request.
const TIMEOUT: Duration = Duration::from_secs(15);
/// The Cover Art Archive answers through two redirects.
const MAX_REDIRECTS: usize = 5;
const MAX_JSON_BYTES: usize = 4 * 1024 * 1024;

/// An HTTPS client that names the app, follows few redirects, and reads bounded answers.
pub struct Client(reqwest::Client);

impl Client {
    /// `https_only` is off in tests, whose server is on this machine.
    pub fn new(contact: Option<&str>, https_only: bool) -> DomainResult<Self> {
        let failed = |error| DomainError::internal("lookup.client.build.failed", error);
        let mut roots = RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let tls = ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
            .with_safe_default_protocol_versions()
            .map_err(|error| DomainError::internal("lookup.client.build.failed", error))?
            .with_root_certificates(roots)
            .with_no_client_auth();
        let version = env!("CARGO_PKG_VERSION");
        let agent = match contact {
            Some(contact) => format!("Homebeats/{version} ( {contact} )"),
            None => format!("Homebeats/{version}"),
        };
        reqwest::Client::builder()
            .tls_backend_preconfigured(tls)
            .https_only(https_only)
            .redirect(redirect::Policy::limited(MAX_REDIRECTS))
            .referer(false)
            .timeout(TIMEOUT)
            .user_agent(agent)
            .build()
            .map(Self)
            .map_err(failed)
    }

    pub async fn json<T: DeserializeOwned>(
        &self,
        address: &str,
        query: &[(&str, &str)],
    ) -> DomainResult<Option<T>> {
        let Some(bytes) = self.bytes(address, query, MAX_JSON_BYTES).await? else {
            return Ok(None);
        };
        serde_json::from_slice(&bytes).map(Some).map_err(|error| {
            tracing::warn!(error = %error, "lookup.answer.invalid");
            unavailable()
        })
    }

    /// The answer's body, or `None` when the address holds nothing.
    pub async fn bytes(
        &self,
        address: &str,
        query: &[(&str, &str)],
        limit: usize,
    ) -> DomainResult<Option<Vec<u8>>> {
        let response = self.0.get(address).query(query).send().await;
        let response = response.map_err(failed)?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let mut chunks = response.error_for_status().map_err(failed)?.bytes_stream();
        let mut bytes = Vec::new();
        while let Some(chunk) = chunks.next().await {
            bytes.extend_from_slice(&chunk.map_err(failed)?);
            if bytes.len() > limit {
                tracing::warn!(limit, "lookup.answer.too-large");
                return Err(unavailable());
            }
        }
        Ok(Some(bytes))
    }
}

fn failed(error: reqwest::Error) -> DomainError {
    // Without the address: it carries what the person looked up.
    let error = error.without_url();
    let source = std::error::Error::source(&error).map(ToString::to_string);
    tracing::warn!(error = %error, source, "lookup.request.failed");
    unavailable()
}

fn unavailable() -> DomainError {
    DomainError::business_rule(
        "The music database did not answer. Try again in a moment.",
        "LOOKUP_UNAVAILABLE",
    )
}
