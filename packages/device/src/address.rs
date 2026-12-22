//! The server's address as people type it.

use std::net::{IpAddr, Ipv4Addr};

use homebeats_core::{DomainError, DomainResult};
use reqwest::Url;

/// `scheme://host:port`. Without a scheme, `http` is only taken for places in the own network.
pub fn parse(text: &str) -> DomainResult<String> {
    let invalid = || {
        DomainError::validation("Enter an address such as https://music.example.com.")
            .with_field("address")
    };
    let text = text.trim();
    let url = if text.contains("://") {
        Url::parse(text)
    } else {
        Url::parse(&format!("http://{text}")).and_then(|url| {
            if url.host_str().is_some_and(is_nearby) {
                Ok(url)
            } else {
                Url::parse(&format!("https://{text}"))
            }
        })
    };
    let url = url.map_err(|_| invalid())?;
    let plain = url.username().is_empty() && url.password().is_none();
    if !plain || !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err(invalid());
    }
    Ok(url.origin().ascii_serialization())
}

fn is_nearby(host: &str) -> bool {
    let address = host.trim_matches(['[', ']']);
    match address.parse() {
        Ok(IpAddr::V4(address)) => {
            address.is_private()
                || address.is_loopback()
                || address.is_link_local()
                || is_shared(address)
        }
        Ok(IpAddr::V6(address)) => address.is_loopback() || address.is_unique_local(),
        Err(_) => {
            !host.contains('.')
                || [".local", ".lan", ".home.arpa", ".internal"]
                    .iter()
                    .any(|end| host.ends_with(end))
        }
    }
}

/// `100.64.0.0/10`, which private networks such as Tailscale use.
fn is_shared(address: Ipv4Addr) -> bool {
    let [first, second, ..] = address.octets();
    first == 100 && second & 0b1100_0000 == 64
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
            ("192.168.1.10:3000", "http://192.168.1.10:3000"),
            ("100.100.1.2:3000", "http://100.100.1.2:3000"),
            ("[fd00::1]:3000", "http://[fd00::1]:3000"),
            ("nas:3000", "http://nas:3000"),
            ("nas.local", "http://nas.local"),
            ("8.8.8.8", "https://8.8.8.8"),
            ("http://music.example.com:80", "http://music.example.com"),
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
            "https://me:pass@example.com",
            "a b",
        ] {
            assert!(parse(typed).is_err(), "{typed}");
        }
    }
}
