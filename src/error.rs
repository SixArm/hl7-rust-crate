//! Error types for HL7 parsing and manipulation.

use thiserror::Error;

/// All possible errors from HL7 parsing and manipulation.
///
/// Each variant carries a human-readable description of the problem.
/// The error types mirror the Python exception hierarchy:
/// [`Parse`](Hl7Error::Parse), [`MalformedSegment`](Hl7Error::MalformedSegment),
/// [`MalformedBatch`](Hl7Error::MalformedBatch), [`MalformedFile`](Hl7Error::MalformedFile).
#[derive(Debug, Error, Clone, PartialEq)]
pub enum Hl7Error {
    #[error("Parse error: {0}")]
    Parse(String),

    #[error("Malformed segment: {0}")]
    MalformedSegment(String),

    #[error("Malformed batch: {0}")]
    MalformedBatch(String),

    #[error("Malformed file: {0}")]
    MalformedFile(String),

    #[error("Invalid accessor key: {0}")]
    InvalidAccessor(String),

    #[error("Segment not found: {0}")]
    SegmentNotFound(String),

    #[error("Index out of bounds: {0}")]
    IndexOutOfBounds(String),

    #[error("Invalid datetime: {0}")]
    InvalidDatetime(String),

    #[error("MLLP error: {0}")]
    Mllp(String),
}

pub type Hl7Result<T> = Result<T, Hl7Error>;
