//! HL7 escape and unescape functions per spec sections 2.10.4 and 2.10.6.

use crate::separators::Separators;
use std::collections::HashMap;

/// Escape an HL7 field value for safe transmission.
///
/// Replaces separator characters, the escape character, carriage returns,
/// and non-printable characters with HL7 escape sequences.
pub fn escape(seps: &Separators, field: &str) -> String {
    escape_with_map(seps, field, None)
}

/// Escape with an optional application-defined escape map.
pub fn escape_with_map(
    seps: &Separators,
    field: &str,
    app_map: Option<&HashMap<char, String>>,
) -> String {
    if field.is_empty() {
        return field.to_string();
    }

    let esc = seps.escape;
    let mut result = String::with_capacity(field.len() * 2);

    for ch in field.chars() {
        // Check application map first
        if let Some(map) = app_map {
            if let Some(replacement) = map.get(&ch) {
                result.push(esc);
                result.push_str(replacement);
                result.push(esc);
                continue;
            }
        }

        // Check default escape sequences
        if ch == seps.field {
            result.push(esc);
            result.push('F');
            result.push(esc);
        } else if ch == seps.repetition {
            result.push(esc);
            result.push('R');
            result.push(esc);
        } else if ch == seps.component {
            result.push(esc);
            result.push('S');
            result.push(esc);
        } else if ch == seps.subcomponent {
            result.push(esc);
            result.push('T');
            result.push(esc);
        } else if ch == esc {
            result.push(esc);
            result.push('E');
            result.push(esc);
        } else if ch == '\r' {
            result.push(esc);
            result.push_str(".br");
            result.push(esc);
        } else if ch.is_ascii() && (' '..='~').contains(&ch) {
            // Printable ASCII
            result.push(ch);
        } else {
            // Hex encode non-printable characters
            let mut buf = [0u8; 4];
            let bytes = ch.encode_utf8(&mut buf).as_bytes();
            result.push(esc);
            result.push('X');
            for &b in bytes {
                result.push_str(&format!("{:02X}", b));
            }
            result.push(esc);
        }
    }

    result
}

/// Unescape HL7 escape sequences in a field value.
///
/// Implements a state machine: normal mode collects output directly,
/// and upon seeing the escape character, switches to collecting mode
/// to gather the escape sequence identifier.
pub fn unescape(seps: &Separators, field: &str) -> String {
    unescape_with_map(seps, field, None)
}

/// Unescape with an optional application-defined map.
pub fn unescape_with_map(
    seps: &Separators,
    field: &str,
    app_map: Option<&HashMap<String, String>>,
) -> String {
    if field.is_empty() {
        return field.to_string();
    }

    let esc = seps.escape;

    // Quick check: if no escape character present, return as-is
    if !field.contains(esc) {
        return field.to_string();
    }

    let mut result = String::with_capacity(field.len());
    let mut collecting = false;
    let mut collected = String::new();

    for ch in field.chars() {
        if !collecting {
            if ch == esc {
                collecting = true;
                collected.clear();
            } else {
                result.push(ch);
            }
        } else if ch == esc {
            // End of escape sequence
            collecting = false;
            let unescaped = resolve_escape(seps, &collected, app_map);
            result.push_str(&unescaped);
            collected.clear();
        } else {
            collected.push(ch);
        }
    }

    // If we were still collecting when the string ended, append what we have
    if collecting {
        result.push(esc);
        result.push_str(&collected);
    }

    result
}

/// Resolve a single escape sequence identifier to its replacement string.
fn resolve_escape(
    seps: &Separators,
    seq: &str,
    app_map: Option<&HashMap<String, String>>,
) -> String {
    // Check application map first
    if let Some(map) = app_map {
        if let Some(replacement) = map.get(seq) {
            return replacement.clone();
        }
    }

    // Standard escape sequences
    match seq {
        "F" => seps.field.to_string(),
        "R" => seps.repetition.to_string(),
        "S" => seps.component.to_string(),
        "T" => seps.subcomponent.to_string(),
        "E" => seps.escape.to_string(),
        "H" | "N" => "_".to_string(), // Highlight on/off
        ".br" | ".sp" => "\r".to_string(),
        ".fi" | ".nf" => String::new(),
        ".in" | ".ti" => "    ".to_string(), // 4 spaces
        ".sk" => " ".to_string(),
        ".ce" => "\r".to_string(),
        _ => {
            // Handle rich text with repetition count: .sp3, .in5, etc.
            if seq.len() > 3 {
                let prefix = &seq[..3];
                let count_str = &seq[3..];
                if let Ok(count) = count_str.parse::<usize>() {
                    let base = match prefix {
                        ".sp" | ".br" | ".ce" => "\r",
                        ".sk" => " ",
                        ".in" | ".ti" => "    ",
                        _ => "",
                    };
                    if !base.is_empty() {
                        return base.repeat(count);
                    }
                }
            }

            // X prefix: hex-encoded bytes
            if let Some(hex_str) = seq.strip_prefix('X') {
                return decode_hex(hex_str);
            }

            // C/M prefix: character set switches (not fully implemented)
            if seq.starts_with('C') || seq.starts_with('M') {
                return String::new();
            }

            // Unknown sequence — return empty
            String::new()
        }
    }
}

/// Decode hex-encoded bytes (e.g., "41" -> "A", "C3A9" -> "é").
fn decode_hex(hex: &str) -> String {
    let mut bytes = Vec::new();
    let chars: Vec<char> = hex.chars().collect();
    let mut i = 0;
    while i + 1 < chars.len() {
        if let Ok(byte) = u8::from_str_radix(&format!("{}{}", chars[i], chars[i + 1]), 16) {
            bytes.push(byte);
        }
        i += 2;
    }
    String::from_utf8_lossy(&bytes).to_string()
}
