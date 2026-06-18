use crate::{output::json, OutputFormat, Result};
use std::path::Path;

pub fn run(
    _project: &Path,
    symbol: Option<String>,
    deps: Option<String>,
    depth: Option<usize>,
    cycles: bool,
    _format: OutputFormat,
) -> Result<()> {
    println!("{{\"symbol\":\"{}\",\"deps\":\"{}\",\"depth\":{},\"cycles\":{},\"nodes\":[],\"edges\":[]}}", json::string(&symbol.unwrap_or_default()), json::string(&deps.unwrap_or_default()), depth.unwrap_or(0), cycles);
    Ok(())
}
