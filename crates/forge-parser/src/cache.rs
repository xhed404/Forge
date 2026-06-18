use std::{collections::HashMap, path::PathBuf};

#[derive(Debug, Clone, Default)]
pub struct FileCache {
    entries: HashMap<PathBuf, String>,
}

impl FileCache {
    pub fn is_unchanged(&self, path: &PathBuf, hash: &str) -> bool {
        self.entries
            .get(path)
            .map(|stored| stored == hash)
            .unwrap_or(false)
    }

    pub fn update(&mut self, path: PathBuf, hash: String) {
        self.entries.insert(path, hash);
    }
}
