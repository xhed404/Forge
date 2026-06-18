use crate::{output::json, OutputFormat, Result};
use std::path::Path;

pub fn run(
    _project: &Path,
    name: Option<String>,
    kind: Option<String>,
    regex: Option<String>,
    unused: bool,
    _format: OutputFormat,
) -> Result<()> {
    println!(
        "{{\"name\":\"{}\",\"kind\":\"{}\",\"regex\":\"{}\",\"unused\":{},\"matches\":[]}}",
        json::string(&name.unwrap_or_default()),
        json::string(&kind.unwrap_or_default()),
        json::string(&regex.unwrap_or_default()),
        unused
    );
    Ok(())
}
