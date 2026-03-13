use crate::containers::{Container, Node};
use crate::separators::Separators;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// An HL7 field, containing repetitions separated by '~'.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Field {
    pub children: Vec<Node>,
    #[serde(skip)]
    pub separators: Arc<Separators>,
}

impl Field {
    pub fn new(children: Vec<Node>, separators: Arc<Separators>) -> Self {
        Field {
            children,
            separators,
        }
    }
}

impl Container for Field {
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
        self.separators.repetition
    }
}

impl std::fmt::Display for Field {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sep = self.separators.repetition.to_string();
        let parts: Vec<String> = self.children.iter().map(|n| n.to_string()).collect();
        write!(f, "{}", parts.join(&sep))
    }
}
