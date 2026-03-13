//! Utility functions for HL7 content detection, splitting, and ID generation.

use rand::Rng;

/// Check if the input looks like a single HL7 message.
///
/// Returns true if the input starts with "MSH" and contains no additional MSH segments.
pub fn ishl7(input: &str) -> bool {
    let trimmed = input.trim_start();
    if trimmed.len() < 4 {
        return false;
    }
    if !trimmed.starts_with("MSH") {
        return false;
    }
    let field_sep = trimmed.chars().nth(3).unwrap_or('|');
    // Check there is no second MSH segment
    let search = format!("\rMSH{}", field_sep);
    !trimmed.contains(&search)
}

/// Check if the input looks like an HL7 batch (multiple messages or BHS wrapper).
///
/// Returns true if the input starts with "BHS", or contains multiple MSH segments
/// and does not start with "FHS".
pub fn isbatch(input: &str) -> bool {
    let trimmed = input.trim_start();
    if trimmed.starts_with("BHS") {
        return true;
    }
    if trimmed.starts_with("FHS") {
        return false;
    }
    // Check for multiple MSH segments
    has_multiple_msh(trimmed)
}

/// Check if the input looks like an HL7 file.
///
/// Returns true if the input starts with "FHS", or if it's a batch.
pub fn isfile(input: &str) -> bool {
    let trimmed = input.trim_start();
    if trimmed.starts_with("FHS") {
        return true;
    }
    isbatch(trimmed)
}

/// Split a file-level HL7 string into individual message strings.
///
/// Discards FHS/BHS/FTS/BTS segments and groups lines by MSH headers.
pub fn split_file(input: &str) -> Vec<String> {
    let lines = input.replace("\r\n", "\r").replace('\n', "\r");
    let parts: Vec<&str> = lines.split('\r').collect();

    let mut messages: Vec<String> = Vec::new();
    let mut current: Vec<String> = Vec::new();

    for part in parts {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }

        // Skip header/trailer segments
        if trimmed.starts_with("FHS")
            || trimmed.starts_with("BHS")
            || trimmed.starts_with("FTS")
            || trimmed.starts_with("BTS")
        {
            continue;
        }

        if trimmed.starts_with("MSH") {
            if !current.is_empty() {
                let mut msg = current.join("\r");
                if !msg.ends_with('\r') {
                    msg.push('\r');
                }
                messages.push(msg);
                current.clear();
            }
            current.push(trimmed.to_string());
        } else if !current.is_empty() {
            current.push(trimmed.to_string());
        }
    }

    // Flush last message
    if !current.is_empty() {
        let mut msg = current.join("\r");
        if !msg.ends_with('\r') {
            msg.push('\r');
        }
        messages.push(msg);
    }

    messages
}

/// Generate a 20-character unique message control ID.
///
/// Uses a timestamp-based prefix (16 chars) plus 4 random alphanumeric characters.
pub fn generate_message_control_id() -> String {
    let now = chrono::Utc::now();
    let timestamp = now.format("%y%j%H%M%S%f").to_string();
    // Take first 16 chars of timestamp (stripping decade digit like Python does)
    let ts_part: String = timestamp.chars().skip(1).take(15).collect();

    let mut rng = rand::thread_rng();
    let alphanumerics: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".chars().collect();
    let random_part: String = (0..4)
        .map(|_| alphanumerics[rng.gen_range(0..alphanumerics.len())])
        .collect();

    // Pad to ensure 16 chars for timestamp part
    let ts_padded: String = if ts_part.len() < 16 {
        format!("{:0<16}", ts_part)
    } else {
        ts_part[..16].to_string()
    };

    format!("{}{}", ts_padded, random_part)
}

/// Check if input contains multiple MSH segments.
fn has_multiple_msh(input: &str) -> bool {
    let first_msh = input.find("MSH");
    if let Some(pos) = first_msh {
        let after_first = &input[pos + 3..];
        // Look for \rMSH
        after_first.contains("\rMSH")
    } else {
        false
    }
}
