use std::path::PathBuf;

use crate::application::watch::{FileEvent, WatchTarget, WatchTargetKind};

#[derive(Debug, Clone)]
pub struct MappedEvent {
    pub src_path: PathBuf,
    pub relative_path: PathBuf,
}

pub trait EventMapper {
    fn map(&self, target: &WatchTarget, event: FileEvent) -> Option<MappedEvent>;
}

#[derive(Debug, Default)]
pub struct DefaultEventMapper;

impl DefaultEventMapper {
    pub fn new() -> Self {
        Self
    }
}

impl EventMapper for DefaultEventMapper {
    fn map(&self, target: &WatchTarget, event: FileEvent) -> Option<MappedEvent> {
        match target.kind {
            WatchTargetKind::Directory => {
                let src_path = event.path;
                let relative_path = src_path.strip_prefix(&target.path).ok()?.to_path_buf();
                Some(MappedEvent {
                    src_path,
                    relative_path,
                })
            }
            WatchTargetKind::File => {
                if event.path != target.path {
                    return None;
                }
                let relative_path = target.path.file_name().map(PathBuf::from)?;
                Some(MappedEvent {
                    src_path: target.path.clone(),
                    relative_path,
                })
            }
        }
    }
}
