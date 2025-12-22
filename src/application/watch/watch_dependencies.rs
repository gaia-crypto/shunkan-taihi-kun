use super::{BackupService, FileStore, FileWatcher};

pub trait WatchDependencies {
    type Watcher: FileWatcher;
    type Store: FileStore;
    type Backup: BackupService;

    fn watcher_mut(&mut self) -> &mut Self::Watcher;
    fn store(&self) -> &Self::Store;
    fn backup(&self) -> &Self::Backup;
}
