use crate::containers::{Container, Node};
use crate::separators::Separators;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// An HL7 repetition, containing components separated by '^'.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Repetition {
    pub children: Vec<Node>,
    #[serde(skip)]
    pub separators: Arc<Separators>,
}

impl Repetition {
    pub fn new(children: Vec<Node>, separators: Arc<Separators>) -> Self {
        Repetition {
            children,
            separators,
        }
    }
}

impl Container for Repetition {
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
        self.separators.component
    }
}

impl std::fmt::Display for Repetition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sep = self.separators.component.to_string();
        let parts: Vec<String> = self.children.iter().map(|n| n.to_string()).collect();
        write!(f, "{}", parts.join(&sep))
    }
}
