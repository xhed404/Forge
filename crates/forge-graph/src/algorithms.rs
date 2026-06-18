use crate::SemanticGraph;
use forge_core::NodeId;
use std::collections::HashSet;

pub fn connected_components(graph: &SemanticGraph) -> Vec<Vec<NodeId>> {
    let mut seen = HashSet::new();
    let mut components = Vec::new();
    for node in &graph.nodes {
        if seen.contains(&node.id) {
            continue;
        }
        let mut component: Vec<NodeId> = graph.reachable(node.id, None).into_iter().collect();
        component.push(node.id);
        for id in &component {
            seen.insert(*id);
        }
        components.push(component);
    }
    components
}

pub fn detect_cycles(graph: &SemanticGraph) -> Vec<Vec<NodeId>> {
    let mut cycles = Vec::new();
    for node in &graph.nodes {
        for next in graph.get_neighbors(node.id, true, None) {
            if graph.shortest_path(next, node.id).is_some() {
                cycles.push(vec![node.id, next]);
            }
        }
    }
    cycles
}
