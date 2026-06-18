use crate::{output::json, OutputFormat, Result};

pub fn run(since: Option<String>, _format: OutputFormat) -> Result<()> {
    let value = since.unwrap_or_default();
    println!("{{\"since\":\"{}\",\"changes\":[]}}", json::string(&value));
    Ok(())
}
