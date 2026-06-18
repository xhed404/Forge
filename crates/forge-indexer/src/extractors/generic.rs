use crate::{ExtractionResult, SymbolExtractor};
use forge_core::{Location, Symbol, SymbolKind, Visibility};
use forge_parser::ParsedFile;

pub struct GenericExtractor;

impl SymbolExtractor for GenericExtractor {
    fn extract(&self, file: &ParsedFile) -> ExtractionResult {
        let text = String::from_utf8_lossy(&file.content);
        let mut result = ExtractionResult::default();
        for (line_index, line) in text.lines().enumerate() {
            if let Some((kind, name)) = detect(line) {
                result.symbols.push(Symbol {
                    id: result.symbols.len() as u64 + 1,
                    name: name.clone(),
                    qualified_name: name,
                    kind,
                    visibility: visibility(line),
                    location: Location {
                        file: 0,
                        start_line: line_index as u32 + 1,
                        start_col: 1,
                        end_line: line_index as u32 + 1,
                        end_col: line.len() as u32 + 1,
                        byte_range: 0..0,
                    },
                    scope: 0,
                    signature: None,
                    type_info: None,
                    attributes: Vec::new(),
                    documentation: None,
                    references: Vec::new(),
                });
            }
        }
        result
    }
}

fn visibility(line: &str) -> Visibility {
    if line.contains("pub ") || line.contains("public ") {
        Visibility::Public
    } else {
        Visibility::Private
    }
}

fn detect(line: &str) -> Option<(SymbolKind, String)> {
    let trimmed = line.trim_start();
    for marker in ["fn ", "function "] {
        if let Some(name) = after_marker(trimmed, marker) {
            return Some((SymbolKind::Function, name));
        }
    }
    for marker in ["struct ", "class "] {
        if let Some(name) = after_marker(trimmed, marker) {
            return Some((
                if marker == "struct " {
                    SymbolKind::Struct
                } else {
                    SymbolKind::Class
                },
                name,
            ));
        }
    }
    if let Some(name) = after_marker(trimmed, "enum ") {
        return Some((SymbolKind::Enum, name));
    }
    if let Some(name) = after_marker(trimmed, "trait ") {
        return Some((SymbolKind::Trait, name));
    }
    None
}

fn after_marker(line: &str, marker: &str) -> Option<String> {
    let start = line.find(marker)? + marker.len();
    let rest = &line[start..];
    let name: String = rest
        .chars()
        .take_while(|ch| ch.is_alphanumeric() || *ch == '_')
        .collect();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}
