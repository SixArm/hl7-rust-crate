//! HL7 separator and encoding character handling.

use serde::{Deserialize, Serialize};

/// The five HL7 separator characters plus the escape character.
///
/// Default values per HL7 spec: segment=\r, field=|, repetition=~, component=^, subcomponent=&, escape=\
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Separators {
    pub segment: char,
    pub field: char,
    pub repetition: char,
    pub component: char,
    pub subcomponent: char,
    pub escape: char,
}

impl Default for Separators {
    fn default() -> Self {
        Separators {
            segment: '\r',
            field: '|',
            repetition: '~',
            component: '^',
            subcomponent: '&',
            escape: '\\',
        }
    }
}

impl Separators {
    /// Create Separators from the MSH header of an HL7 message.
    ///
    /// Expects the field separator at position 3 and encoding characters
    /// (component, repetition, escape, subcomponent) starting at position 4.
    pub fn from_msh(msh: &str) -> Self {
        let chars: Vec<char> = msh.chars().collect();
        let field_sep = if chars.len() > 3 { chars[3] } else { '|' };

        // Find the encoding characters between position 4 and the next field separator
        let encoding_start = 4;
        let encoding_end = chars[encoding_start..]
            .iter()
            .position(|&c| c == field_sep)
            .map(|p| encoding_start + p)
            .unwrap_or(chars.len());

        let enc: Vec<char> = chars[encoding_start..encoding_end].to_vec();

        Separators {
            segment: '\r',
            field: field_sep,
            component: enc.first().copied().unwrap_or('^'),
            repetition: enc.get(1).copied().unwrap_or('~'),
            escape: enc.get(2).copied().unwrap_or('\\'),
            subcomponent: enc.get(3).copied().unwrap_or('&'),
        }
    }

    /// Return the separators string in the order used by the container hierarchy:
    /// [segment, field, repetition, component, subcomponent]
    pub fn as_string(&self) -> String {
        format!(
            "{}{}{}{}{}",
            self.segment, self.field, self.repetition, self.component, self.subcomponent
        )
    }

    /// Return the encoding characters string as it appears in MSH.2
    /// (component, repetition, escape, subcomponent)
    pub fn encoding_chars(&self) -> String {
        format!(
            "{}{}{}{}",
            self.component, self.repetition, self.escape, self.subcomponent
        )
    }

    /// Get separator at a given level (0=segment, 1=field, 2=repetition, 3=component, 4=subcomponent)
    pub fn at_level(&self, level: usize) -> Option<char> {
        match level {
            0 => Some(self.segment),
            1 => Some(self.field),
            2 => Some(self.repetition),
            3 => Some(self.component),
            4 => Some(self.subcomponent),
            _ => None,
        }
    }
}
