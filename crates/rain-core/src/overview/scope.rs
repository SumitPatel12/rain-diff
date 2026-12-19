use std::collections::BTreeSet;

use super::{
    GraphDataModel, GraphEdge, GraphFlow, GraphLane, GraphNode, GraphRelation, GraphStore, GraphTable, GraphView, GraphViewScope,
    OverviewGraph,
};

/// Find a view by ID, searching parents before their children.
pub fn find_view<'a>(views: &'a [GraphView], id: &str) -> Option<&'a GraphView> {
    views
        .iter()
        .find_map(|v| if v.id == id { Some(v) } else { find_view(&v.children, id) })
}

/// Elements borrowed from the graph in document order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScopedGraph<'a> {
    pub lanes: Vec<&'a GraphLane>,
    pub nodes: Vec<&'a GraphNode>,
    pub edges: Vec<&'a GraphEdge>,
    pub flows: Vec<&'a GraphFlow>,
    pub stores: Vec<&'a GraphStore>,
    pub tables: Vec<&'a GraphTable>,
    pub relations: Vec<&'a GraphRelation>,
}

fn ids(values: &[String]) -> BTreeSet<&str> {
    values.iter().map(String::as_str).collect()
}

fn scope_model<'a>(model: Option<&'a GraphDataModel>, tables: Option<&[String]>, out: &mut ScopedGraph<'a>) {
    let Some(model) = model else { return };
    let tables = tables.map(ids);
    out.tables = model
        .tables
        .iter()
        .filter(|t| tables.as_ref().is_none_or(|ids| ids.contains(t.id.as_str())))
        .collect();
    let kept: BTreeSet<&str> = out.tables.iter().map(|t| t.id.as_str()).collect();
    let stores: BTreeSet<&str> = out.tables.iter().map(|t| t.store.as_str()).collect();
    out.stores = model.stores.iter().filter(|s| stores.contains(s.id.as_str())).collect();
    out.relations = model
        .relations
        .iter()
        .filter(|r| kept.contains(r.from.table.as_str()) && kept.contains(r.to.table.as_str()))
        .collect();
}

/// Named edges add both endpoints and named flows add all participants.
/// If no edges are named, include every edge between selected nodes.
pub fn resolve_scope<'a>(graph: &'a OverviewGraph, scope: &GraphViewScope) -> ScopedGraph<'a> {
    let mut out = ScopedGraph::default();
    match scope {
        GraphViewScope::All => {
            out.lanes = graph.lanes.iter().collect();
            out.nodes = graph.nodes.iter().collect();
            out.edges = graph.edges.iter().collect();
            out.flows = graph.flows.iter().collect();
            scope_model(graph.data_model.as_ref(), None, &mut out);
        }
        GraphViewScope::Selection {
            lanes,
            nodes,
            edges,
            flows,
            tables,
        } => {
            let mut lane_ids = ids(lanes);
            let mut node_ids = ids(nodes);
            let flow_ids = ids(flows);
            out.flows = graph.flows.iter().filter(|f| flow_ids.contains(f.id.as_str())).collect();
            for flow in &out.flows {
                node_ids.extend(flow.participants.iter().map(|p| p.node.as_str()));
            }
            node_ids.extend(
                graph
                    .nodes
                    .iter()
                    .filter(|n| lane_ids.contains(n.lane.as_str()))
                    .map(|n| n.id.as_str()),
            );
            if edges.is_empty() {
                out.edges = graph
                    .edges
                    .iter()
                    .filter(|e| node_ids.contains(e.from.as_str()) && node_ids.contains(e.to.as_str()))
                    .collect();
            } else {
                let edge_ids = ids(edges);
                for edge in graph.edges.iter().filter(|e| edge_ids.contains(e.id.as_str())) {
                    node_ids.extend([edge.from.as_str(), edge.to.as_str()]);
                    out.edges.push(edge);
                }
            }
            out.nodes = graph.nodes.iter().filter(|n| node_ids.contains(n.id.as_str())).collect();
            lane_ids.extend(out.nodes.iter().map(|n| n.lane.as_str()));
            out.lanes = graph.lanes.iter().filter(|l| lane_ids.contains(l.id.as_str())).collect();
            scope_model(graph.data_model.as_ref(), Some(tables), &mut out);
        }
    }
    out
}
