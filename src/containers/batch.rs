use crate::containers::{Container, Node, Segment};
use crate::error::{Hl7Error, Hl7Result};
use crate::separators::Separators;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// An HL7 batch, containing messages optionally wrapped in BHS/BTS segments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Batch {
    pub children: Vec<Node>,
    pub header: Option<Segment>,
    pub trailer: Option<Segment>,
    #[serde(skip)]
    pub separators: Arc<Separators>,
}

impl Batch {
    pub fn new(children: Vec<Node>, separators: Arc<Separators>) -> Self {
        Batch {
            children,
            header: None,
            trailer: None,
            separators,
        }
    }

    pub fn set_header(&mut self, segment: Segment) -> Hl7Result<()> {
        if segment.id() != "BHS" {
            return Err(Hl7Error::MalformedSegment(format!(
                "Expected BHS segment, got {}",
                segment.id()
            )));
        }
        self.header = Some(segment);
        Ok(())
    }

    pub fn set_trailer(&mut self, segment: Segment) -> Hl7Result<()> {
        if segment.id() != "BTS" {
            return Err(Hl7Error::MalformedSegment(format!(
                "Expected BTS segment, got {}",
                segment.id()
            )));
        }
        self.trailer = Some(segment);
        Ok(())
    }
}

impl Container for Batch {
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

impl std::fmt::Display for Batch {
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
                // This shouldn't happen with well-formed data.
                // Write what we have.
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
