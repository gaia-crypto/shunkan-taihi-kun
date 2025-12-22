use std::sync::mpsc;

use notify::{EventKind, RecursiveMode, Watcher};

use crate::application::watch::{
    AppError, FileEvent, FileEventKind, FileWatcher, WatchTarget, WatchTargetKind,
};

pub struct NotifyFileWatcher {
    watcher: Option<notify::RecommendedWatcher>,
}

impl NotifyFileWatcher {
    pub fn new() -> Self {
        Self { watcher: None }
    }
}

impl Default for NotifyFileWatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl FileWatcher for NotifyFileWatcher {
    fn start(&mut self, target: &WatchTarget) -> Result<mpsc::Receiver<FileEvent>, AppError> {
        let (tx, rx) = mpsc::channel::<FileEvent>();
        let tx2 = tx.clone();
        let target_kind = target.kind;
        let target_path = target.path.clone();

        let mut watcher =
            notify::recommended_watcher(move |res: Result<notify::Event, notify::Error>| {
                let Ok(event) = res else {
                    return;
                };

                let kind = match event.kind {
                    EventKind::Create(_) => FileEventKind::Created,
                    EventKind::Modify(_) => FileEventKind::Modified,
                    _ => return,
                };

                for path in event.paths {
                    if target_kind == WatchTargetKind::File && path != target_path {
                        continue;
                    }

                    let _ = tx2.send(FileEvent { kind, path });
                }
            })
            .map_err(|e| AppError::Watcher(e.to_string()))?;

        match target.kind {
            WatchTargetKind::Directory => watcher
                .watch(&target.path, RecursiveMode::Recursive)
                .map_err(|e| AppError::Watcher(e.to_string()))?,
            WatchTargetKind::File => {
                let parent = target
                    .path
                    .parent()
                    .ok_or_else(|| AppError::FileHasNoParentDir(target.path.clone()))?;
                watcher
                    .watch(parent, RecursiveMode::NonRecursive)
                    .map_err(|e| AppError::Watcher(e.to_string()))?;
            }
        }

        self.watcher = Some(watcher);
        Ok(rx)
    }
}
