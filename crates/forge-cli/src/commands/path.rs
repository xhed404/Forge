use crate::{output::json, OutputFormat, Result};

pub fn run(from: String, to: String, _format: OutputFormat) -> Result<()> {
    println!(
        "{{\"from\":\"{}\",\"to\":\"{}\",\"path\":[]}}",
        json::string(&from),
        json::string(&to)
    );
    Ok(())
}
