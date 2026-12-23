//! The secret store of the system: the Secret Service on Linux (GNOME Keyring, KWallet), the
//! Keychain on macOS and iOS, the Credential Manager on Windows, and the Keystore on Android.

use std::sync::{Arc, mpsc};
use std::thread;

use homebeats_device::KeyStore;
use keyring_core::api::CredentialStore;
use keyring_core::{Entry, Error, Result};

/// The name that the store shows for the entries of the app.
const SERVICE: &str = "Homebeats";

type Work = Box<dyn FnOnce(&mut Option<Arc<CredentialStore>>) + Send>;

/// The store lives on a thread of its own, from its first use to its end: it blocks while it waits
/// for the system, which the threads of the async runtime must not.
pub struct SystemKeys {
    thread: mpsc::Sender<Work>,
}

fn open() -> Result<Arc<CredentialStore>> {
    #[cfg(target_os = "android")]
    let store = android_native_keyring_store::Store::new()?;
    #[cfg(target_os = "ios")]
    let store = apple_native_keyring_store::protected::Store::new()?;
    #[cfg(target_os = "linux")]
    let store = zbus_secret_service_keyring_store::Store::new()?;
    #[cfg(target_os = "macos")]
    let store = apple_native_keyring_store::keychain::Store::new()?;
    #[cfg(windows)]
    let store = windows_native_keyring_store::Store::new()?;
    Ok(store)
}

impl SystemKeys {
    pub fn start() -> Self {
        let (thread, receiver) = mpsc::channel::<Work>();
        thread::spawn(move || {
            let mut store = None;
            for work in receiver {
                work(&mut store);
            }
        });
        Self { thread }
    }

    /// Answers through the receiver, once the system did.
    fn with<T: Send + 'static>(
        &self,
        account: &str,
        work: impl FnOnce(&Entry) -> Result<T> + Send + 'static,
    ) -> mpsc::Receiver<T> {
        let account = account.to_owned();
        let (sender, answer) = mpsc::channel();
        let work: Work = Box::new(move |store| {
            let result = (|| {
                let store = match store {
                    Some(store) => store,
                    None => store.insert(open()?),
                };
                work(&Entry::new_in_store(store, SERVICE, &account)?)
            })();
            match result {
                Ok(value) => {
                    // Only reading waits for the answer.
                    let _ = sender.send(value);
                }
                Err(Error::NoEntry) => {}
                Err(error) => tracing::warn!(error = %error, "native.keys.failed"),
            }
        });
        if self.thread.send(work).is_err() {
            tracing::error!("native.keys.stopped");
        }
        answer
    }
}

impl KeyStore for SystemKeys {
    fn read(&self, account: &str) -> Option<String> {
        self.with(account, Entry::get_password).recv().ok()
    }

    fn write(&self, account: &str, key: &str) {
        let key = key.to_owned();
        self.with(account, move |entry| entry.set_password(&key));
    }

    fn delete(&self, account: &str) {
        self.with(account, Entry::delete_credential);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs an unlocked store, see `packages/native/README.md`.
    #[test]
    #[ignore = "requires the secret store of the system"]
    fn keeps_a_key_in_the_system() {
        let keys = SystemKeys::start();
        keys.write("test", "a key");
        assert_eq!(keys.read("test").as_deref(), Some("a key"));
        // Another start of the app.
        let keys = SystemKeys::start();
        assert_eq!(keys.read("test").as_deref(), Some("a key"));
        keys.delete("test");
        assert_eq!(keys.read("test"), None);
    }
}
