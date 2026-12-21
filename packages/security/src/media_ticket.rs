use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::Mac;
use homebeats_core::UserId;
use jiff::{SignedDuration, Timestamp};
use uuid::Uuid;

use crate::secret_key::{SecretKey, signer};

const LIFETIME: SignedDuration = SignedDuration::from_hours(12);
const ACCOUNT_BYTES: usize = 16;
const CLAIM_BYTES: usize = ACCOUNT_BYTES + 8;

/// A ticket for the media routes, which players load by address and so without headers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MediaTicket {
    pub text: String,
    pub expires_at: Timestamp,
}

/// Signs and checks media tickets. A ticket names an account and an end; the caller still
/// checks that the account is active.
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

    pub fn issue(&self, account: UserId, now: Timestamp) -> MediaTicket {
        let expires_at = now + LIFETIME;
        let mut bytes = account.0.as_bytes().to_vec();
        bytes.extend_from_slice(&expires_at.as_second().to_be_bytes());
        let mut mac = signer(&self.key);
        mac.update(&bytes);
        bytes.extend_from_slice(&mac.finalize().into_bytes());
        MediaTicket {
            text: URL_SAFE_NO_PAD.encode(bytes),
            expires_at,
        }
    }

    /// The account of a genuine ticket that has not ended.
    pub fn verify(&self, ticket: &str, now: Timestamp) -> Option<UserId> {
        let bytes = URL_SAFE_NO_PAD.decode(ticket).ok()?;
        let (claim, signature) = bytes.split_at_checked(CLAIM_BYTES)?;
        let mut mac = signer(&self.key);
        mac.update(claim);
        mac.verify_slice(signature).ok()?;
        let (account, end) = claim.split_at(ACCOUNT_BYTES);
        let end = i64::from_be_bytes(end.try_into().ok()?);
        if now.as_second() >= end {
            return None;
        }
        Uuid::from_slice(account).ok().map(UserId)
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
    fn a_ticket_names_its_account_until_it_ends() {
        let now = Timestamp::UNIX_EPOCH;
        let account = UserId(Uuid::from_u128(5));
        let ticket = tickets(1).issue(account, now);
        assert_eq!(tickets(1).verify(&ticket.text, now), Some(account));
        assert_eq!(tickets(1).verify(&ticket.text, ticket.expires_at), None);
        assert_eq!(
            tickets(2).verify(&ticket.text, now),
            None,
            "another server's key"
        );
    }

    #[test]
    fn refuses_changed_and_malformed_tickets() {
        let now = Timestamp::UNIX_EPOCH;
        let ticket = tickets(1).issue(UserId(Uuid::from_u128(5)), now);
        let mut bytes = URL_SAFE_NO_PAD.decode(&ticket.text).expect("base64");
        bytes[3] ^= 1;
        assert_eq!(tickets(1).verify(&URL_SAFE_NO_PAD.encode(bytes), now), None);
        for bad in ["", "AAAA", "%%%"] {
            assert_eq!(tickets(1).verify(bad, now), None);
        }
    }
}
