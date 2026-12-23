use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use homebeats_core::{DomainError, DomainResult};
use jiff::{SignedDuration, Timestamp};

use crate::secret_key::SecretKey;

const LIFETIME: SignedDuration = SignedDuration::from_hours(12);
const NONCE_BYTES: usize = 24;
const END_BYTES: usize = 8;

/// A ticket for the media routes, which players load by address and so without headers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MediaTicket {
    pub text: String,
    pub expires_at: Timestamp,
}

/// Makes and opens media tickets. A ticket holds the session or access token it was made with,
/// sealed with XChaCha20-Poly1305. The caller checks that token on every use, so a ticket ends
/// with it.
#[derive(Clone)]
pub struct MediaTickets {
    key: [u8; 32],
}

impl MediaTickets {
    pub fn new(secret: &SecretKey) -> Self {
        Self {
            key: secret.derive("homebeats media ticket"),
        }
    }

    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new(&self.key.into())
    }

    pub fn issue(&self, token: &str, now: Timestamp) -> DomainResult<MediaTicket> {
        let expires_at = now + LIFETIME;
        let content = [&expires_at.as_second().to_be_bytes(), token.as_bytes()].concat();
        let mut nonce = [0; NONCE_BYTES];
        getrandom::fill(&mut nonce).expect("the system has randomness");
        let sealed = self
            .cipher()
            .encrypt(&XNonce::from(nonce), content.as_slice())
            .map_err(|error| {
                DomainError::internal("security.ticket.seal.failed", error.to_string())
            })?;
        Ok(MediaTicket {
            text: URL_SAFE_NO_PAD.encode([nonce.as_slice(), &sealed].concat()),
            expires_at,
        })
    }

    /// The token behind a genuine ticket that has not ended.
    pub fn open(&self, ticket: &str, now: Timestamp) -> Option<String> {
        let bytes = URL_SAFE_NO_PAD.decode(ticket).ok()?;
        let (nonce, sealed) = bytes.split_first_chunk::<NONCE_BYTES>()?;
        let content = self.cipher().decrypt(&XNonce::from(*nonce), sealed).ok()?;
        let (end, token) = content.split_first_chunk::<END_BYTES>()?;
        if now.as_second() >= i64::from_be_bytes(*end) {
            return None;
        }
        String::from_utf8(token.to_vec()).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tickets(byte: u8) -> MediaTickets {
        let key = SecretKey::parse(&URL_SAFE_NO_PAD.encode([byte; 32])).expect("valid key");
        MediaTickets::new(&key)
    }

    #[test]
    fn a_ticket_holds_its_token_until_it_ends() {
        let now = Timestamp::UNIX_EPOCH;
        let ticket = tickets(1).issue("secret", now).expect("sealed");
        assert_eq!(
            tickets(1).open(&ticket.text, now).as_deref(),
            Some("secret")
        );
        assert_eq!(tickets(1).open(&ticket.text, ticket.expires_at), None);
        assert_eq!(
            tickets(2).open(&ticket.text, now),
            None,
            "another server's key"
        );
    }

    #[test]
    fn refuses_changed_and_malformed_tickets() {
        let now = Timestamp::UNIX_EPOCH;
        let ticket = tickets(1).issue("secret", now).expect("sealed");
        let mut bytes = URL_SAFE_NO_PAD.decode(&ticket.text).expect("base64");
        bytes[NONCE_BYTES] ^= 1;
        assert_eq!(tickets(1).open(&URL_SAFE_NO_PAD.encode(bytes), now), None);
        for bad in ["", "AAAA", "%%%"] {
            assert_eq!(tickets(1).open(bad, now), None);
        }
    }
}
