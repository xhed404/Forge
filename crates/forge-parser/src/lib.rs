pub mod cache;
pub mod detector;
pub mod language;

use forge_core::{Diagnostic, ForgeError, Language, Result};
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Debug, Clone)]
pub struct ParsedFile {
    pub path: PathBuf,
    pub language: Language,
    pub content: Vec<u8>,
    pub content_hash: String,
    pub size_bytes: u64,
    pub modified_at: SystemTime,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone)]
pub struct ParserConfig {
    pub max_file_size: u64,
    pub excluded_dirs: Vec<String>,
    pub excluded_extensions: Vec<String>,
    pub parallelism: usize,
    pub encoding: String,
}

impl Default for ParserConfig {
    fn default() -> Self {
        Self {
            max_file_size: 10 * 1024 * 1024,
            excluded_dirs: vec![
                "target".into(),
                "node_modules".into(),
                ".git".into(),
                ".forge".into(),
            ],
            excluded_extensions: vec![],
            parallelism: 0,
            encoding: "utf-8".into(),
        }
    }
}

pub struct ParserLayer {
    config: ParserConfig,
}

impl ParserLayer {
    pub fn new(config: ParserConfig) -> Self {
        Self { config }
    }

    pub fn parse_path(&self, path: impl AsRef<Path>) -> Result<Vec<ParsedFile>> {
        let mut parsed = Vec::new();
        for file in self.collect_files(path.as_ref()) {
            if let Ok(item) = self.parse_file(file) {
                parsed.push(item);
            }
        }
        Ok(parsed)
    }

    pub fn parse_file(&self, path: impl AsRef<Path>) -> Result<ParsedFile> {
        let path = path.as_ref();
        let metadata = fs::metadata(path)?;
        if metadata.len() > self.config.max_file_size {
            return Err(ForgeError::InvalidInput(format!(
                "file too large: {}",
                path.display()
            )));
        }
        let content = fs::read(path)?;
        if is_binary(&content) {
            return Err(ForgeError::InvalidInput(format!(
                "binary file: {}",
                path.display()
            )));
        }
        let language = detector::detect_language(path, &content);
        let content_hash = hash_content(&content);
        Ok(ParsedFile {
            path: path.to_path_buf(),
            language,
            content,
            content_hash,
            size_bytes: metadata.len(),
            modified_at: metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            diagnostics: Vec::new(),
        })
    }

    fn collect_files(&self, path: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        self.collect_into(path, &mut files);
        files
    }

    fn collect_into(&self, path: &Path, files: &mut Vec<PathBuf>) {
        if self.is_excluded(path) {
            return;
        }
        if path.is_file() {
            files.push(path.to_path_buf());
            return;
        }
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                self.collect_into(&entry.path(), files);
            }
        }
    }

    fn is_excluded(&self, path: &Path) -> bool {
        path.components().any(|component| {
            self.config
                .excluded_dirs
                .iter()
                .any(|excluded| component.as_os_str() == excluded.as_str())
        }) || path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| {
                self.config
                    .excluded_extensions
                    .iter()
                    .any(|excluded| excluded == ext)
            })
            .unwrap_or(false)
    }
}

fn hash_content(content: &[u8]) -> String {
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn is_binary(content: &[u8]) -> bool {
    content.iter().take(1024).any(|byte| *byte == 0)
}
