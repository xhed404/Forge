use crate::{Edge, EdgeKind, Node, NodeKind};
use forge_core::{EdgeId, NodeId};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Default)]
pub struct SemanticGraph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub node_by_id: HashMap<NodeId, usize>,
    pub nodes_by_kind: HashMap<NodeKind, Vec<NodeId>>,
    pub nodes_by_name: HashMap<String, Vec<NodeId>>,
    pub outgoing_edges: HashMap<NodeId, Vec<EdgeId>>,
    pub incoming_edges: HashMap<NodeId, Vec<EdgeId>>,
    pub edges_by_kind: HashMap<EdgeKind, Vec<EdgeId>>,
    next_node_id: NodeId,
    next_edge_id: EdgeId,
}

impl SemanticGraph {
    pub fn add_node(&mut self, mut node: Node) -> NodeId {
        if node.id == 0 {
            self.next_node_id += 1;
            node.id = self.next_node_id;
        }
        let id = node.id;
        self.node_by_id.insert(id, self.nodes.len());
        self.nodes_by_kind.entry(node.kind).or_default().push(id);
        if let Some(symbol) = &node.symbol {
            self.nodes_by_name
                .entry(symbol.name.clone())
                .or_default()
                .push(id);
        }
        self.nodes.push(node);
        id
    }

    pub fn add_edge(&mut self, source: NodeId, target: NodeId, kind: EdgeKind) -> EdgeId {
        self.next_edge_id += 1;
        let id = self.next_edge_id;
        self.edges.push(Edge {
            id,
            kind,
            source,
            target,
            properties: HashMap::new(),
        });
        self.outgoing_edges.entry(source).or_default().push(id);
        self.incoming_edges.entry(target).or_default().push(id);
        self.edges_by_kind.entry(kind).or_default().push(id);
        id
    }

    pub fn get_node(&self, id: NodeId) -> Option<&Node> {
        self.node_by_id
            .get(&id)
            .and_then(|index| self.nodes.get(*index))
    }

    pub fn get_neighbors(&self, id: NodeId, outgoing: bool, kind: Option<EdgeKind>) -> Vec<NodeId> {
        let ids = if outgoing {
            self.outgoing_edges.get(&id)
        } else {
            self.incoming_edges.get(&id)
        };
        ids.into_iter()
            .flatten()
            .filter_map(|edge_id| self.edges.iter().find(|edge| edge.id == *edge_id))
            .filter(|edge| kind.map(|k| k == edge.kind).unwrap_or(true))
            .map(|edge| if outgoing { edge.target } else { edge.source })
            .collect()
    }

    pub fn reachable(&self, from: NodeId, kind: Option<EdgeKind>) -> HashSet<NodeId> {
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([from]);
        while let Some(id) = queue.pop_front() {
            for next in self.get_neighbors(id, true, kind) {
                if seen.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        seen
    }

    pub fn shortest_path(&self, from: NodeId, to: NodeId) -> Option<Vec<NodeId>> {
        let mut queue = VecDeque::from([from]);
        let mut previous = HashMap::new();
        let mut seen = HashSet::from([from]);
        while let Some(id) = queue.pop_front() {
            if id == to {
                let mut path = vec![to];
                let mut current = to;
                while let Some(prev) = previous.get(&current) {
                    path.push(*prev);
                    current = *prev;
                }
                path.reverse();
                return Some(path);
            }
            for next in self.get_neighbors(id, true, None) {
                if seen.insert(next) {
                    previous.insert(next, id);
                    queue.push_back(next);
                }
            }
        }
        None
    }

    pub fn find_nodes(&self, kind: Option<NodeKind>, name: Option<&str>) -> Vec<NodeId> {
        self.nodes
            .iter()
            .filter(|node| kind.map(|k| k == node.kind).unwrap_or(true))
            .filter(|node| {
                name.map(|n| {
                    node.symbol
                        .as_ref()
                        .map(|s| s.name.contains(n))
                        .unwrap_or(false)
                })
                .unwrap_or(true)
            })
            .map(|node| node.id)
            .collect()
    }
}
