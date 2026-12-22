use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::Mac;
use homebeats_core::ShareLinks;
use uuid::Uuid;

use crate::secret_key::{SecretKey, signer};

/// Enough that no one can guess a link, and short enough to send.
const SIGNATURE_BYTES: usize = 16;

/// Signs the ids of shared links, so the database holds nothing that opens one.
#[derive(Clone)]
pub struct ShareTokens {
    key: [u8; 32],
}

impl ShareTokens {
    pub fn new(secret: &SecretKey) -> Self {
        Self {
            key: secret.derive("homebeats share link"),
        }
    }
}

impl ShareLinks for ShareTokens {
    fn token(&self, id: Uuid) -> String {
        let mut mac = signer(&self.key);
        mac.update(id.as_bytes());
        let mut bytes = id.as_bytes().to_vec();
        bytes.extend_from_slice(&mac.finalize().into_bytes()[..SIGNATURE_BYTES]);
        URL_SAFE_NO_PAD.encode(bytes)
    }

    fn open(&self, token: &str) -> Option<Uuid> {
        let bytes = URL_SAFE_NO_PAD.decode(token).ok()?;
        let (id, signature) = bytes.split_first_chunk::<16>()?;
        let signature: &[u8; SIGNATURE_BYTES] = signature.try_into().ok()?;
        let mut mac = signer(&self.key);
        mac.update(id);
        mac.verify_truncated_left(signature).ok()?;
        Some(Uuid::from_bytes(*id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_only_its_own_links() {
        let tokens = |byte| {
            let key = SecretKey::parse(&URL_SAFE_NO_PAD.encode([byte; 32])).expect("valid key");
            ShareTokens::new(&key)
        };
        let id = Uuid::from_u128(5);
        let token = tokens(1).token(id);
        assert_eq!(tokens(1).open(&token), Some(id));
        assert_eq!(tokens(2).open(&token), None, "another server's key");
        let mut bytes = URL_SAFE_NO_PAD.decode(&token).expect("base64");
        bytes[3] ^= 1;
        let changed = URL_SAFE_NO_PAD.encode(&bytes);
        let short = URL_SAFE_NO_PAD.encode(&bytes[..17]);
        for bad in ["", "%%%", &changed, &short] {
            assert_eq!(tokens(1).open(bad), None, "{bad}");
        }
    }
}
