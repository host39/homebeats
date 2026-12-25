//! The server's address as people type it.

use std::net::IpAddr;

use homebeats_core::{DomainError, DomainResult};
use reqwest::Url;

/// `scheme://host:port`. Nobody can sign in over plain `http`, except to a server on this device.
pub fn parse(text: &str) -> DomainResult<String> {
    let refused = |message| DomainError::validation(message).with_field("address");
    let invalid = || refused("Enter an address such as https://music.example.com.");
    let text = text.trim();
    let url = if text.contains("://") {
        Url::parse(text)
    } else {
        Url::parse(&format!("https://{text}")).and_then(|url| {
            if is_here(&url) {
                Url::parse(&format!("http://{text}"))
            } else {
                Ok(url)
            }
        })
    };
    let url = url.map_err(|_| invalid())?;
    let plain = url.username().is_empty() && url.password().is_none();
    if !plain || !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err(invalid());
    }
    if url.scheme() == "http" && !is_here(&url) {
        return Err(refused("The address must begin with https://."));
    }
    Ok(url.origin().ascii_serialization())
}

fn is_here(url: &Url) -> bool {
    let host = url.host_str().unwrap_or_default();
    let address = host.trim_matches(['[', ']']).parse::<IpAddr>();
    host == "localhost" || address.is_ok_and(|address| address.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completes_what_people_type() {
        for (typed, address) in [
            ("music.example.com", "https://music.example.com"),
            (
                " https://music.example.com/albums?x=1 ",
                "https://music.example.com",
            ),
            ("nas:3000", "https://nas:3000"),
            ("192.168.1.10", "https://192.168.1.10"),
            ("127.0.0.1:3000", "http://127.0.0.1:3000"),
            ("localhost:3000", "http://localhost:3000"),
            ("http://[::1]:3000", "http://[::1]:3000"),
        ] {
            assert_eq!(parse(typed).expect("an address"), address, "{typed}");
        }
    }

    #[test]
    fn refuses_what_is_no_server() {
        for typed in [
            "",
            "   ",
            "ftp://example.com",
            "http://music.example.com",
            "http://192.168.1.10:3000",
            "https://me:pass@example.com",
            "a b",
        ] {
            assert!(parse(typed).is_err(), "{typed}");
        }
    }
}
