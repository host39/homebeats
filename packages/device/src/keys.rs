/// Where the system keeps the key of an encrypted history between two starts, one for each account.
///
/// A store that is missing or refuses keeps nothing, and the person unlocks again after the next
/// start.
pub trait KeyStore: Send + Sync {
    /// Waits for the system, which may ask the person first.
    fn read(&self, account: &str) -> Option<String>;
    /// Does not wait, as `delete`.
    fn write(&self, account: &str, key: &str);
    fn delete(&self, account: &str);
}
