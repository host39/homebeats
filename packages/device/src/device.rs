use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, Once};
use std::time::Duration;

use homebeats_contracts::{DeviceResponse, Downloads, HealthResponse, SyncResponse};
use homebeats_core::{DomainError, DomainResult};
use homebeats_offline::{OfflineError, OfflineLibrary, OfflineSettings, ServerClient};
use serde_json::Value;
use tokio::sync::Notify;
use tokio::task::spawn_blocking;
use tokio::time::sleep;

use crate::settings::Settings;
use crate::{ChooseFolder, DeviceOptions, KeyStore, StartError, address};

/// Changes made on this device sync at once. This is for those from elsewhere.
const SYNC_INTERVAL: Duration = Duration::from_secs(15 * 60);
/// How often to look whether the server is back.
const RETRY_INTERVAL: Duration = Duration::from_secs(10);
const HEALTH_TIMEOUT: Duration = Duration::from_secs(10);

pub struct Device {
    pub http: reqwest::Client,
    state: PathBuf,
    shown_from: Option<PathBuf>,
    choose_folder: Option<ChooseFolder>,
    keys: Arc<dyn KeyStore>,
    now: Mutex<Now>,
    page: Once,
    /// Something changed on the server.
    changed: Notify,
    /// The settings or the account changed, which ends a running sync.
    restart: Notify,
}

struct Now {
    settings: Settings,
    /// The page's session, from its last request.
    token: Option<String>,
    library: Option<Arc<OfflineLibrary>>,
    online: bool,
}

struct Job {
    library: Arc<OfflineLibrary>,
    client: ServerClient,
    settings: OfflineSettings,
}

impl Device {
    pub fn open(options: DeviceOptions, http: reqwest::Client) -> Result<Self, StartError> {
        let mut settings = Settings::load(&options.state, options.folder.clone())?;
        if options.choose_folder.is_none() {
            // iOS moves an app's files with each update.
            settings.folder = options.folder;
        }
        let device = Self {
            http,
            state: options.state,
            shown_from: options.shown_from,
            choose_folder: options.choose_folder,
            keys: options.keys,
            now: Mutex::new(Now {
                settings,
                token: None,
                library: None,
                online: true,
            }),
            page: Once::new(),
            changed: Notify::new(),
            restart: Notify::new(),
        };
        if let Err(error) = device.open_library(&mut device.now()) {
            // The next sync writes a new one.
            tracing::warn!(error = %error, "device.library.open.failed");
        }
        Ok(device)
    }

    fn now(&self) -> MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(|held| held.into_inner())
    }

    fn open_library(&self, now: &mut Now) -> DomainResult<()> {
        now.library = match now.settings.account() {
            Some(account) => {
                let opened = OfflineLibrary::open(self.state.join("library"), &account);
                let opened = opened
                    .map_err(|error| DomainError::internal("device.library.open.failed", error))?;
                if self.choose_folder.is_none() {
                    opened.found_in(&now.settings.folder);
                }
                Some(Arc::new(opened))
            }
            None => None,
        };
        Ok(())
    }

    fn save(&self, now: &Now) -> DomainResult<()> {
        let saved = now.settings.save(&self.state);
        saved.map_err(|error| DomainError::internal("device.settings.save.failed", error))
    }

    /// `scripts/smoke-desktop.sh` waits for this line.
    pub fn page_connected(&self) {
        self.page
            .call_once(|| tracing::info!("device.page.connected"));
    }

    pub fn describe(&self) -> DeviceResponse {
        let now = self.now();
        let status = now.library.as_ref().map(|library| library.status());
        DeviceResponse {
            server: now.settings.server.clone(),
            online: now.online,
            downloads: now.settings.downloads.clone(),
            folder: self.show(&now.settings.folder),
            folder_changeable: self.choose_folder.is_some(),
            sync: status.map_or_else(SyncResponse::default, |status| status.borrow().clone()),
        }
    }

    /// The path as people see it.
    pub fn show(&self, path: &Path) -> String {
        let from = self.shown_from.as_ref();
        let shown = from.and_then(|from| path.strip_prefix(from).ok());
        shown.unwrap_or(path).display().to_string()
    }

    pub fn server(&self) -> Option<String> {
        self.now().settings.server.clone()
    }

    pub fn library(&self) -> Option<Arc<OfflineLibrary>> {
        self.now().library.clone()
    }

    pub fn token(&self) -> Option<String> {
        self.now().token.clone()
    }

    pub fn remember_token(&self, token: &str) {
        let mut now = self.now();
        if now.token.as_deref() != Some(token) {
            now.token = Some(token.to_owned());
            // The sync has waited for it since the app started.
            self.changed.notify_one();
        }
    }

    pub fn is_online(&self) -> bool {
        self.now().online
    }

    pub fn set_online(&self, online: bool) {
        let before = std::mem::replace(&mut self.now().online, online);
        if before != online {
            tracing::info!(online, "device.connection.changed");
            // Starts the look for its return, or the sync that waited for it.
            self.changed.notify_one();
        }
    }

    pub fn me(&self) -> Option<Value> {
        self.now().settings.me.clone()
    }

    /// The server's answer about the person whose session the page has.
    pub fn signed_in(&self, me: Value) -> DomainResult<()> {
        let mut now = self.now();
        if now.settings.me.as_ref() == Some(&me) && now.library.is_some() {
            return Ok(());
        }
        let before = now.settings.account();
        now.settings.me = Some(me);
        self.save(&now)?;
        if before != now.settings.account() {
            self.forget_key(before.clone());
        }
        if before != now.settings.account() || now.library.is_none() {
            self.open_library(&mut now)?;
        }
        self.restart.notify_one();
        Ok(())
    }

    /// Forgets the person. The copies stay in their folder.
    pub fn signed_out(&self) -> DomainResult<()> {
        let mut now = self.now();
        self.forget_key(now.settings.account());
        now.token = None;
        now.library = None;
        now.settings.me = None;
        self.restart.notify_one();
        self.save(&now)
    }

    /// Goes to the server at `text` when a Homebeats server answers there.
    pub async fn choose_server(&self, text: &str) -> DomainResult<()> {
        let server = address::parse(text)?;
        if !self.answers(&server).await {
            let message = format!("No Homebeats server answers at {server}.");
            return Err(DomainError::validation(message).with_field("address"));
        }
        let mut now = self.now();
        now.online = true;
        if now.settings.server.as_ref() == Some(&server) {
            return Ok(());
        }
        self.forget_key(now.settings.account());
        now.settings.server = Some(server);
        now.settings.me = None;
        now.token = None;
        now.library = None;
        self.restart.notify_one();
        self.save(&now)
    }

    /// Lets the person choose again.
    pub fn forget_server(&self) -> DomainResult<()> {
        self.signed_out()?;
        let mut now = self.now();
        now.settings.server = None;
        self.save(&now)
    }

    pub fn account(&self) -> Option<String> {
        self.now().settings.account()
    }

    pub async fn key(&self) -> DomainResult<Option<String>> {
        let Some(account) = self.account() else {
            return Ok(None);
        };
        let keys = self.keys.clone();
        let read = spawn_blocking(move || keys.read(&account)).await;
        read.map_err(|error| DomainError::internal("device.key.read.failed", error))
    }

    pub fn keep_key(&self, key: &str) {
        if let Some(account) = self.account() {
            self.keys.write(&account, key);
        }
    }

    pub fn forget_key(&self, account: Option<String>) {
        if let Some(account) = account {
            self.keys.delete(&account);
        }
    }

    async fn answers(&self, server: &str) -> bool {
        let request = self.http.get(format!("{server}/health"));
        let answer = request.timeout(HEALTH_TIMEOUT).send().await;
        match answer {
            Ok(answer) if answer.status().is_success() => {
                answer.json::<HealthResponse>().await.is_ok()
            }
            Ok(_) => false,
            Err(error) => {
                tracing::info!(error = %error.without_url(), "device.server.unreachable");
                false
            }
        }
    }

    pub fn choose_downloads(&self, downloads: Downloads) -> DomainResult<()> {
        let mut now = self.now();
        now.settings.downloads = downloads;
        self.restart.notify_one();
        self.save(&now)
    }

    pub async fn choose_folder(&self) -> DomainResult<()> {
        let Some(choose) = &self.choose_folder else {
            return Err(DomainError::validation(
                "This device has one place for music.",
            ));
        };
        if let Some(folder) = choose().await {
            let mut now = self.now();
            now.settings.folder = folder;
            self.restart.notify_one();
            self.save(&now)?;
        }
        Ok(())
    }

    pub fn changed(&self) {
        self.changed.notify_one();
    }

    fn job(&self) -> Option<Job> {
        let now = self.now();
        let server = now.settings.server.as_ref()?;
        Some(Job {
            library: now.library.clone()?,
            client: ServerClient::new(self.http.clone(), server, now.token.clone()?),
            settings: OfflineSettings {
                downloads: now.settings.downloads.clone(),
                folder: now.settings.folder.clone(),
            },
        })
    }

    /// Keeps the copies up to date for as long as the app runs.
    pub async fn keep_synced(&self) {
        loop {
            if !self.is_online() && !self.came_back().await {
                self.wait(RETRY_INTERVAL).await;
                continue;
            }
            if let Some(job) = self.job() {
                tokio::select! {
                    result = job.library.sync(&job.client, &job.settings) => self.report(result),
                    () = self.restart.notified() => continue,
                }
            }
            if self.is_online() {
                self.wait(SYNC_INTERVAL).await;
            }
        }
    }

    async fn wait(&self, time: Duration) {
        tokio::select! {
            () = self.changed.notified() => {}
            () = self.restart.notified() => {}
            () = sleep(time) => {}
        }
    }

    async fn came_back(&self) -> bool {
        let Some(server) = self.server() else {
            return false;
        };
        let back = self.answers(&server).await;
        if back {
            self.set_online(true);
        }
        back
    }

    fn report(&self, result: Result<(), OfflineError>) {
        match result {
            Ok(()) => {}
            Err(OfflineError::Unreachable(_)) => self.set_online(false),
            Err(error) => tracing::warn!(error = %error, "device.sync.failed"),
        }
    }
}
