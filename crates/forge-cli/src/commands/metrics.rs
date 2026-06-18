use crate::{output::json, OutputFormat, Result};
use std::path::Path;

pub fn run(
    _project: &Path,
    symbol: Option<String>,
    complexity: bool,
    coupling: bool,
    _format: OutputFormat,
) -> Result<()> {
    println!(
        "{{\"symbol\":\"{}\",\"complexity\":{},\"coupling\":{}}}",
        json::string(&symbol.unwrap_or_default()),
        complexity,
        coupling
    );
    Ok(())
}
