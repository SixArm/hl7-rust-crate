use crate::containers::{Container, Node};
use crate::error::Hl7Result;
use crate::escape;
use crate::separators::Separators;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// An HL7 segment, containing fields separated by '|'.
///
/// The first child (index 0) is the segment name (e.g., "MSH", "PID").
/// For MSH/BHS/FHS segments, the field separator itself is the first field
/// and the encoding characters are the second field — these require special
/// handling during serialization and field extraction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    pub children: Vec<Node>,
    #[serde(skip)]
    pub separators: Arc<Separators>,
}

impl Segment {
    pub fn new(children: Vec<Node>, separators: Arc<Separators>) -> Self {
        Segment {
            children,
            separators,
        }
    }

    /// Get the segment ID (e.g., "MSH", "PID", "OBX").
    pub fn id(&self) -> &str {
        match self.children.first() {
            Some(Node::Leaf(s)) => s.as_str(),
            Some(Node::Field(f)) => {
                if let Some(Node::Leaf(s)) = f.children.first() {
                    return s.as_str();
                }
                ""
            }
            _ => "",
        }
    }

    /// Returns true if this is a header segment (MSH, BHS, FHS).
    pub fn is_header(&self) -> bool {
        let id = self.id();
        id == "MSH" || id == "BHS" || id == "FHS"
    }

    /// Extract a field value from this segment.
    ///
    /// For MSH segments, field_num=1 returns the field separator and
    /// field_num=2 returns the encoding characters — both unescaped.
    ///
    /// All indices are 1-based. Uses HL7 compatibility rules:
    /// - If the tree is deeper than the path, follows the first child to a leaf
    /// - If the tree terminates early and all remaining indices are 1, returns the leaf
    pub fn extract_field(
        &self,
        field_num: usize,
        repeat_num: usize,
        component_num: usize,
        subcomponent_num: usize,
    ) -> Hl7Result<String> {
        // For MSH, field 1 is the separator, field 2 is encoding chars
        if self.is_header() && field_num <= 2 {
            if field_num == 1 {
                return Ok(self.separators.field.to_string());
            }
            // field_num == 2: encoding characters
            if self.children.len() > 1 {
                return Ok(self.children[1].to_string());
            }
            return Ok(self.separators.encoding_chars());
        }

        // For MSH, fields are offset by 1 since MSH.1 (separator) isn't stored
        // as a normal child. The segment name is children[0], encoding chars is
        // children[1], and then MSH.3 starts at children[2].
        let field_idx = if self.is_header() {
            field_num - 1
        } else {
            field_num
        };

        if field_idx >= self.children.len() {
            return Ok(String::new());
        }

        let field_node = &self.children[field_idx];
        let value = extract_from_node(field_node, repeat_num, component_num, subcomponent_num)?;

        // Unescape the value (but not for MSH fields 1 and 2, handled above)
        Ok(escape::unescape(&self.separators, &value))
    }

    /// Assign a value to a specific location within this segment.
    ///
    /// Extends the segment with empty fields as needed to reach the target location.
    pub fn assign_field(
        &mut self,
        value: &str,
        field_num: usize,
        repeat_num: Option<usize>,
        component_num: Option<usize>,
        subcomponent_num: Option<usize>,
    ) -> Hl7Result<()> {
        let field_idx = if self.is_header() {
            field_num - 1
        } else {
            field_num
        };

        // Extend with empty fields if needed
        while self.children.len() <= field_idx {
            self.children.push(Node::Leaf(String::new()));
        }

        // If no sub-addressing, just set the field directly
        let repeat_num = match repeat_num {
            Some(r) => r,
            None => {
                self.children[field_idx] = Node::Leaf(value.to_string());
                return Ok(());
            }
        };

        // Navigate to repetition
        let field = ensure_field(&mut self.children[field_idx], &self.separators);
        while field_children(field).len() < repeat_num {
            push_child(field, Node::Leaf(String::new()));
        }

        let component_num = match component_num {
            Some(c) => c,
            None => {
                set_child(field, repeat_num - 1, Node::Leaf(value.to_string()));
                return Ok(());
            }
        };

        // Navigate to component
        let rep = ensure_repetition(get_child_mut(field, repeat_num - 1), &self.separators);
        while rep_children(rep).len() < component_num {
            push_rep_child(rep, Node::Leaf(String::new()));
        }

        let subcomponent_num = match subcomponent_num {
            Some(s) => s,
            None => {
                set_rep_child(rep, component_num - 1, Node::Leaf(value.to_string()));
                return Ok(());
            }
        };

        // Navigate to subcomponent
        let comp = ensure_component(get_rep_child_mut(rep, component_num - 1), &self.separators);
        while comp_children(comp).len() < subcomponent_num {
            push_comp_child(comp, Node::Leaf(String::new()));
        }
        set_comp_child(comp, subcomponent_num - 1, Node::Leaf(value.to_string()));

        Ok(())
    }
}

// Helper functions for navigating and modifying the tree

fn ensure_field<'a>(node: &'a mut Node, seps: &Arc<Separators>) -> &'a mut Node {
    match node {
        Node::Field(_) => node,
        Node::Leaf(s) => {
            let leaf = Node::Leaf(std::mem::take(s));
            *node = Node::Field(crate::containers::Field::new(vec![leaf], seps.clone()));
            node
        }
        _ => node,
    }
}

fn field_children(node: &Node) -> &[Node] {
    match node {
        Node::Field(f) => &f.children,
        _ => &[],
    }
}

fn push_child(node: &mut Node, child: Node) {
    if let Node::Field(f) = node {
        f.children.push(child);
    }
}

fn set_child(node: &mut Node, idx: usize, child: Node) {
    if let Node::Field(f) = node {
        f.children[idx] = child;
    }
}

fn get_child_mut(node: &mut Node, idx: usize) -> &mut Node {
    match node {
        Node::Field(f) => &mut f.children[idx],
        _ => panic!("expected Field node"),
    }
}

fn ensure_repetition<'a>(node: &'a mut Node, seps: &Arc<Separators>) -> &'a mut Node {
    match node {
        Node::Repetition(_) => node,
        Node::Leaf(s) => {
            let leaf = Node::Leaf(std::mem::take(s));
            *node = Node::Repetition(crate::containers::Repetition::new(vec![leaf], seps.clone()));
            node
        }
        _ => node,
    }
}

fn rep_children(node: &Node) -> &[Node] {
    match node {
        Node::Repetition(r) => &r.children,
        _ => &[],
    }
}

fn push_rep_child(node: &mut Node, child: Node) {
    if let Node::Repetition(r) = node {
        r.children.push(child);
    }
}

fn set_rep_child(node: &mut Node, idx: usize, child: Node) {
    if let Node::Repetition(r) = node {
        r.children[idx] = child;
    }
}

fn get_rep_child_mut(node: &mut Node, idx: usize) -> &mut Node {
    match node {
        Node::Repetition(r) => &mut r.children[idx],
        _ => panic!("expected Repetition node"),
    }
}

fn ensure_component<'a>(node: &'a mut Node, seps: &Arc<Separators>) -> &'a mut Node {
    match node {
        Node::Component(_) => node,
        Node::Leaf(s) => {
            let leaf = Node::Leaf(std::mem::take(s));
            *node = Node::Component(crate::containers::Component::new(vec![leaf], seps.clone()));
            node
        }
        _ => node,
    }
}

fn comp_children(node: &Node) -> &[Node] {
    match node {
        Node::Component(c) => &c.children,
        _ => &[],
    }
}

fn push_comp_child(node: &mut Node, child: Node) {
    if let Node::Component(c) = node {
        c.children.push(child);
    }
}

fn set_comp_child(node: &mut Node, idx: usize, child: Node) {
    if let Node::Component(c) = node {
        c.children[idx] = child;
    }
}

/// Extract a value from a node, navigating through repeat/component/subcomponent levels.
///
/// Implements HL7 compatibility rules for tree depth mismatch.
fn extract_from_node(
    node: &Node,
    repeat_num: usize,
    component_num: usize,
    subcomponent_num: usize,
) -> Hl7Result<String> {
    // Start at the field level — navigate to repetition
    let rep_node = match node {
        Node::Field(f) => {
            if repeat_num == 0 || repeat_num > f.children.len() {
                return Ok(String::new());
            }
            &f.children[repeat_num - 1]
        }
        Node::Leaf(s) => {
            if repeat_num == 1 && component_num == 1 && subcomponent_num == 1 {
                return Ok(s.clone());
            }
            return Ok(String::new());
        }
        other => {
            // If we got a repetition, component, etc. directly, follow through
            return extract_from_rep(other, component_num, subcomponent_num);
        }
    };

    extract_from_rep(rep_node, component_num, subcomponent_num)
}

fn extract_from_rep(node: &Node, component_num: usize, subcomponent_num: usize) -> Hl7Result<String> {
    let comp_node = match node {
        Node::Repetition(r) => {
            if component_num == 0 || component_num > r.children.len() {
                return Ok(String::new());
            }
            &r.children[component_num - 1]
        }
        Node::Leaf(s) => {
            if component_num == 1 && subcomponent_num == 1 {
                return Ok(s.clone());
            }
            return Ok(String::new());
        }
        other => return extract_from_comp(other, subcomponent_num),
    };

    extract_from_comp(comp_node, subcomponent_num)
}

fn extract_from_comp(node: &Node, subcomponent_num: usize) -> Hl7Result<String> {
    match node {
        Node::Component(c) => {
            if subcomponent_num == 0 || subcomponent_num > c.children.len() {
                return Ok(String::new());
            }
            Ok(c.children[subcomponent_num - 1].to_string())
        }
        Node::Leaf(s) => {
            if subcomponent_num == 1 {
                Ok(s.clone())
            } else {
                Ok(String::new())
            }
        }
        other => Ok(other.to_string()),
    }
}

impl Container for Segment {
    fn children(&self) -> &[Node] {
        &self.children
    }

    fn children_mut(&mut self) -> &mut Vec<Node> {
        &mut self.children
    }

    fn separators(&self) -> &Arc<Separators> {
        &self.separators
    }

    fn separator_char(&self) -> char {
        self.separators.field
    }
}

impl std::fmt::Display for Segment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_header() {
            // Special MSH/BHS/FHS handling:
            // children[0] = segment name (e.g., "MSH")
            // children[1] = encoding characters (e.g., "^~\&")
            // children[2..] = remaining fields
            let sep = self.separators.field;
            let name = self.children.first().map(|n| n.to_string()).unwrap_or_default();
            write!(f, "{}{}", name, sep)?;

            if self.children.len() > 1 {
                write!(f, "{}", self.children[1])?;
            }
            for child in self.children.iter().skip(2) {
                write!(f, "{}{}", sep, child)?;
            }
            Ok(())
        } else {
            let sep = self.separators.field.to_string();
            let parts: Vec<String> = self.children.iter().map(|n| n.to_string()).collect();
            write!(f, "{}", parts.join(&sep))
        }
    }
}
