use forge_core::NodeId;

#[derive(Debug, Clone, PartialEq)]
pub enum LispValue {
    Nil,
    Bool(bool),
    Number(f64),
    String(String),
    Nodes(Vec<NodeId>),
}
