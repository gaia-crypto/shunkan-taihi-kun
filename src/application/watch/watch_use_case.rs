use std::{
    path::{Path, PathBuf},
    sync::mpsc::RecvTimeoutError,
    time::Duration,
};

use super::{
    AppError, BackupScheduler, BackupService, DefaultEventFilter, DefaultEventMapper, EventFilter,
    EventMapper, FileEvent, FileStore, FileWatcher, WatchTarget,
};

pub struct WatchUseCase<W, S, B, M, F>
where
    W: FileWatcher,
    S: FileStore,
    B: BackupService,
    M: EventMapper,
    F: EventFilter,
{
    watcher: W,
    store: S,
    backup: B,
    mapper: M,
    filter: F,
    scheduler: BackupScheduler,
}

impl<W, S, B> WatchUseCase<W, S, B, DefaultEventMapper, DefaultEventFilter>
where
    W: FileWatcher,
    S: FileStore,
    B: BackupService,
{
    pub fn new(watcher: W, store: S, backup: B) -> Self {
        Self::with_services(
            watcher,
            store,
            backup,
            DefaultEventMapper::new(),
            DefaultEventFilter::new(),
            BackupScheduler::new(Duration::from_millis(250)),
        )
    }
}

impl<W, S, B, M, F> WatchUseCase<W, S, B, M, F>
where
    W: FileWatcher,
    S: FileStore,
    B: BackupService,
    M: EventMapper,
    F: EventFilter,
{
    pub fn with_services(
        watcher: W,
        store: S,
        backup: B,
        mapper: M,
        filter: F,
        scheduler: BackupScheduler,
    ) -> Self {
        Self {
            watcher,
            store,
            backup,
            mapper,
            filter,
            scheduler,
        }
    }

    pub fn run<CB>(
        &mut self,
        target: WatchTarget,
        output_dir: PathBuf,
        mut on_backup: CB,
    ) -> Result<(), AppError>
    where
        CB: FnMut(&Path, &Path),
    {
        self.store.create_dir_all(&output_dir)?;
        let output_dir = self.store.canonicalize(&output_dir)?;

        let receiver = self.watcher.start(&target)?;
        let poll_interval = self.scheduler.poll_interval();

        loop {
            match receiver.recv_timeout(poll_interval) {
                Ok(event) => self.on_event(&target, &output_dir, event)?,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return Err(AppError::WatcherChannelClosed),
            }

            self.scheduler
                .flush_due(&self.store, &self.backup, &output_dir, &mut on_backup)?;
        }
    }

    fn on_event(
        &mut self,
        target: &WatchTarget,
        output_dir: &Path,
        event: FileEvent,
    ) -> Result<(), AppError> {
        if event.path.starts_with(output_dir) {
            return Ok(());
        }

        let Some(mapped) = self.mapper.map(target, event) else {
            return Ok(());
        };

        if self
            .filter
            .is_temporary_relative_path(&mapped.relative_path)
        {
            return Ok(());
        }

        self.scheduler
            .record_event(mapped.src_path, mapped.relative_path);
        Ok(())
    }
}
