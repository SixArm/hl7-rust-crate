//! Path-based field addressing for HL7 messages.

use crate::error::{Hl7Error, Hl7Result};
use serde::{Deserialize, Serialize};

/// Accessor for addressing specific fields within an HL7 message.
///
/// Format: `SEG[n].Fn.Rn.Cn.Sn`
/// where F=Field, R=Repeat, C=Component, S=Sub-Component.
/// All indices are 1-based. The prefix letters are optional.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Accessor {
    pub segment: String,
    pub segment_num: usize,
    pub field_num: Option<usize>,
    pub repeat_num: Option<usize>,
    pub component_num: Option<usize>,
    pub subcomponent_num: Option<usize>,
}

impl Accessor {
    pub fn new(
        segment: &str,
        segment_num: usize,
        field_num: Option<usize>,
        repeat_num: Option<usize>,
        component_num: Option<usize>,
        subcomponent_num: Option<usize>,
    ) -> Self {
        Accessor {
            segment: segment.to_string(),
            segment_num,
            field_num,
            repeat_num,
            component_num,
            subcomponent_num,
        }
    }

    /// Build the string key representation.
    ///
    /// Examples: "PID.3.1.2", "MSH1.9", "OBX.5"
    pub fn key(&self) -> String {
        let mut result = self.segment.clone();
        if self.segment_num != 1 {
            result.push_str(&self.segment_num.to_string());
        }
        if let Some(f) = self.field_num {
            result.push('.');
            result.push_str(&f.to_string());
        }
        if let Some(r) = self.repeat_num {
            result.push('.');
            result.push_str(&r.to_string());
        }
        if let Some(c) = self.component_num {
            result.push('.');
            result.push_str(&c.to_string());
        }
        if let Some(s) = self.subcomponent_num {
            result.push('.');
            result.push_str(&s.to_string());
        }
        result
    }

    /// Parse a key string into an Accessor.
    ///
    /// Accepts formats like "PID.3.1.2", "PID.F3.R1.C2.S2", "MSH1.9"
    pub fn parse_key(key: &str) -> Hl7Result<Self> {
        let parts: Vec<&str> = key.split('.').collect();
        if parts.is_empty() {
            return Err(Hl7Error::InvalidAccessor(format!(
                "Empty accessor key: {}",
                key
            )));
        }

        // Parse segment name and optional segment number
        let seg_part = parts[0];
        if seg_part.len() < 3 {
            return Err(Hl7Error::InvalidAccessor(format!(
                "Segment name too short: {}",
                seg_part
            )));
        }

        let segment = &seg_part[..3];
        let segment_num = if seg_part.len() > 3 {
            seg_part[3..]
                .parse::<usize>()
                .map_err(|_| Hl7Error::InvalidAccessor(format!("Invalid segment number: {}", seg_part)))?
        } else {
            1
        };

        let field_num = parse_part(parts.get(1))?;
        let repeat_num = parse_part(parts.get(2))?;
        let component_num = parse_part(parts.get(3))?;
        let subcomponent_num = parse_part(parts.get(4))?;

        Ok(Accessor {
            segment: segment.to_string(),
            segment_num,
            field_num,
            repeat_num,
            component_num,
            subcomponent_num,
        })
    }
}

impl std::fmt::Display for Accessor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.key())
    }
}

/// Parse a single dot-separated part, stripping an optional F/R/C/S prefix.
fn parse_part(part: Option<&&str>) -> Hl7Result<Option<usize>> {
    match part {
        None => Ok(None),
        Some(s) => {
            let s = s.trim();
            if s.is_empty() {
                return Ok(None);
            }
            let num_str = match s.chars().next() {
                Some('F' | 'f' | 'R' | 'r' | 'C' | 'c' | 'S' | 's') if s.len() > 1 => &s[1..],
                _ => s,
            };
            let n = num_str
                .parse::<usize>()
                .map_err(|_| Hl7Error::InvalidAccessor(format!("Invalid numeric part: {}", s)))?;
            Ok(Some(n))
        }
    }
}
