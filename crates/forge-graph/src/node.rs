use forge_core::{NodeId, Symbol, Value};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub enum NodeKind {
    File,
    Module,
    Function,
    Struct,
    Class,
    Enum,
    Field,
    Variable,
    Type,
    Macro,
    Import,
    Scope,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub id: NodeId,
    pub kind: NodeKind,
    pub symbol: Option<Symbol>,
    pub properties: HashMap<String, Value>,
}
