use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ProjectConfig {
    pub name: String,
    pub languages: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct IndexConfig {
    pub include: Vec<PathBuf>,
    pub exclude: Vec<String>,
    pub max_file_size: u64,
    pub follow_symlinks: bool,
}

#[derive(Debug, Clone)]
pub struct ParserConfig {
    pub parallelism: usize,
    pub encoding: String,
}

#[derive(Debug, Clone)]
pub struct ForgeConfig {
    pub project: ProjectConfig,
    pub index: IndexConfig,
    pub parser: ParserConfig,
}

impl Default for ForgeConfig {
    fn default() -> Self {
        Self {
            project: ProjectConfig {
                name: "forge-project".into(),
                languages: vec!["rust".into(), "c".into(), "cpp".into()],
            },
            index: IndexConfig {
                include: vec![PathBuf::from("src")],
                exclude: vec![
                    "target".into(),
                    "build".into(),
                    "vendor".into(),
                    "node_modules".into(),
                    ".git".into(),
                    ".forge".into(),
                ],
                max_file_size: 10 * 1024 * 1024,
                follow_symlinks: false,
            },
            parser: ParserConfig {
                parallelism: 0,
                encoding: "utf-8".into(),
            },
        }
    }
}
