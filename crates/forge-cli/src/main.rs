use std::{env, error::Error, path::PathBuf};

mod commands;
mod output;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug, Clone, Copy)]
pub enum OutputFormat {
    Json,
    Table,
    Csv,
    Dot,
    Sarif,
    Sexp,
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    let mut project = PathBuf::from(".");
    let mut format = OutputFormat::Json;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--project" => {
                if index + 1 < args.len() {
                    project = PathBuf::from(args.remove(index + 1));
                    args.remove(index);
                } else {
                    index += 1;
                }
            }
            "--format" => {
                if index + 1 < args.len() {
                    format = parse_format(&args.remove(index + 1));
                    args.remove(index);
                } else {
                    index += 1;
                }
            }
            _ => index += 1,
        }
    }
    let command = args.first().map(String::as_str).unwrap_or("help");
    match command {
        "init" => commands::init::run(&project)?,
        "index" => commands::index::run(
            &project,
            args.contains(&"--incremental".into()),
            args.contains(&"--status".into()),
            args.contains(&"--stats".into()),
            format,
        )?,
        "query" => commands::query::run(
            &project,
            args.get(1).cloned(),
            None,
            args.contains(&"--interactive".into()),
            format,
        )?,
        "find" => commands::find::run(
            &project,
            args.get(1).cloned(),
            None,
            None,
            args.contains(&"--unused".into()),
            format,
        )?,
        "graph" => commands::graph::run(
            &project,
            args.get(1).cloned(),
            None,
            None,
            args.contains(&"--cycles".into()),
            format,
        )?,
        "check" => commands::check::run(
            None,
            args.contains(&"--strict".into()),
            args.contains(&"--fix".into()),
            format,
        )?,
        "transform" => commands::transform::run(
            None,
            args.contains(&"--dry-run".into()),
            args.contains(&"--apply".into()),
            args.contains(&"--undo".into()),
            format,
        )?,
        "metrics" => commands::metrics::run(
            &project,
            args.get(1).cloned(),
            args.contains(&"--complexity".into()),
            args.contains(&"--coupling".into()),
            format,
        )?,
        "lsp" => commands::lsp::run()?,
        "explain" => commands::explain::run(args.get(1).cloned().unwrap_or_default(), format)?,
        "path" => commands::path::run(
            args.get(1).cloned().unwrap_or_default(),
            args.get(2).cloned().unwrap_or_default(),
            format,
        )?,
        "diff" => commands::diff::run(None, format)?,
        "blame" => commands::blame::run(args.get(1).cloned().unwrap_or_default(), format)?,
        "export" => commands::export::run(&project, format)?,
        "version" | "--version" | "-V" => commands::version::run()?,
        _ => print_help(),
    }
    Ok(())
}

fn parse_format(value: &str) -> OutputFormat {
    match value {
        "table" => OutputFormat::Table,
        "csv" => OutputFormat::Csv,
        "dot" => OutputFormat::Dot,
        "sarif" => OutputFormat::Sarif,
        "sexp" => OutputFormat::Sexp,
        _ => OutputFormat::Json,
    }
}

fn print_help() {
    println!("forge init|index|query|find|graph|check|transform|metrics|lsp|explain|path|diff|blame|export|version");
}
