use std::path::{Path, PathBuf};

use super::{AppError, BackupService, FileStore, FileWatcher, WatchTarget, WatchTargetKind};

pub struct WatchUseCase {
    watcher: Box<dyn FileWatcher>,
    file_store: Box<dyn FileStore>,
    backup_service: Box<dyn BackupService>,
}

impl WatchUseCase {
    pub fn new(
        watcher: Box<dyn FileWatcher>,
        file_store: Box<dyn FileStore>,
        backup_service: Box<dyn BackupService>,
    ) -> Self {
        Self {
            watcher,
            file_store,
            backup_service,
        }
    }

    pub fn run<F>(
        &mut self,
        target: WatchTarget,
        output_dir: PathBuf,
        mut on_backup: F,
    ) -> Result<(), AppError>
    where
        F: FnMut(&Path, &Path),
    {
        self.file_store.create_dir_all(&output_dir)?;
        let output_dir = self.file_store.canonicalize(&output_dir)?;

        let receiver = self.watcher.start(&target)?;

        loop {
            let event = match receiver.recv() {
                Ok(event) => event,
                Err(_) => return Err(AppError::WatcherChannelClosed),
            };

            if event.path.starts_with(&output_dir) {
                continue;
            }

            let src_path = match target.kind {
                WatchTargetKind::Directory => event.path.as_path(),
                WatchTargetKind::File => {
                    if event.path != target.path {
                        continue;
                    }
                    target.path.as_path()
                }
            };

            if !self.file_store.is_file(src_path) {
                continue;
            }

            let relative_path = match target.kind {
                WatchTargetKind::Directory => match src_path.strip_prefix(&target.path) {
                    Ok(rel) => rel.to_path_buf(),
                    Err(_) => continue,
                },
                WatchTargetKind::File => match src_path.file_name() {
                    Some(name) => PathBuf::from(name),
                    None => continue,
                },
            };

            let dest_path = self.backup_service.backup_file(
                &*self.file_store,
                &output_dir,
                src_path,
                &relative_path,
            )?;
            on_backup(src_path, &dest_path);
        }
    }
}
