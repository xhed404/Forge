use crate::{OutputFormat, Result};
use forge_indexer::extractor_for;
use forge_parser::{ParserConfig, ParserLayer};
use std::path::Path;

pub fn run(
    project: &Path,
    incremental: bool,
    status: bool,
    stats: bool,
    _format: OutputFormat,
) -> Result<()> {
    let parser = ParserLayer::new(ParserConfig::default());
    let files = parser.parse_path(project)?;
    let mut symbols = 0usize;
    for file in &files {
        symbols += extractor_for(file.language).extract(file).symbols.len();
    }
    println!(
        "{{\"files\":{},\"symbols\":{},\"incremental\":{},\"status\":{},\"stats\":{}}}",
        files.len(),
        symbols,
        incremental,
        status,
        stats
    );
    Ok(())
}
