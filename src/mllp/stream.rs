use super::codec::{CR, EB, SB};
use super::MllpError;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

/// Async HL7 reader that reads MLLP-framed messages from a TcpStream.
pub struct Hl7Reader {
    reader: tokio::io::BufReader<tokio::net::tcp::OwnedReadHalf>,
}

/// Async HL7 writer that writes MLLP-framed messages to a TcpStream.
pub struct Hl7Writer {
    writer: tokio::net::tcp::OwnedWriteHalf,
}

impl Hl7Reader {
    /// Read an MLLP-framed message from the stream.
    ///
    /// Returns the raw message bytes (without MLLP framing).
    /// Returns None if the connection is closed.
    pub async fn read_message(&mut self) -> Result<Option<Vec<u8>>, MllpError> {
        let mut buf = Vec::new();

        // Read until we find SB
        loop {
            match self.reader.read_u8().await {
                Ok(b) if b == SB => break,
                Ok(_) => continue, // Skip bytes before SB
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
                Err(e) => return Err(MllpError::Io(e)),
            }
        }

        // Read until we find EB + CR
        loop {
            match self.reader.read_u8().await {
                Ok(b) if b == EB => {
                    // Expect CR to follow
                    match self.reader.read_u8().await {
                        Ok(b) if b == CR => break,
                        Ok(b) => {
                            // EB was not followed by CR — include both and continue
                            buf.push(EB);
                            buf.push(b);
                        }
                        Err(e) => return Err(MllpError::Io(e)),
                    }
                }
                Ok(b) => buf.push(b),
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                    return Err(MllpError::Protocol("Unterminated MLLP block".to_string()));
                }
                Err(e) => return Err(MllpError::Io(e)),
            }
        }

        Ok(Some(buf))
    }

    /// Read and parse an MLLP-framed message as an HL7 Message.
    pub async fn read_hl7_message(
        &mut self,
    ) -> Result<Option<crate::containers::Message>, MllpError> {
        match self.read_message().await? {
            Some(bytes) => {
                let text = String::from_utf8(bytes)
                    .map_err(|e| MllpError::Protocol(format!("Invalid UTF-8: {}", e)))?;
                let msg = crate::parser::parse(&text)?;
                Ok(Some(msg))
            }
            None => Ok(None),
        }
    }
}

impl Hl7Writer {
    /// Write an MLLP-framed message to the stream.
    pub async fn write_message(&mut self, data: &[u8]) -> Result<(), MllpError> {
        self.writer.write_u8(SB).await?;
        self.writer.write_all(data).await?;
        self.writer.write_u8(EB).await?;
        self.writer.write_u8(CR).await?;
        self.writer.flush().await?;
        Ok(())
    }

    /// Write an HL7 Message with MLLP framing.
    pub async fn write_hl7_message(
        &mut self,
        message: &crate::containers::Message,
    ) -> Result<(), MllpError> {
        let text = message.to_string();
        self.write_message(text.as_bytes()).await
    }
}

/// Create an HL7 reader/writer pair from a TcpStream.
pub fn split_stream(stream: TcpStream) -> (Hl7Reader, Hl7Writer) {
    let (read_half, write_half) = stream.into_split();
    let reader = Hl7Reader {
        reader: tokio::io::BufReader::new(read_half),
    };
    let writer = Hl7Writer {
        writer: write_half,
    };
    (reader, writer)
}
