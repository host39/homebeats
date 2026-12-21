use std::fmt::Write;

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hmac::Mac;
use homebeats_core::{
    DomainError, DomainResult, PlayerCipher, PlayerPassword, PlayerProof, UserId,
};
use md5::{Digest, Md5};

use crate::secret_key::{SecretKey, signer};

const NONCE_BYTES: usize = 24;
/// 24 letters and digits without look-alikes carry about 120 bits.
const PASSWORD_LETTERS: usize = 24;
const ALPHABET: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";

/// Seals player passwords with XChaCha20-Poly1305, bound to their account.
#[derive(Clone)]
pub struct PlayerPasswords {
    key: [u8; 32],
}

impl PlayerPasswords {
    pub fn new(secret: &SecretKey) -> Self {
        Self {
            key: secret.derive("homebeats player password"),
        }
    }

    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new(&self.key.into())
    }

    fn open(&self, password: &PlayerPassword) -> Option<String> {
        let (nonce, sealed) = password.sealed.split_first_chunk::<NONCE_BYTES>()?;
        let payload = Payload {
            msg: sealed,
            aad: password.user_id.0.as_bytes(),
        };
        let bytes = self.cipher().decrypt(&XNonce::from(*nonce), payload).ok()?;
        String::from_utf8(bytes).ok()
    }

    /// Compares without telling by the time how much is right.
    fn same(&self, left: &[u8], right: &[u8]) -> bool {
        let mac = |bytes| {
            let mut mac = signer(&self.key);
            mac.update(bytes);
            mac
        };
        mac(left)
            .verify_slice(&mac(right).finalize().into_bytes())
            .is_ok()
    }
}

impl PlayerCipher for PlayerPasswords {
    fn generate(&self) -> String {
        let mut bytes = [0; PASSWORD_LETTERS];
        getrandom::fill(&mut bytes).expect("the system has randomness");
        bytes
            .iter()
            .map(|byte| char::from(ALPHABET[usize::from(*byte) % ALPHABET.len()]))
            .collect()
    }

    fn seal(&self, account: UserId, password: &str) -> DomainResult<Vec<u8>> {
        let mut nonce = [0; NONCE_BYTES];
        getrandom::fill(&mut nonce).expect("the system has randomness");
        let payload = Payload {
            msg: password.as_bytes(),
            aad: account.0.as_bytes(),
        };
        let sealed = self
            .cipher()
            .encrypt(&XNonce::from(nonce), payload)
            .map_err(|error| {
                DomainError::internal("security.player.seal.failed", error.to_string())
            })?;
        Ok([nonce.as_slice(), &sealed].concat())
    }

    fn matches(&self, password: &PlayerPassword, proof: &PlayerProof) -> bool {
        let Some(known) = self.open(password) else {
            return false;
        };
        match proof {
            PlayerProof::Password(given) => self.same(known.as_bytes(), given.as_bytes()),
            PlayerProof::Token { token, salt } => {
                let expected = hexadecimal(&Md5::digest(format!("{known}{salt}")));
                self.same(expected.as_bytes(), token.to_ascii_lowercase().as_bytes())
            }
        }
    }
}

fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        // Writing to a string cannot fail.
        let _ = write!(text, "{byte:02x}");
        text
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::Timestamp;
    use uuid::Uuid;

    fn passwords(byte: u8) -> PlayerPasswords {
        PlayerPasswords { key: [byte; 32] }
    }

    fn sealed(text: &str) -> PlayerPassword {
        let user_id = UserId(Uuid::from_u128(5));
        PlayerPassword {
            user_id,
            username: "alice".to_owned(),
            sealed: passwords(1).seal(user_id, text).expect("sealed"),
            created_at: Timestamp::UNIX_EPOCH,
        }
    }

    #[test]
    fn takes_the_password_and_the_salted_token() {
        // The example of the Subsonic API documentation.
        let password = sealed("sesame");
        let token = |token: &str| PlayerProof::Token {
            token: token.to_owned(),
            salt: "c19b2d".to_owned(),
        };
        let cipher = passwords(1);
        assert!(cipher.matches(&password, &token("26719a1196d2a940705a59634eb18eab")));
        assert!(!cipher.matches(&password, &token("26719a1196d2a940705a59634eb18eac")));
        assert!(cipher.matches(&password, &PlayerProof::Password("sesame".to_owned())));
        assert!(!cipher.matches(&password, &PlayerProof::Password("sesam".to_owned())));
    }

    #[test]
    fn a_sealed_password_opens_only_for_its_account_and_key() {
        let proof = PlayerProof::Password("sesame".to_owned());
        let password = sealed("sesame");
        assert!(!passwords(2).matches(&password, &proof));
        let moved = PlayerPassword {
            user_id: UserId(Uuid::from_u128(6)),
            ..password
        };
        assert!(!passwords(1).matches(&moved, &proof));
    }

    #[test]
    fn generates_long_passwords_that_differ() {
        let cipher = passwords(1);
        let first = cipher.generate();
        assert_eq!(first.len(), PASSWORD_LETTERS);
        assert_ne!(first, cipher.generate());
    }
}
