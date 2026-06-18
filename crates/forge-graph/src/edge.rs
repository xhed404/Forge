use forge_core::{EdgeId, NodeId, Value};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub enum EdgeKind {
    Contains,
    DefinedIn,
    ImportedBy,
    Imports,
    Calls,
    CalledBy,
    HasType,
    ReturnsType,
    ParameterType,
    Implements,
    Extends,
    Instantiates,
    Reads,
    Writes,
    DataFlowsTo,
    PassesTo,
    DependsOn,
    DependencyOf,
}

#[derive(Debug, Clone)]
pub struct Edge {
    pub id: EdgeId,
    pub kind: EdgeKind,
    pub source: NodeId,
    pub target: NodeId,
    pub properties: HashMap<String, Value>,
}
