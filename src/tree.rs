//! Pure layouts for ancestor, descendant, hourglass, fan, and family group
//! views. Given the parent→child links and a focus person, assign each displayed person a column (generation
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

/// Build a layout centered on `focus`, walking up to `max_up`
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

    // Pedigree collapse can reach the same person through two ancestral
    // paths. Keep one box per person, preferring the occurrence closest to
    // the focus generation, and retain every distinct edge into that box.
    let mut unique_nodes: Vec<Node> = Vec::new();
    let mut node_index: HashMap<String, usize> = HashMap::new();
    for node in nodes {
        if let Some(index) = node_index.get(&node.id).copied() {
            if node.col.abs() < unique_nodes[index].col.abs() {
                unique_nodes[index] = node;
            }
        } else {
            node_index.insert(node.id.clone(), unique_nodes.len());
            unique_nodes.push(node);
        }
    }
    let mut unique_edges = Vec::new();
    let mut seen_edges = std::collections::HashSet::new();
    for edge in edges {
        if edge.parent != edge.child
            && node_index.contains_key(&edge.parent)
            && node_index.contains_key(&edge.child)
            && seen_edges.insert((edge.parent.clone(), edge.child.clone()))
        {
            unique_edges.push(edge);
        }
    }
    Layout {
        nodes: unique_nodes,
        edges: unique_edges,
    }
}

/// Place an ancestor-only layout along a broad semicircular fan. The focus
/// sits at the bottom center; each earlier generation occupies a larger arc.
pub fn fan_positions(
    layout: &Layout,
    center_x: f64,
    center_y: f64,
    radius_step: f64,
) -> HashMap<String, (f64, f64)> {
    let mut generations: HashMap<i32, Vec<&Node>> = HashMap::new();
    for node in &layout.nodes {
        generations.entry(-node.col).or_default().push(node);
    }
    let mut positions = HashMap::new();
    for (generation, nodes) in generations {
        if generation <= 0 {
            for node in nodes {
                positions.insert(node.id.clone(), (center_x, center_y));
            }
            continue;
        }
        let mut nodes = nodes;
        nodes.sort_by(|a, b| a.row.total_cmp(&b.row));
        let radius = generation as f64 * radius_step;
        let start = 165_f64.to_radians();
        let end = 375_f64.to_radians();
        for (index, node) in nodes.iter().enumerate() {
            let fraction = if nodes.len() <= 1 {
                0.5
            } else {
                index as f64 / (nodes.len() - 1) as f64
            };
            let angle = start + (end - start) * fraction;
            positions.insert(
                node.id.clone(),
                (
                    center_x + radius * angle.cos(),
                    center_y + radius * angle.sin(),
                ),
            );
        }
    }
    positions
}

/// Build a compact family group around one person: their parents, partners,
/// and children. Partner links use the same edge shape as family links, while
/// relationship labels are supplied separately by the application.
pub fn family_group_layout(
    links: &[(String, String)],
    marriages: &[crate::Event],
    focus: &str,
) -> Layout {
    let parents: Vec<&str> = links
        .iter()
        .filter(|(_, child)| child == focus)
        .map(|(parent, _)| parent.as_str())
        .collect();
    let children: Vec<&str> = links
        .iter()
        .filter(|(parent, _)| parent == focus)
        .map(|(_, child)| child.as_str())
        .collect();
    let mut partners: Vec<&str> = marriages
        .iter()
        .filter_map(|marriage| {
            if marriage.person == focus {
                marriage.partner.as_deref()
            } else if marriage.partner.as_deref() == Some(focus) {
                Some(marriage.person.as_str())
            } else {
                None
            }
        })
        .collect();
    partners.sort_by_key(|id| id_num(id));
    partners.dedup();

    let mut nodes = vec![Node {
        id: focus.to_owned(),
        col: 0,
        row: 0.0,
    }];
    let mut edges = Vec::new();
    let mut included = std::collections::HashSet::from([focus.to_owned()]);
    let mut add_group = |ids: Vec<&str>, col: i32, link_focus: bool| {
        let count = ids.len();
        for (index, id) in ids.into_iter().enumerate() {
            if !included.insert(id.to_owned()) {
                continue;
            }
            let row = index as f64 - (count.saturating_sub(1) as f64 / 2.0);
            nodes.push(Node {
                id: id.to_owned(),
                col,
                row,
            });
            if link_focus {
                let (parent, child) = if col < 0 || col == 2 {
                    if col < 0 { (id, focus) } else { (focus, id) }
                } else {
                    (focus, id)
                };
                edges.push(Edge {
                    parent: parent.to_owned(),
                    child: child.to_owned(),
                });
            }
        }
    };
    add_group(parents.clone(), -1, true);
    add_group(partners.clone(), 1, true);
    add_group(children.clone(), 2, true);
    for (parent, child) in links {
        if included.contains(parent) && included.contains(child) {
            edges.push(Edge {
                parent: parent.clone(),
                child: child.clone(),
            });
        }
    }
    let mut seen = std::collections::HashSet::new();
    edges.retain(|edge| {
        edge.parent != edge.child && seen.insert((edge.parent.clone(), edge.child.clone()))
    });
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
