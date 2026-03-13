use super::codec::{self, RECV_BUFFER};
use super::MllpError;
use std::io::{Read, Write};
use std::net::TcpStream;

/// A blocking, synchronous MLLP client using std::net::TcpStream.
pub struct MllpClient {
    stream: TcpStream,
    encoding: String,
}

impl MllpClient {
    /// Connect to an MLLP server at the given host and port.
    pub fn connect(host: &str, port: u16) -> Result<Self, MllpError> {
        let addr = format!("{}:{}", host, port);
        let stream = TcpStream::connect(&addr)?;
        Ok(MllpClient {
            stream,
            encoding: "utf-8".to_string(),
        })
    }

    /// Connect with a specific encoding.
    pub fn connect_with_encoding(
        host: &str,
        port: u16,
        encoding: &str,
    ) -> Result<Self, MllpError> {
        let mut client = Self::connect(host, port)?;
        client.encoding = encoding.to_string();
        Ok(client)
    }

    /// Send an HL7 message and receive the response.
    pub fn send_message(&mut self, message: &str) -> Result<String, MllpError> {
        let data = message.as_bytes();
        let framed = codec::encode(data);
        self.stream.write_all(&framed)?;
        self.stream.flush()?;

        let mut buf = vec![0u8; RECV_BUFFER];
        let n = self.stream.read(&mut buf)?;
        if n == 0 {
            return Err(MllpError::Protocol("Connection closed".to_string()));
        }

        let response = &buf[..n];
        // Try to decode the MLLP framing
        let payload = codec::decode(response).unwrap_or_else(|| response.to_vec());
        String::from_utf8(payload)
            .map_err(|e| MllpError::Protocol(format!("Invalid UTF-8 response: {}", e)))
    }

    /// Send raw bytes and receive the raw response.
    pub fn send_raw(&mut self, data: &[u8]) -> Result<Vec<u8>, MllpError> {
        self.stream.write_all(data)?;
        self.stream.flush()?;

        let mut buf = vec![0u8; RECV_BUFFER];
        let n = self.stream.read(&mut buf)?;
        Ok(buf[..n].to_vec())
    }

    /// Close the connection.
    pub fn close(self) -> Result<(), MllpError> {
        self.stream.shutdown(std::net::Shutdown::Both)?;
        Ok(())
    }
}
