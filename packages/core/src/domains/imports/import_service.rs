use std::collections::BTreeMap;
use std::sync::{Arc, Mutex as StateMutex, MutexGuard};

use jiff::Timestamp;
use tokio::sync::{Mutex, Notify};
use uuid::Uuid;

use crate::domains::imports::import_job::{ImportItem, ImportJob, ImportOutcome, ImportState};
use crate::domains::imports::source_importer::{
    ImportRequest, SourceDownload, SourceImporter, SourceItem,
};
use crate::domains::library::UploadService;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::Actor;

const MAX_OPEN_JOBS: usize = 10;
/// Finished imports each person can look back at.
const MAX_FINISHED_JOBS: usize = 20;

struct Entry {
    job: ImportJob,
    canceled: Arc<Notify>,
}

/// Imports run one after the other and are remembered until the server restarts. The tracks they
/// add are ordinary uploads.
pub struct ImportService {
    /// `None` when the server has no import program.
    importer: Option<Arc<dyn SourceImporter>>,
    uploads: Arc<UploadService>,
    /// Ids sort by time.
    jobs: StateMutex<BTreeMap<Uuid, Entry>>,
    running: Mutex<()>,
}

impl ImportService {
    pub fn new(importer: Option<Arc<dyn SourceImporter>>, uploads: Arc<UploadService>) -> Self {
        Self {
            importer,
            uploads,
            jobs: StateMutex::default(),
            running: Mutex::default(),
        }
    }

    pub fn is_available(&self) -> bool {
        self.importer.is_some()
    }

    fn jobs(&self) -> MutexGuard<'_, BTreeMap<Uuid, Entry>> {
        self.jobs.lock().unwrap_or_else(|held| held.into_inner())
    }

    /// Queues an import. [`Self::run`] has to be called for it.
    pub fn add(&self, actor: Actor, request: ImportRequest) -> DomainResult<ImportJob> {
        if !self.is_available() {
            return Err(DomainError::business_rule(
                "Imports are not set up on this server.",
                "IMPORTS_OFF",
            ));
        }
        let mut jobs = self.jobs();
        let own = |entry: &&Entry| entry.job.actor.user_id == actor.user_id;
        let open = jobs
            .values()
            .filter(own)
            .filter(|entry| entry.job.is_open());
        if open.count() >= MAX_OPEN_JOBS {
            return Err(DomainError::business_rule(
                "Too many imports are waiting. Try again when some are done.",
                "IMPORTS_BUSY",
            ));
        }
        let finished = jobs
            .values()
            .filter(own)
            .filter(|entry| !entry.job.is_open());
        let finished: Vec<Uuid> = finished.map(|entry| entry.job.id).collect();
        for old in finished.iter().rev().skip(MAX_FINISHED_JOBS - 1) {
            jobs.remove(old);
        }

        let job = ImportJob {
            id: Uuid::now_v7(),
            actor,
            request,
            state: ImportState::Waiting,
            items: Vec::new(),
            problem: None,
            created_at: Timestamp::now(),
        };
        let entry = Entry {
            job: job.clone(),
            canceled: Arc::default(),
        };
        jobs.insert(job.id, entry);
        Ok(job)
    }

    /// The person's imports, newest first.
    pub fn list(&self, actor: Actor) -> Vec<ImportJob> {
        let jobs = self.jobs();
        let own = jobs.values().rev().map(|entry| &entry.job);
        own.filter(|job| job.actor.user_id == actor.user_id)
            .cloned()
            .collect()
    }

    pub fn get(&self, actor: Actor, id: Uuid) -> DomainResult<ImportJob> {
        self.jobs()
            .get(&id)
            .filter(|entry| entry.job.actor.user_id == actor.user_id)
            .map(|entry| entry.job.clone())
            .ok_or_else(|| DomainError::not_found("Import", id))
    }

    /// Stops an import. Tracks it already added stay.
    pub fn cancel(&self, actor: Actor, id: Uuid) -> DomainResult<()> {
        if self.get(actor, id)?.is_open() {
            self.change(id, |job| job.state = ImportState::Canceled);
            if let Some(entry) = self.jobs().get(&id) {
                entry.canceled.notify_one();
            }
        }
        Ok(())
    }

    fn change(&self, id: Uuid, change: impl FnOnce(&mut ImportJob)) {
        if let Some(entry) = self.jobs().get_mut(&id) {
            change(&mut entry.job);
        }
    }

    /// Waits for earlier imports and then fetches. Ends when the import does. An infrastructure
    /// failure is returned for the log, after the job says that it failed.
    pub async fn run(&self, id: Uuid) -> DomainResult<()> {
        let Some((canceled, job)) = self
            .jobs()
            .get(&id)
            .map(|entry| (Arc::clone(&entry.canceled), entry.job.clone()))
        else {
            return Ok(());
        };
        let work = async {
            let _running = self.running.lock().await;
            self.change(id, |job| job.state = ImportState::Running);
            self.fetch(&job).await
        };
        let result = tokio::select! {
            // A canceled job must not start or go on.
            biased;
            () = canceled.notified() => return Ok(()),
            result = work => result,
        };
        let (state, problem, failure) = match result {
            Ok(()) => (ImportState::Done, None, Ok(())),
            Err(error @ DomainError::Internal { .. }) => (
                ImportState::Failed,
                Some("The server had a problem with this import.".to_owned()),
                Err(error),
            ),
            Err(error) => (ImportState::Failed, Some(error.to_string()), Ok(())),
        };
        self.change(id, |job| {
            if job.is_open() {
                job.state = state;
                job.problem = problem;
            }
        });
        failure
    }

    async fn fetch(&self, job: &ImportJob) -> DomainResult<()> {
        let Some(importer) = &self.importer else {
            return Ok(());
        };
        let mut download = importer.start(&job.request).await?;
        while let Some(item) = download.next().await? {
            let item = match item {
                SourceItem::Problem(problem) => ImportItem {
                    title: None,
                    outcome: ImportOutcome::Failed(problem),
                },
                SourceItem::File { title } => {
                    let outcome = match self.add_file(job.actor, download.as_mut(), &title).await {
                        Err(error @ DomainError::Internal { .. }) => return Err(error),
                        Err(error) => ImportOutcome::Failed(error.to_string()),
                        Ok(outcome) => outcome,
                    };
                    ImportItem {
                        title: Some(title),
                        outcome,
                    }
                }
            };
            self.change(job.id, |job| job.items.push(item));
        }
        Ok(())
    }

    async fn add_file(
        &self,
        actor: Actor,
        download: &mut dyn SourceDownload,
        title: &str,
    ) -> DomainResult<ImportOutcome> {
        let mut upload = self.uploads.start().await?;
        download.copy_to(upload.as_mut()).await?;
        // The service takes a file name and drops what follows the last dot.
        let name = format!("{}.import", title.replace(['/', '\\'], "_"));
        let added = self.uploads.finish(actor, upload, &name).await?;
        Ok(if added.created {
            ImportOutcome::Added(added.track.id)
        } else {
            ImportOutcome::Known(added.track.id)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use async_trait::async_trait;

    use super::*;
    use crate::domains::library::StagedUpload;
    use crate::domains::library::testing::{Fixture, person};

    /// Hands out the given items, and then waits forever when `endless`.
    struct FakeSource {
        items: Vec<SourceItem>,
        endless: bool,
    }

    struct FakeDownload {
        items: VecDeque<SourceItem>,
        endless: bool,
    }

    #[async_trait]
    impl SourceImporter for FakeSource {
        async fn start(&self, _request: &ImportRequest) -> DomainResult<Box<dyn SourceDownload>> {
            Ok(Box::new(FakeDownload {
                items: self.items.clone().into(),
                endless: self.endless,
            }))
        }
    }

    #[async_trait]
    impl SourceDownload for FakeDownload {
        async fn next(&mut self) -> DomainResult<Option<SourceItem>> {
            if self.items.is_empty() && self.endless {
                std::future::pending::<()>().await;
            }
            Ok(self.items.pop_front())
        }

        async fn copy_to(&mut self, upload: &mut dyn StagedUpload) -> DomainResult<()> {
            upload.write(b"audio").await
        }
    }

    fn service(fixture: &Fixture, items: Vec<SourceItem>, endless: bool) -> ImportService {
        let source = FakeSource { items, endless };
        ImportService::new(Some(Arc::new(source)), Arc::new(fixture.upload_service()))
    }

    fn request() -> ImportRequest {
        ImportRequest::new(" https://example.com/song ", false).expect("an address")
    }

    #[tokio::test]
    async fn tells_what_became_of_every_item() {
        let fixture = Fixture::new();
        let file = SourceItem::File {
            title: "AC/DC. Live".to_owned(),
        };
        let gone = SourceItem::Problem("Not available.".to_owned());
        let imports = service(&fixture, vec![file.clone(), gone, file], false);
        let actor = person();
        let job = imports.add(actor, request()).expect("queued");
        assert_eq!(job.state, ImportState::Waiting);
        imports.run(job.id).await.expect("ran");

        let job = imports.get(actor, job.id).expect("remembered");
        assert_eq!(job.state, ImportState::Done);
        let outcomes: Vec<_> = job.items.iter().map(|item| &item.outcome).collect();
        assert!(matches!(outcomes[0], ImportOutcome::Added(_)));
        assert_eq!(
            *outcomes[1],
            ImportOutcome::Failed("Not available.".to_owned())
        );
        assert!(matches!(outcomes[2], ImportOutcome::Known(_)));
        assert!(imports.get(person(), job.id).is_err(), "someone else's");
        assert!(imports.list(person()).is_empty());
    }

    #[tokio::test]
    async fn a_canceled_import_stops_and_lets_the_next_one_run() {
        let fixture = Fixture::new();
        let imports = Arc::new(service(&fixture, Vec::new(), true));
        let actor = person();
        let first = imports.add(actor, request()).expect("queued");
        let second = imports.add(actor, request()).expect("queued");
        let runs = [first.id, second.id].map(|id| {
            let imports = Arc::clone(&imports);
            tokio::spawn(async move { imports.run(id).await })
        });
        for id in [second.id, first.id] {
            imports.cancel(actor, id).expect("canceled");
        }
        for run in runs {
            run.await.expect("ended").expect("without a failure");
        }
        for job in imports.list(actor) {
            assert_eq!(job.state, ImportState::Canceled);
        }
    }

    #[test]
    fn refuses_what_is_no_web_address() {
        for address in [
            "",
            "file:///etc/passwd",
            "--exec=rm",
            "https://a b",
            "ftp://a",
        ] {
            assert!(ImportRequest::new(address, false).is_err(), "{address}");
        }
    }

    #[test]
    fn says_when_imports_are_off() {
        let uploads = Arc::new(Fixture::new().upload_service());
        let imports = ImportService::new(None, uploads);
        let error = imports.add(person(), request()).expect_err("off");
        assert_eq!(error.code(), "IMPORTS_OFF");
    }
}
