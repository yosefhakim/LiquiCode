use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq)]
pub struct SpatialRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl SpatialRect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeKind {
    Container,
    Card,
    Button,
    Input,
    SearchBar,
    Table,
    Image,
    Form,
    WhatsAppAction,
    Text,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FluidNode {
    pub id: String,
    pub kind: NodeKind,
    pub label: String,
    pub rect: SpatialRect,
    pub children: Vec<FluidNode>,
    pub bindings: Vec<(String, String)>,
}

impl FluidNode {
    pub fn new(id: impl Into<String>, kind: NodeKind, label: impl Into<String>, rect: SpatialRect) -> Self {
        Self {
            id: id.into(),
            kind,
            label: label.into(),
            rect,
            children: Vec::new(),
            bindings: Vec::new(),
        }
    }

    pub fn bind(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.bindings.push((key.into(), value.into()));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeOutcome {
    Merged { target_id: String, rule: &'static str },
    NeedsAiBridge { source_id: String, target_id: String, reason: String },
    InvalidIndex,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutDirection {
    Row,
    Column,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SolvedGroup {
    pub direction: LayoutDirection,
    pub nodes: Vec<FluidNode>,
}

#[derive(Debug, Default, Clone)]
pub struct FluidTree {
    pub nodes: Vec<FluidNode>,
}

impl FluidTree {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn add_node(&mut self, node: FluidNode) {
        self.nodes.push(node);
    }

    pub fn try_merge(&mut self, source_idx: usize, target_idx: usize) -> MergeOutcome {
        if source_idx >= self.nodes.len() || target_idx >= self.nodes.len() || source_idx == target_idx {
            return MergeOutcome::InvalidIndex;
        }

        let source_kind = self.nodes[source_idx].kind.clone();
        let target_kind = self.nodes[target_idx].kind.clone();
        let source_id = self.nodes[source_idx].id.clone();
        let target_id = self.nodes[target_idx].id.clone();

        let rule: Option<&'static str> = match (&source_kind, &target_kind) {
            (NodeKind::Image, NodeKind::Card) => Some("card_absorbs_cover_image"),
            (NodeKind::SearchBar, NodeKind::Table) => Some("table_enables_live_search"),
            (NodeKind::Input, NodeKind::Form) | (NodeKind::Button, NodeKind::Form) => {
                Some("form_absorbs_control")
            }
            (NodeKind::WhatsAppAction, NodeKind::Form) => Some("form_binds_whatsapp_notify"),
            _ => None,
        };

        if let Some(matched_rule) = rule {
            let source_node = self.nodes.remove(source_idx);
            let adj_target_idx = if source_idx < target_idx { target_idx - 1 } else { target_idx };
            let target = &mut self.nodes[adj_target_idx];

            match matched_rule {
                "table_enables_live_search" => target.bind("searchable", "true"),
                "form_binds_whatsapp_notify" => target.bind("on_submit", "whatsapp_notify"),
                _ => target.children.push(source_node),
            }

            MergeOutcome::Merged {
                target_id,
                rule: matched_rule,
            }
        } else {
            MergeOutcome::NeedsAiBridge {
                source_id,
                target_id,
                reason: format!("No deterministic rule for {:?} -> {:?}", source_kind, target_kind),
            }
        }
    }

    pub fn solve_responsive(&self, row_tolerance: f32) -> Vec<SolvedGroup> {
        let mut sorted = self.nodes.clone();
        sorted.sort_by(|a, b| a.rect.y.partial_cmp(&b.rect.y).unwrap_or(Ordering::Equal));

        let mut groups: Vec<SolvedGroup> = Vec::new();
        for node in sorted {
            if let Some(last) = groups.last_mut() {
                let first_y = last.nodes[0].rect.y;
                if (node.rect.y - first_y).abs() <= row_tolerance {
                    last.nodes.push(node);
                    last.direction = LayoutDirection::Row;
                    continue;
                }
            }
            groups.push(SolvedGroup {
                direction: LayoutDirection::Column,
                nodes: vec![node],
            });
        }

        for group in &mut groups {
            if group.direction == LayoutDirection::Row {
                group.nodes.sort_by(|a, b| a.rect.x.partial_cmp(&b.rect.x).unwrap_or(Ordering::Equal));
            }
        }
        groups
    }

    pub fn emit_html(&self) -> String {
        let groups = self.solve_responsive(24.0);
        let mut out = String::from("<main class=\"flex flex-col gap-6 p-6\">\n");
        for group in groups {
            let cls = match group.direction {
                LayoutDirection::Row => "flex flex-wrap items-center gap-4",
                LayoutDirection::Column => "flex flex-col gap-4",
            };
            out.push_str(&format!("  <section class=\"{cls}\">\n"));
            for node in group.nodes {
                let tag = match node.kind {
                    NodeKind::Button => "button",
                    NodeKind::Input | NodeKind::SearchBar => "input",
                    NodeKind::Form => "form",
                    NodeKind::Table => "table",
                    _ => "div",
                };
                out.push_str(&format!(
                    "    <{tag} id=\"{}\" class=\"rounded-xl border p-4\">{}</{tag}>\n",
                    node.id, node.label
                ));
            }
            out.push_str("  </section>\n");
        }
        out.push_str("</main>");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_search_into_table() {
        let mut tree = FluidTree::new();
        tree.add_node(FluidNode::new("s1", NodeKind::SearchBar, "Search", SpatialRect::new(10.0, 10.0, 120.0, 40.0)));
        tree.add_node(FluidNode::new("t1", NodeKind::Table, "Products", SpatialRect::new(10.0, 60.0, 400.0, 200.0)));

        let res = tree.try_merge(0, 1);
        assert_eq!(
            res,
            MergeOutcome::Merged {
                target_id: "t1".to_string(),
                rule: "table_enables_live_search"
            }
        );
        assert_eq!(tree.nodes.len(), 1);
        assert!(tree.nodes[0].bindings.contains(&("searchable".to_string(), "true".to_string())));
    }

    #[test]
    fn solves_spatial_nodes_into_responsive_rows() {
        let mut tree = FluidTree::new();
        tree.add_node(FluidNode::new("b2", NodeKind::Button, "Right", SpatialRect::new(220.0, 18.0, 100.0, 40.0)));
        tree.add_node(FluidNode::new("b1", NodeKind::Button, "Left", SpatialRect::new(20.0, 10.0, 100.0, 40.0)));

        let groups = tree.solve_responsive(24.0);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].direction, LayoutDirection::Row);
        assert_eq!(groups[0].nodes[0].id, "b1");
        assert_eq!(groups[0].nodes[1].id, "b2");
    }
}
