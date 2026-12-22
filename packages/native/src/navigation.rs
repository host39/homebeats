//! The window only shows the app. Everything else on the web opens in the browser, so that no
//! other page learns the device's address.

use tauri::{AppHandle, Runtime, Url};
use tauri_plugin_opener::OpenerExt;

use crate::origins;

/// Whether the window may go to `url`.
pub fn decide<R: Runtime>(app: &AppHandle<R>, url: &Url) -> bool {
    if is_app(url, &origins(app)) {
        return true;
    }
    if matches!(url.scheme(), "http" | "https")
        && let Err(error) = app.opener().open_url(url.as_str(), None::<&str>)
    {
        tracing::warn!(error = %error, "native.link.open.failed");
    }
    false
}

fn is_app(url: &Url, origins: &[String]) -> bool {
    let place = |url: &Url| {
        let host = url.host_str().map(str::to_owned);
        (url.scheme().to_owned(), host, url.port_or_known_default())
    };
    origins
        .iter()
        .filter_map(|origin| Url::parse(origin).ok())
        .any(|origin| place(&origin) == place(url))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_bundle_opens_in_the_window() {
        let origins = [
            "tauri://localhost".to_owned(),
            "http://tauri.localhost".to_owned(),
        ];
        let opens = |url: &str| is_app(&Url::parse(url).expect("an address"), &origins);
        for url in ["tauri://localhost/albums?x=1#a", "http://tauri.localhost/"] {
            assert!(opens(url), "{url}");
        }
        for url in [
            "https://tauri.localhost/",
            "http://tauri.localhost:81/",
            "http://tauri.localhost.example.com/",
            "tauri://example.com/",
            "http://127.0.0.1:3000/",
            "data:text/html,x",
        ] {
            assert!(!opens(url), "{url}");
        }
    }
}
