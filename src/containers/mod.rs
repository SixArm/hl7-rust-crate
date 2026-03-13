//! HL7 container types representing the nested message structure.
//!
//! The hierarchy from outermost to innermost:
//!
//! [`File`] > [`Batch`] > [`Message`] > [`Segment`] > [`Field`] > [`Repetition`] > [`Component`] > sub-component (leaf string)
//!
//! Each level splits on its own separator character:
//! - File/Batch/Message: `\r` (carriage return)
//! - Segment: `|` (pipe)
//! - Field: `~` (tilde, repetition separator)
//! - Repetition: `^` (caret, component separator)
//! - Component: `&` (ampersand, sub-component separator)

mod component;
mod repetition;
mod field;
mod segment;
mod message;
mod batch;
mod file;
mod factory;

pub use component::Component;
pub use repetition::Repetition;
pub use field::Field;
pub use segment::Segment;
pub use message::Message;
pub use batch::Batch;
pub use file::File;
pub use factory::{Factory, DefaultFactory};

use crate::separators::Separators;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// A node in the HL7 tree. Either a leaf string or a container with children.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Node {
    Leaf(String),
    Component(Component),
    Repetition(Repetition),
    Field(Field),
    Segment(Segment),
    Message(Message),
    Batch(Batch),
    File(File),
}

impl Node {
    /// Get the string representation of this node.
    pub fn as_str(&self) -> String {
        match self {
            Node::Leaf(s) => s.clone(),
            Node::Component(c) => c.to_string(),
            Node::Repetition(r) => r.to_string(),
            Node::Field(f) => f.to_string(),
            Node::Segment(s) => s.to_string(),
            Node::Message(m) => m.to_string(),
            Node::Batch(b) => b.to_string(),
            Node::File(f) => f.to_string(),
        }
    }

    /// Try to get the inner string of a Leaf node.
    pub fn as_leaf(&self) -> Option<&str> {
        match self {
            Node::Leaf(s) => Some(s),
            _ => None,
        }
    }
}

impl std::fmt::Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Common interface for all HL7 container types.
pub trait Container {
    /// Get the children of this container.
    fn children(&self) -> &[Node];

    /// Get a mutable reference to the children.
    fn children_mut(&mut self) -> &mut Vec<Node>;

    /// Get the separators for this container.
    fn separators(&self) -> &Arc<Separators>;

    /// Get the separator character used to join children at this level.
    fn separator_char(&self) -> char;
}
