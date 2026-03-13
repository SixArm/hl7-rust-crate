use crate::containers::*;
use crate::separators::Separators;
use std::sync::Arc;

/// Factory trait for creating HL7 container types.
///
/// Can be implemented to create custom container subclasses.
pub trait Factory {
    fn create_component(&self, children: Vec<Node>, separators: Arc<Separators>) -> Component {
        Component::new(children, separators)
    }

    fn create_repetition(&self, children: Vec<Node>, separators: Arc<Separators>) -> Repetition {
        Repetition::new(children, separators)
    }

    fn create_field(&self, children: Vec<Node>, separators: Arc<Separators>) -> Field {
        Field::new(children, separators)
    }

    fn create_segment(&self, children: Vec<Node>, separators: Arc<Separators>) -> Segment {
        Segment::new(children, separators)
    }

    fn create_message(&self, children: Vec<Node>, separators: Arc<Separators>) -> Message {
        Message::new(children, separators)
    }

    fn create_batch(&self, children: Vec<Node>, separators: Arc<Separators>) -> Batch {
        Batch::new(children, separators)
    }

    fn create_file(&self, children: Vec<Node>, separators: Arc<Separators>) -> File {
        File::new(children, separators)
    }
}

/// The default factory implementation.
#[derive(Debug, Clone, Default)]
pub struct DefaultFactory;

impl Factory for DefaultFactory {}
