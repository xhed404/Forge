use crate::SemanticGraph;
use forge_core::NodeId;

pub fn fan_out(graph: &SemanticGraph, node: NodeId) -> usize {
    graph.get_neighbors(node, true, None).len()
}

pub fn fan_in(graph: &SemanticGraph, node: NodeId) -> usize {
    graph.get_neighbors(node, false, None).len()
}
