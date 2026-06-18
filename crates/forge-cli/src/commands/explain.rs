use crate::{output::json, OutputFormat, Result};

pub fn run(symbol: String, _format: OutputFormat) -> Result<()> {
    println!("{{\"symbol\":\"{}\"}}", json::string(&symbol));
    Ok(())
}
