use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct WatchConfig {
    pub roots: Vec<PathBuf>,
    pub debounce_ms: u64,
}
