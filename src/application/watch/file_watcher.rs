use std::sync::mpsc::Receiver;

use super::{AppError, FileEvent, WatchTarget};

pub trait FileWatcher {
    fn start(&mut self, target: &WatchTarget) -> Result<Receiver<FileEvent>, AppError>;
}
