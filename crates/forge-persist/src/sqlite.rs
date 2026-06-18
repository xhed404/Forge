use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct SqliteStore {
    pub path: PathBuf,
}
