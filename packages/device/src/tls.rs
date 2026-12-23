use std::sync::Arc;
use std::time::Duration;

use rustls::crypto::aws_lc_rs;
use rustls::{ClientConfig, RootCertStore};

use crate::StartError;

/// A server at home answers at once. Longer means that it is out of reach.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// Phones change networks, which breaks open connections without a word.
const IDLE_TIMEOUT: Duration = Duration::from_secs(20);

pub fn client() -> Result<reqwest::Client, StartError> {
    let tls = ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots())
        .with_no_client_auth();
    Ok(reqwest::Client::builder()
        .tls_backend_preconfigured(tls)
        .connect_timeout(CONNECT_TIMEOUT)
        .pool_idle_timeout(IDLE_TIMEOUT)
        // A redirect would send the person's token somewhere they did not choose.
        .redirect(reqwest::redirect::Policy::none())
        .referer(false)
        .user_agent(concat!("Homebeats/", env!("CARGO_PKG_VERSION")))
        .build()?)
}

/// The public authorities, and on computers the ones of the system.
fn roots() -> RootCertStore {
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
    roots
}
