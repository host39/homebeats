use async_trait::async_trait;
use jiff::Timestamp;

use crate::shared::errors::DomainResult;
use crate::shared::types::UserId;

/// The generated password an account's players sign in with. The protocol hashes it with a salt
/// the player picks, so the server must be able to read it: it is stored sealed, not hashed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlayerPassword {
    pub user_id: UserId,
    /// The account's name when the password was made. Players sign in with it.
    pub username: String,
    pub sealed: Vec<u8>,
    pub created_at: Timestamp,
}

/// How a player shows that it knows the password.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlayerProof {
    /// The hexadecimal MD5 of password and salt.
    Token {
        token: String,
        salt: String,
    },
    Password(String),
}

/// Seals player passwords with the server's key.
pub trait PlayerCipher: Send + Sync {
    /// A new password with more randomness than anyone can guess.
    fn generate(&self) -> String;
    fn seal(&self, account: UserId, password: &str) -> DomainResult<Vec<u8>>;
    /// Whether `proof` fits the sealed password. `false` when it was sealed with another key.
    fn matches(&self, password: &PlayerPassword, proof: &PlayerProof) -> bool;
}

/// One password for each account.
#[async_trait]
pub trait PlayerPasswordRepository: Send + Sync {
    async fn get(&self, account: UserId) -> DomainResult<Option<PlayerPassword>>;
    /// Ignores case.
    async fn find(&self, username: &str) -> DomainResult<Option<PlayerPassword>>;
    /// Replaces the account's password, and one that an earlier holder of the name left.
    async fn save(&self, password: &PlayerPassword) -> DomainResult<()>;
    async fn delete(&self, account: UserId) -> DomainResult<()>;
}
