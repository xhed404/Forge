use crate::{output::json, OutputFormat, Result};
use std::path::PathBuf;

pub fn run(
    file: Option<PathBuf>,
    dry_run: bool,
    apply: bool,
    undo: bool,
    _format: OutputFormat,
) -> Result<()> {
    let file = file
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    println!(
        "{{\"file\":\"{}\",\"dry_run\":{},\"apply\":{},\"undo\":{},\"changes\":[]}}",
        json::string(&file),
        dry_run,
        apply,
        undo
    );
    Ok(())
}
