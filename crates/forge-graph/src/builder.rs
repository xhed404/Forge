use crate::{Node, NodeKind, SemanticGraph};
use forge_core::{Symbol, SymbolKind, Value};
use std::collections::HashMap;

pub fn graph_from_symbols(symbols: Vec<Symbol>) -> SemanticGraph {
    let mut graph = SemanticGraph::default();
    for symbol in symbols {
        let kind = match symbol.kind {
            SymbolKind::Function | SymbolKind::Method => NodeKind::Function,
            SymbolKind::Struct => NodeKind::Struct,
            SymbolKind::Class => NodeKind::Class,
            SymbolKind::Enum => NodeKind::Enum,
            SymbolKind::Field | SymbolKind::Property => NodeKind::Field,
            SymbolKind::Variable | SymbolKind::Constant | SymbolKind::Static => NodeKind::Variable,
            SymbolKind::Macro => NodeKind::Macro,
            SymbolKind::Import => NodeKind::Import,
            SymbolKind::Module | SymbolKind::Namespace | SymbolKind::Package => NodeKind::Module,
            _ => NodeKind::Type,
        };
        graph.add_node(Node {
            id: 0,
            kind,
            symbol: Some(symbol),
            properties: HashMap::<String, Value>::new(),
        });
    }
    graph
}
