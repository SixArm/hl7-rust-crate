use crate::containers::{Container, Node};
use crate::separators::Separators;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// An HL7 component, containing sub-component strings separated by '&'.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Component {
    pub children: Vec<Node>,
    #[serde(skip)]
    pub separators: Arc<Separators>,
}

impl Component {
    pub fn new(children: Vec<Node>, separators: Arc<Separators>) -> Self {
        Component {
            children,
            separators,
        }
    }

    pub fn from_string(s: &str, separators: Arc<Separators>) -> Self {
        let sep = separators.subcomponent;
        let children = s
            .split(sep)
            .map(|part| Node::Leaf(part.to_string()))
            .collect();
        Component {
            children,
            separators,
        }
    }
}

impl Container for Component {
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
        self.separators.subcomponent
    }
}

impl std::fmt::Display for Component {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sep = self.separators.subcomponent.to_string();
        let parts: Vec<String> = self.children.iter().map(|n| n.to_string()).collect();
        write!(f, "{}", parts.join(&sep))
    }
}
