use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

pub(crate) type HmacSha256 = Hmac<Sha256>;

/// `SECRET_KEY`: 32 random bytes. Each use gets a key of its own ([`Self::derive`]).
#[derive(Clone, Eq, PartialEq)]
pub struct SecretKey([u8; 32]);

impl SecretKey {
    /// A new key in the form [`Self::parse`] reads.
    pub fn generate() -> String {
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes).expect("the system has randomness");
        URL_SAFE_NO_PAD.encode(bytes)
    }

    /// Reads base64url text, with or without padding.
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = URL_SAFE_NO_PAD.decode(text.trim_end_matches('=')).ok()?;
        bytes.try_into().ok().map(Self)
    }

    /// The key for one `purpose`, so a value made for one use is worthless in another.
    pub(crate) fn derive(&self, purpose: &str) -> [u8; 32] {
        let mut mac = signer(&self.0);
        mac.update(purpose.as_bytes());
        mac.finalize().into_bytes().into()
    }
}

/// HMAC keyed with 32 bytes, which is shorter than its block, so no key is refused.
pub(crate) fn signer(key: &[u8; 32]) -> HmacSha256 {
    let mut block = [0; 64];
    block[..32].copy_from_slice(key);
    HmacSha256::new(&block.into())
}

impl fmt::Debug for SecretKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretKey([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_exactly_32_bytes() {
        let text = URL_SAFE_NO_PAD.encode([7; 32]);
        assert_eq!(SecretKey::parse(&text), Some(SecretKey([7; 32])));
        assert_eq!(
            SecretKey::parse(&format!("{text}=")),
            Some(SecretKey([7; 32]))
        );
        for bad in ["", "short", "not base64 at all!"] {
            assert_eq!(SecretKey::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn derives_a_key_for_each_purpose_and_hides_itself() {
        let key = SecretKey([7; 32]);
        assert_ne!(key.derive("one"), key.derive("two"));
        assert_eq!(format!("{key:?}"), "SecretKey([redacted])");
    }
}
