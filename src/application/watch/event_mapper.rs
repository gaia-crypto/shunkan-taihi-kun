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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::watch::{FileEvent, FileEventKind, WatchTarget, WatchTargetKind};
    use std::path::PathBuf;

    #[test]
    fn maps_directory_event_to_relative_path() {
        let mapper = DefaultEventMapper::new();
        let target = WatchTarget {
            path: PathBuf::from("/root"),
            kind: WatchTargetKind::Directory,
        };

        let event = FileEvent {
            kind: FileEventKind::Modified,
            path: PathBuf::from("/root/sub/file.txt"),
        };

        let mapped = mapper.map(&target, event).expect("should map");
        assert_eq!(mapped.src_path, PathBuf::from("/root/sub/file.txt"));
        assert_eq!(mapped.relative_path, PathBuf::from("sub/file.txt"));
    }

    #[test]
    fn maps_file_event_only_when_path_matches() {
        let mapper = DefaultEventMapper::new();
        let target = WatchTarget {
            path: PathBuf::from("/root/file.txt"),
            kind: WatchTargetKind::File,
        };

        let event = FileEvent {
            kind: FileEventKind::Modified,
            path: PathBuf::from("/root/file.txt"),
        };
        let mapped = mapper.map(&target, event).expect("should map");
        assert_eq!(mapped.src_path, PathBuf::from("/root/file.txt"));
        assert_eq!(mapped.relative_path, PathBuf::from("file.txt"));

        let event = FileEvent {
            kind: FileEventKind::Modified,
            path: PathBuf::from("/root/other.txt"),
        };
        assert!(mapper.map(&target, event).is_none());
    }
}
