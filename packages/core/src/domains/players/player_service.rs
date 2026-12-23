use std::sync::Arc;

use jiff::Timestamp;

use crate::domains::players::player_password::{
    PlayerCipher, PlayerPassword, PlayerPasswordRepository, PlayerProof,
};
use crate::shared::errors::DomainResult;
use crate::shared::types::UserId;

/// A password as it is shown once, to be typed into the player.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewPlayerPassword {
    pub username: String,
    pub password: String,
    pub created_at: Timestamp,
}

/// Player passwords. They are generated, open only the player routes, and never the account.
pub struct PlayerService {
    passwords: Arc<dyn PlayerPasswordRepository>,
    cipher: Arc<dyn PlayerCipher>,
}

impl PlayerService {
    pub fn new(
        passwords: Arc<dyn PlayerPasswordRepository>,
        cipher: Arc<dyn PlayerCipher>,
    ) -> Self {
        Self { passwords, cipher }
    }

    pub async fn get(&self, account: UserId) -> DomainResult<Option<PlayerPassword>> {
        self.passwords.get(account).await
    }

    /// Makes a new password. Players that use an earlier one have to sign in again.
    pub async fn create(&self, account: UserId, username: &str) -> DomainResult<NewPlayerPassword> {
        let password = self.cipher.generate();
        // The precision the database keeps. A coarser time could be from before the password change
        // that this one follows.
        let now =
            Timestamp::from_microsecond(Timestamp::now().as_microsecond()).unwrap_or_default();
        self.passwords
            .save(&PlayerPassword {
                user_id: account,
                username: username.to_owned(),
                sealed: self.cipher.seal(account, &password)?,
                created_at: now,
            })
            .await?;
        Ok(NewPlayerPassword {
            username: username.to_owned(),
            password,
            created_at: now,
        })
    }

    pub async fn delete(&self, account: UserId) -> DomainResult<()> {
        self.passwords.delete(account).await
    }

    /// The password that fits, or `None` when name or proof are wrong. Whether the account still
    /// admits it is up to the caller.
    pub async fn verify(
        &self,
        username: &str,
        proof: &PlayerProof,
    ) -> DomainResult<Option<PlayerPassword>> {
        let password = self.passwords.find(username).await?;
        Ok(password.filter(|password| self.cipher.matches(password, proof)))
    }
}
