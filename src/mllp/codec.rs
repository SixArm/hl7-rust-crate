/// Start Block — vertical tab (VT), marks the start of an MLLP message.
pub const SB: u8 = 0x0b;

/// End Block — file separator (FS), marks the end of an MLLP message.
pub const EB: u8 = 0x1c;

/// Carriage Return — follows the end block in MLLP framing.
pub const CR: u8 = 0x0d;

/// Form Feed — alternative separator seen in some non-standard implementations.
pub const FF: u8 = 0x0c;

/// Default socket receive buffer size.
pub const RECV_BUFFER: usize = 4096;

/// Encode a message with MLLP framing: SB + message + EB + CR.
pub fn encode(message: &[u8]) -> Vec<u8> {
    let mut framed = Vec::with_capacity(message.len() + 3);
    framed.push(SB);
    framed.extend_from_slice(message);
    framed.push(EB);
    framed.push(CR);
    framed
}

/// Decode an MLLP-framed message, stripping the SB prefix and EB+CR suffix.
///
/// Returns None if the framing is invalid.
pub fn decode(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 3 {
        return None;
    }
    if data[0] != SB {
        return None;
    }
    // Find EB+CR at the end
    if data[data.len() - 2] != EB || data[data.len() - 1] != CR {
        return None;
    }
    Some(data[1..data.len() - 2].to_vec())
}
