//! # hl7
//!
//! A Rust library for parsing HL7 v2.x healthcare messages into structured objects.
//!
//! Ported from [python-hl7](https://github.com/johnpaulett/python-hl7) v0.4.6.
//!
//! ## Quick Start
//!
//! ```rust
//! use hl7::{parse, Message};
//!
//! let msg = parse("MSH|^~\\&|SND|FAC|RCV|FAC|||ADT^A01|123|P|2.4\rPID|1||12345\r").unwrap();
//! let patient_id = msg.get("PID.3").unwrap();
//! assert_eq!(patient_id, "12345");
//! ```
//!
//! ## Features
//!
//! - **Parsing**: Parse HL7 v2.x messages, batches, and files with auto-detection
//! - **Field access**: Navigate fields via accessor strings (e.g., `"PID.3.1.2"`)
//! - **Round-trip fidelity**: `parse(s).to_string() == s` for well-formed messages
//! - **Escape handling**: Escape/unescape HL7 special characters per spec 2.10
//! - **ACK generation**: Create acknowledgment messages per spec 2.9.2
//! - **Datetime parsing**: Parse HL7 DTM strings with timezone support
//! - **MLLP protocol**: Network transport (behind `mllp` feature flag)
//! - **Serialization**: All types implement `serde::Serialize` and `serde::Deserialize`
//!
//! ## Cargo Features
//!
//! - **`mllp`** - Enables MLLP (Minimal Lower Layer Protocol) networking via tokio.
//!   Adds async reader/writer streams and a TCP server.

pub mod accessor;
pub mod containers;
pub mod datetime;
pub mod error;
pub mod escape;
pub mod mllp;
pub mod parser;
pub mod separators;
pub mod util;

/// The HL7 Null value per spec section 2.5.3 — represents a field that is
/// present and explicitly blank. Transmitted as two double-quote characters.
pub const NULL: &str = "\"\"";

// Re-exports for convenience
pub use accessor::Accessor;
pub use containers::{
    Batch, Component, Container, DefaultFactory, Factory, Field, File, Message, Node, Repetition,
    Segment,
};
pub use datetime::parse_datetime;
pub use error::{Hl7Error, Hl7Result};
pub use escape::{escape, unescape};
pub use parser::{parse, parse_batch, parse_file, parse_hl7, Hl7Content};
pub use separators::Separators;
pub use util::{generate_message_control_id, isbatch, isfile, ishl7, split_file};
