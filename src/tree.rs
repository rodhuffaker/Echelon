//! Pure layout for the ancestor/descendant tree view. Given the parent→child
//! links and a focus person, assign each displayed person a column (generation
//! offset: negative = ancestors to the left, 0 = focus, positive = descendants
//! to the right) and a fractional row. The GUI turns columns/rows into pixels
//! and draws boxes + connectors; keeping the math here makes it testable.

use std::collections::HashMap;

/// A placed person in the tree view.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: String,
    /// Generation offset from the focus: <0 ancestors, 0 focus, >0 descendants.
    pub col: i32,
    /// Vertical position in row units, with the focus at 0.0.
    pub row: f64,
}

/// A connector to draw between a parent and a child, both present in the layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub parent: String,
    pub child: String,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Layout {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

/// Build the hourglass layout centered on `focus`, walking up to `max_up`
/// ancestor generations and `max_down` descendant generations. Missing focus or
/// empty input yields an empty layout. Cycles/repeat visits along a path are cut
/// off (treated as leaves) so the walk always terminates.
pub fn layout(links: &[(String, String)], focus: &str, max_up: u32, max_down: u32) -> Layout {
    let mut parents: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut children: HashMap<&str, Vec<&str>> = HashMap::new();
    for (p, c) in links {
        parents.entry(c.as_str()).or_default().push(p.as_str());
        children.entry(p.as_str()).or_default().push(c.as_str());
    }

    let mut nodes: Vec<Node> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();
    let mut next_leaf: f64 = 0.0;

    // Place ancestors (and the focus itself). Returns the focus's row.
    let focus_row_up = place(
        focus,
        0,
        -1,
        max_up,
        &parents,
        &mut nodes,
        &mut edges,
        &mut next_leaf,
        &mut Vec::new(),
    );

    // Place descendants on their own leaf counter, then align to the focus.
    let mut desc_nodes: Vec<Node> = Vec::new();
    let mut desc_edges: Vec<Edge> = Vec::new();
    let mut desc_leaf: f64 = 0.0;
    let focus_row_down = place(
        focus,
        0,
        1,
        max_down,
        &children,
        &mut desc_nodes,
        &mut desc_edges,
        &mut desc_leaf,
        &mut Vec::new(),
    );
    let shift = focus_row_up - focus_row_down;
    for mut node in desc_nodes {
        if node.col == 0 {
            continue; // focus already placed by the ancestor pass
        }
        node.row += shift;
        nodes.push(node);
    }
    // Descendant edges are stored parent→child; re-orient for the right side.
    for edge in desc_edges {
        edges.push(edge);
    }

    Layout { nodes, edges }
}

/// Recursively place `id` and its relatives one generation per step.
/// `step` is -1 when walking up (relatives are parents) and +1 when walking
/// down (relatives are children). Returns the row assigned to `id`.
#[allow(clippy::too_many_arguments)]
fn place<'a>(
    id: &'a str,
    col: i32,
    step: i32,
    budget: u32,
    relatives: &HashMap<&'a str, Vec<&'a str>>,
    nodes: &mut Vec<Node>,
    edges: &mut Vec<Edge>,
    next_leaf: &mut f64,
    path: &mut Vec<&'a str>,
) -> f64 {
    let next_rel = if budget > 0 && !path.contains(&id) {
        let mut rel: Vec<&str> = relatives.get(id).cloned().unwrap_or_default();
        rel.sort_by_key(|r| crate::tree::id_num(r));
        rel
    } else {
        Vec::new()
    };

    let row = if next_rel.is_empty() {
        let r = *next_leaf;
        *next_leaf += 1.0;
        r
    } else {
        path.push(id);
        let mut rows: Vec<f64> = Vec::with_capacity(next_rel.len());
        for rel in &next_rel {
            let r = place(
                rel,
                col + step,
                step,
                budget - 1,
                relatives,
                nodes,
                edges,
                next_leaf,
                path,
            );
            rows.push(r);
            // Edges are always parent→child.
            if step < 0 {
                edges.push(Edge {
                    parent: (*rel).to_owned(),
                    child: id.to_owned(),
                });
            } else {
                edges.push(Edge {
                    parent: id.to_owned(),
                    child: (*rel).to_owned(),
                });
            }
        }
        path.pop();
        rows.iter().sum::<f64>() / rows.len() as f64
    };

    nodes.push(Node {
        id: id.to_owned(),
        col,
        row,
    });
    row
}

/// Numeric part of an `I<n>` id for stable sibling ordering; non-matching ids
/// sort last.
fn id_num(id: &str) -> i64 {
    id.strip_prefix('I')
        .and_then(|n| n.parse::<i64>().ok())
        .unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(p: &str, c: &str) -> (String, String) {
        (p.to_owned(), c.to_owned())
    }

    #[test]
    fn lone_focus_has_one_node_at_origin() {
        let l = layout(&[], "I1", 4, 4);
        assert_eq!(l.nodes.len(), 1);
        assert_eq!(l.nodes[0].id, "I1");
        assert_eq!(l.nodes[0].col, 0);
        assert_eq!(l.nodes[0].row, 0.0);
        assert!(l.edges.is_empty());
    }

    #[test]
    fn ancestors_go_left_descendants_go_right() {
        // I1 & I2 are parents of I3; I3 is parent of I4.
        let links = [link("I1", "I3"), link("I2", "I3"), link("I3", "I4")];
        let l = layout(&links, "I3", 4, 4);
        let col = |id: &str| l.nodes.iter().find(|n| n.id == id).unwrap().col;
        assert_eq!(col("I3"), 0);
        assert_eq!(col("I1"), -1);
        assert_eq!(col("I2"), -1);
        assert_eq!(col("I4"), 1);
        // Focus is centered between its two parents.
        let focus = l.nodes.iter().find(|n| n.id == "I3").unwrap().row;
        let p1 = l.nodes.iter().find(|n| n.id == "I1").unwrap().row;
        let p2 = l.nodes.iter().find(|n| n.id == "I2").unwrap().row;
        assert!((focus - (p1 + p2) / 2.0).abs() < 1e-9);
        // Edges are parent→child on both sides.
        assert!(l.edges.contains(&Edge {
            parent: "I1".into(),
            child: "I3".into()
        }));
        assert!(l.edges.contains(&Edge {
            parent: "I3".into(),
            child: "I4".into()
        }));
    }

    #[test]
    fn depth_limit_stops_the_walk() {
        let links = [link("I1", "I2"), link("I2", "I3")]; // I3 child, I2 parent, I1 grandparent
        let l = layout(&links, "I3", 1, 0);
        // Only one ancestor generation: I2 shows, I1 does not.
        assert!(l.nodes.iter().any(|n| n.id == "I2"));
        assert!(!l.nodes.iter().any(|n| n.id == "I1"));
    }

    #[test]
    fn focus_appears_exactly_once_with_both_branches() {
        let links = [link("I1", "I2"), link("I2", "I3")];
        let l = layout(&links, "I2", 4, 4);
        let count = l.nodes.iter().filter(|n| n.id == "I2").count();
        assert_eq!(count, 1);
        assert!(l.nodes.iter().any(|n| n.id == "I1" && n.col == -1));
        assert!(l.nodes.iter().any(|n| n.id == "I3" && n.col == 1));
    }
}
