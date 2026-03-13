use crate::containers::{Container, Node, Segment};
use crate::error::{Hl7Error, Hl7Result};
use crate::separators::Separators;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// An HL7 file, containing batches optionally wrapped in FHS/FTS segments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct File {
    pub children: Vec<Node>,
    pub header: Option<Segment>,
    pub trailer: Option<Segment>,
    #[serde(skip)]
    pub separators: Arc<Separators>,
}

impl File {
    pub fn new(children: Vec<Node>, separators: Arc<Separators>) -> Self {
        File {
            children,
            header: None,
            trailer: None,
            separators,
        }
    }

    pub fn set_header(&mut self, segment: Segment) -> Hl7Result<()> {
        if segment.id() != "FHS" {
            return Err(Hl7Error::MalformedSegment(format!(
                "Expected FHS segment, got {}",
                segment.id()
            )));
        }
        self.header = Some(segment);
        Ok(())
    }

    pub fn set_trailer(&mut self, segment: Segment) -> Hl7Result<()> {
        if segment.id() != "FTS" {
            return Err(Hl7Error::MalformedSegment(format!(
                "Expected FTS segment, got {}",
                segment.id()
            )));
        }
        self.trailer = Some(segment);
        Ok(())
    }
}

impl Container for File {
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
        self.separators.segment
    }
}

impl std::fmt::Display for File {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sep = self.separators.segment;
        match (&self.header, &self.trailer) {
            (Some(h), Some(t)) => {
                write!(f, "{}{}", h, sep)?;
                for child in &self.children {
                    write!(f, "{}", child)?;
                }
                write!(f, "{}{}", t, sep)
            }
            (None, None) => {
                for child in &self.children {
                    write!(f, "{}", child)?;
                }
                Ok(())
            }
            (Some(_), None) | (None, Some(_)) => {
                if let Some(h) = &self.header {
                    write!(f, "{}{}", h, sep)?;
                }
                for child in &self.children {
                    write!(f, "{}", child)?;
                }
                if let Some(t) = &self.trailer {
                    write!(f, "{}{}", t, sep)?;
                }
                Ok(())
            }
        }
    }
}
