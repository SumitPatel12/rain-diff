//! Graph scope resolution and view traversal for the renderer.

use rain_core::overview::GraphView;

pub use rain_core::overview::{ScopedGraph as Scoped, find_view, resolve_scope as resolve};

/// Every view, parents before their children.
pub fn flatten_views(views: &[GraphView]) -> Vec<&GraphView> {
    views
        .iter()
        .flat_map(|v| std::iter::once(v).chain(flatten_views(&v.children)))
        .collect()
}
