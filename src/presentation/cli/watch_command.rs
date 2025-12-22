use std::path::PathBuf;

use crate::{
    application::watch::{
        AppError, DefaultBackupService, FileStore, WatchDependencies, WatchTarget, WatchUseCase,
    },
    infrastructure::{NotifyFileWatcher, StdFileStore},
};

struct StkWatchDependencies {
    watcher: NotifyFileWatcher,
    store: StdFileStore,
    backup: DefaultBackupService,
}

impl WatchDependencies for StkWatchDependencies {
    type Watcher = NotifyFileWatcher;
    type Store = StdFileStore;
    type Backup = DefaultBackupService;

    fn watcher_mut(&mut self) -> &mut Self::Watcher {
        &mut self.watcher
    }

    fn store(&self) -> &Self::Store {
        &self.store
    }

    fn backup(&self) -> &Self::Backup {
        &self.backup
    }
}

pub fn run(target: PathBuf, output: Option<PathBuf>) -> Result<(), AppError> {
    let store = StdFileStore::new();

    let target_input = target;
    let target = store
        .canonicalize(&target_input)
        .map_err(|_| AppError::WatchTargetMustExist(target_input.clone()))?;
    let target = WatchTarget::from_existing_path(target, &store)?;

    let output_dir = match output {
        Some(dir) => dir,
        None => {
            let cwd = std::env::current_dir()?;
            cwd.join(format!("stk_{}", target.base_name()))
        }
    };

    let deps = StkWatchDependencies {
        watcher: NotifyFileWatcher::new(),
        store,
        backup: DefaultBackupService::new(),
    };
    let mut use_case = WatchUseCase::new(deps);

    eprintln!(
        "watching: {} -> {}",
        target.path.display(),
        output_dir.display()
    );

    use_case.run(target, output_dir, |src, dest| {
        println!("backed up: {} -> {}", src.display(), dest.display());
    })
}
