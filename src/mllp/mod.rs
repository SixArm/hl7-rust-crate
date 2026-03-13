//! MLLP (Minimal Lower Layer Protocol) support for HL7 message transport.
//!
//! Provides framing (encode/decode), a synchronous TCP client, and — behind
//! the `mllp` feature flag — async reader/writer streams and a TCP server
//! built on tokio.
//!
//! # Wire Format
//!
//! Each message is framed as: `<VT>` message `<FS><CR>` (`\x0b … \x1c\x0d`).

mod codec;
mod client;

#[cfg(feature = "mllp")]
mod stream;
#[cfg(feature = "mllp")]
mod server;

pub use codec::{SB, EB, CR, FF, RECV_BUFFER, encode, decode};
pub use client::MllpClient;

#[cfg(feature = "mllp")]
pub use stream::{Hl7Reader, Hl7Writer, split_stream};
#[cfg(feature = "mllp")]
pub use server::start_hl7_server;

use thiserror::Error;

/// Errors that can occur during MLLP operations.
#[derive(Debug, Error)]
pub enum MllpError {
    #[error("MLLP protocol error: {0}")]
    Protocol(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("HL7 parse error: {0}")]
    Parse(#[from] crate::error::Hl7Error),
}
