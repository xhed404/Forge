use crate::{output::json, OutputFormat, Result};
use forge_graph::SemanticGraph;
use forge_query::QueryEngine;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn run(
    _project: &Path,
    expression: Option<String>,
    file: Option<PathBuf>,
    interactive: bool,
    _format: OutputFormat,
) -> Result<()> {
    let source = if let Some(file) = file {
        fs::read_to_string(file)?
    } else {
        expression.unwrap_or_else(|| "(find :kind :function)".into())
    };
    let graph = SemanticGraph::default();
    let engine = QueryEngine::new(&graph);
    if interactive {
        println!("{{\"repl\":true}}");
    } else {
        println!(
            "{{\"result\":\"{}\"}}",
            json::string(&format!("{:?}", engine.eval_source(&source)))
        );
    }
    Ok(())
}
