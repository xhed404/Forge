use crate::{output::json, OutputFormat, Result};
use std::path::Path;

pub fn run(project: &Path, _format: OutputFormat) -> Result<()> {
    println!(
        "{{\"project\":\"{}\",\"graph\":{{\"nodes\":[],\"edges\":[]}}}}",
        json::string(&project.display().to_string())
    );
    Ok(())
}
