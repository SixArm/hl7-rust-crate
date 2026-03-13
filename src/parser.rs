//! HL7 message parsing — split raw text into the container hierarchy.
//!
//! Entry points:
//! - [`parse`] — single message
//! - [`parse_batch`] — batch (multiple messages, optional BHS/BTS)
//! - [`parse_file`] — file (multiple batches, optional FHS/FTS)
//! - [`parse_hl7`] — auto-detect and parse

use crate::containers::*;
use crate::error::{Hl7Error, Hl7Result};
use crate::separators::Separators;
use std::sync::Arc;

/// Parse a single HL7 message string into a [`Message`].
pub fn parse(input: &str) -> Hl7Result<Message> {
    let input = input.trim_matches(|c: char| c.is_whitespace() && c != '\r');

    if input.is_empty() {
        return Err(Hl7Error::Parse("Empty input".to_string()));
    }

    let seps = Arc::new(extract_separators(input)?);
    let plan = ParsePlan::new(seps.clone());

    let segments = split_into_segments(input, &seps);
    let mut children = Vec::new();

    for (i, seg_text) in segments.iter().enumerate() {
        if seg_text.is_empty() {
            continue;
        }
        let segment = parse_segment(seg_text, &seps, &plan, i == 0)?;
        children.push(Node::Segment(segment));
    }

    Ok(Message::new(children, seps))
}

/// Parse a batch (multiple messages, optionally wrapped in BHS/BTS).
pub fn parse_batch(input: &str) -> Hl7Result<Batch> {
    let input = input.trim_matches(|c: char| c.is_whitespace() && c != '\r');

    if input.is_empty() {
        return Err(Hl7Error::Parse("Empty input".to_string()));
    }

    let lines = split_lines(input);
    let mut bhs_line: Option<String> = None;
    let mut bts_line: Option<String> = None;
    let mut current_message_lines: Vec<String> = Vec::new();
    let mut messages: Vec<String> = Vec::new();

    for line in &lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if trimmed.starts_with("BHS") {
            if bhs_line.is_some() {
                return Err(Hl7Error::Parse("Multiple BHS segments found".to_string()));
            }
            bhs_line = Some(trimmed.to_string());
        } else if trimmed.starts_with("BTS") {
            bts_line = Some(trimmed.to_string());
        } else if trimmed.starts_with("MSH") {
            // Start a new message
            if !current_message_lines.is_empty() {
                messages.push(current_message_lines.join("\r"));
                current_message_lines.clear();
            }
            current_message_lines.push(trimmed.to_string());
        } else {
            if current_message_lines.is_empty() && bhs_line.is_none() {
                return Err(Hl7Error::Parse(format!(
                    "Segment {} found before MSH",
                    &trimmed[..3.min(trimmed.len())]
                )));
            }
            if !current_message_lines.is_empty() {
                current_message_lines.push(trimmed.to_string());
            }
        }
    }

    // Flush last message
    if !current_message_lines.is_empty() {
        messages.push(current_message_lines.join("\r"));
    }

    // Determine separators from BHS or first MSH
    let sep_source = bhs_line.as_deref().or(messages.first().map(|s| s.as_str()));
    let seps = match sep_source {
        Some(s) => Arc::new(extract_separators(s)?),
        None => Arc::new(Separators::default()),
    };

    // Parse each message
    let mut children = Vec::new();
    for msg_text in &messages {
        let msg = parse(msg_text)?;
        children.push(Node::Message(msg));
    }

    let mut batch = Batch::new(children, seps.clone());

    // Set header/trailer if present
    if let Some(bhs) = &bhs_line {
        let bhs_seg = parse_single_segment(bhs, &seps)?;
        batch.set_header(bhs_seg)?;
    }

    if let Some(bts) = &bts_line {
        let bts_seg = parse_single_segment(bts, &seps)?;
        batch.set_trailer(bts_seg)?;
    } else if bhs_line.is_some() {
        // If BHS present but no BTS, create a default BTS
        let bts_str = format!("BTS{}{}", seps.field, messages.len());
        let bts_seg = parse_single_segment(&bts_str, &seps)?;
        batch.set_trailer(bts_seg)?;
    }

    Ok(batch)
}

/// Parse a file (multiple batches, optionally wrapped in FHS/FTS).
pub fn parse_file(input: &str) -> Hl7Result<File> {
    let input = input.trim_matches(|c: char| c.is_whitespace() && c != '\r');

    if input.is_empty() {
        return Err(Hl7Error::Parse("Empty input".to_string()));
    }

    let lines = split_lines(input);
    let mut fhs_line: Option<String> = None;
    let mut fts_line: Option<String> = None;

    // Group lines into batches
    struct BatchData {
        bhs: Option<String>,
        bts: Option<String>,
        messages: Vec<Vec<String>>,
        current_msg: Vec<String>,
    }

    let mut batches: Vec<BatchData> = Vec::new();
    let mut current_batch: Option<BatchData> = None;
    let mut default_batch: Option<BatchData> = None;

    for line in &lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if trimmed.starts_with("FHS") {
            if fhs_line.is_some() {
                return Err(Hl7Error::Parse("Multiple FHS segments found".to_string()));
            }
            fhs_line = Some(trimmed.to_string());
        } else if trimmed.starts_with("FTS") {
            fts_line = Some(trimmed.to_string());
        } else if trimmed.starts_with("BHS") {
            // Flush current batch if any
            if let Some(mut batch) = current_batch.take() {
                if !batch.current_msg.is_empty() {
                    let msg = std::mem::take(&mut batch.current_msg);
                    batch.messages.push(msg);
                }
                batches.push(batch);
            }
            current_batch = Some(BatchData {
                bhs: Some(trimmed.to_string()),
                bts: None,
                messages: Vec::new(),
                current_msg: Vec::new(),
            });
        } else if trimmed.starts_with("BTS") {
            if let Some(batch) = current_batch.as_mut() {
                batch.bts = Some(trimmed.to_string());
                // Flush current message
                if !batch.current_msg.is_empty() {
                    let msg = std::mem::take(&mut batch.current_msg);
                    batch.messages.push(msg);
                }
                batches.push(current_batch.take().unwrap());
            }
        } else if trimmed.starts_with("MSH") {
            let batch = current_batch.get_or_insert_with(|| {
                default_batch.take().unwrap_or(BatchData {
                    bhs: None,
                    bts: None,
                    messages: Vec::new(),
                    current_msg: Vec::new(),
                })
            });
            if !batch.current_msg.is_empty() {
                let msg = std::mem::take(&mut batch.current_msg);
                batch.messages.push(msg);
            }
            batch.current_msg.push(trimmed.to_string());
        } else if let Some(batch) = current_batch.as_mut() {
            if !batch.current_msg.is_empty() {
                batch.current_msg.push(trimmed.to_string());
            }
        }
    }

    // Flush remaining
    if let Some(mut batch) = current_batch.take() {
        if !batch.current_msg.is_empty() {
            let msg = std::mem::take(&mut batch.current_msg);
            batch.messages.push(msg);
        }
        batches.push(batch);
    }

    // Determine separators
    let sep_source = fhs_line.as_deref().or_else(|| {
        batches.first().and_then(|b| {
            b.bhs
                .as_deref()
                .or_else(|| b.messages.first().map(|m| m[0].as_str()))
        })
    });
    let seps = match sep_source {
        Some(s) => Arc::new(extract_separators(s)?),
        None => Arc::new(Separators::default()),
    };

    // Build batch objects
    let mut children = Vec::new();
    for batch_data in batches {
        let mut batch_msgs = Vec::new();
        for msg_lines in &batch_data.messages {
            let msg_text = msg_lines.join("\r");
            let msg = parse(&msg_text)?;
            batch_msgs.push(Node::Message(msg));
        }

        let mut batch = Batch::new(batch_msgs, seps.clone());
        if let Some(bhs) = &batch_data.bhs {
            let bhs_seg = parse_single_segment(bhs, &seps)?;
            batch.set_header(bhs_seg)?;
        }
        if let Some(bts) = &batch_data.bts {
            let bts_seg = parse_single_segment(bts, &seps)?;
            batch.set_trailer(bts_seg)?;
        } else if batch_data.bhs.is_some() {
            let bts_str = format!("BTS{}{}", seps.field, batch_data.messages.len());
            let bts_seg = parse_single_segment(&bts_str, &seps)?;
            batch.set_trailer(bts_seg)?;
        }
        children.push(Node::Batch(batch));
    }

    let mut file = File::new(children, seps.clone());

    if let Some(fhs) = &fhs_line {
        let fhs_seg = parse_single_segment(fhs, &seps)?;
        file.set_header(fhs_seg)?;
    }
    if let Some(fts) = &fts_line {
        let fts_seg = parse_single_segment(fts, &seps)?;
        file.set_trailer(fts_seg)?;
    } else if fhs_line.is_some() {
        let fts_str = format!("FTS{}{}", seps.field, file.children.len());
        let fts_seg = parse_single_segment(&fts_str, &seps)?;
        file.set_trailer(fts_seg)?;
    }

    Ok(file)
}

/// Auto-detect the type of HL7 content and parse accordingly.
pub fn parse_hl7(input: &str) -> Hl7Result<Hl7Content> {
    let trimmed = input.trim_matches(|c: char| c.is_whitespace() && c != '\r');

    // Check in order: single message first, then batch, then file.
    // isfile() returns true for batches too, so we must check isbatch before isfile.
    if crate::util::ishl7(trimmed) {
        Ok(Hl7Content::Message(parse(trimmed)?))
    } else if trimmed.starts_with("FHS") {
        // Only treat as file if it starts with FHS
        Ok(Hl7Content::File(parse_file(trimmed)?))
    } else if crate::util::isbatch(trimmed) {
        Ok(Hl7Content::Batch(parse_batch(trimmed)?))
    } else {
        Err(Hl7Error::Parse(
            "Input does not appear to be valid HL7".to_string(),
        ))
    }
}

/// The result of parse_hl7 — could be a Message, Batch, or File.
#[derive(Debug, Clone)]
pub enum Hl7Content {
    Message(Message),
    Batch(Batch),
    File(File),
}

// --- Internal parsing helpers ---

/// Extract separators from the first header segment (MSH, BHS, or FHS).
fn extract_separators(input: &str) -> Hl7Result<Separators> {
    let first_line = input.lines().next().unwrap_or(input);
    let first_line = first_line.split('\r').next().unwrap_or(first_line);

    if first_line.len() < 4 {
        return Err(Hl7Error::Parse(
            "Input too short to extract separators".to_string(),
        ));
    }

    let prefix = &first_line[..3];
    if prefix != "MSH" && prefix != "BHS" && prefix != "FHS" {
        return Err(Hl7Error::Parse(format!(
            "Expected MSH, BHS, or FHS header, got '{}'",
            prefix
        )));
    }

    Ok(Separators::from_msh(first_line))
}

/// Split input into segment strings by \r, also handling \n and \r\n.
fn split_lines(input: &str) -> Vec<String> {
    // Normalize line endings: \r\n -> \r, \n -> \r
    let normalized = input.replace("\r\n", "\r").replace('\n', "\r");
    normalized
        .split('\r')
        .map(|s| s.to_string())
        .collect()
}

/// Split a message into segment strings by the segment separator (\r).
fn split_into_segments(input: &str, _seps: &Separators) -> Vec<String> {
    split_lines(input)
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .collect()
}

/// Parse a single segment string into a Segment.
fn parse_segment(
    text: &str,
    seps: &Arc<Separators>,
    plan: &ParsePlan,
    is_first: bool,
) -> Hl7Result<Segment> {
    let id = &text[..3.min(text.len())];
    let is_header = id == "MSH" || id == "BHS" || id == "FHS";

    if is_header && is_first {
        parse_header_segment(text, seps, plan)
    } else {
        parse_normal_segment(text, seps, plan)
    }
}

/// Parse a header segment (MSH, BHS, FHS) with special handling for the
/// field separator and encoding characters.
fn parse_header_segment(
    text: &str,
    seps: &Arc<Separators>,
    plan: &ParsePlan,
) -> Hl7Result<Segment> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() < 4 {
        return Err(Hl7Error::Parse("Header segment too short".to_string()));
    }

    let seg_name = &text[..3];
    let field_sep = chars[3];

    // Find encoding characters (between pos 4 and next field separator)
    let encoding_end = chars[4..]
        .iter()
        .position(|&c| c == field_sep)
        .map(|p| 4 + p)
        .unwrap_or(chars.len());

    let encoding_chars: String = chars[4..encoding_end].iter().collect();

    // Build children: [segment_name, encoding_chars, ...remaining fields]
    let mut children = Vec::new();
    children.push(Node::Leaf(seg_name.to_string()));
    children.push(Node::Leaf(encoding_chars));

    // Parse remaining fields after the encoding characters
    if encoding_end < chars.len() {
        let remaining: String = chars[(encoding_end + 1)..].iter().collect();
        if !remaining.is_empty() {
            let field_parts: Vec<&str> = remaining.split(field_sep).collect();
            for part in field_parts {
                let field_node = parse_field(part, seps, plan);
                children.push(field_node);
            }
        }
    }

    Ok(Segment::new(children, seps.clone()))
}

/// Parse a normal (non-header) segment.
fn parse_normal_segment(
    text: &str,
    seps: &Arc<Separators>,
    plan: &ParsePlan,
) -> Hl7Result<Segment> {
    let field_sep = seps.field;
    let parts: Vec<&str> = text.split(field_sep).collect();
    let mut children = Vec::new();

    for (i, part) in parts.iter().enumerate() {
        if i == 0 {
            // Segment name
            children.push(Node::Leaf(part.to_string()));
        } else {
            children.push(parse_field(part, seps, plan));
        }
    }

    Ok(Segment::new(children, seps.clone()))
}

/// Parse a single segment from a string (for BHS/BTS/FHS/FTS).
fn parse_single_segment(text: &str, seps: &Arc<Separators>) -> Hl7Result<Segment> {
    let plan = ParsePlan::new(seps.clone());
    let id = &text[..3.min(text.len())];
    let is_header = id == "MSH" || id == "BHS" || id == "FHS";
    if is_header {
        parse_header_segment(text, seps, &plan)
    } else {
        parse_normal_segment(text, seps, &plan)
    }
}

/// Parse a field string into a Node tree (field -> repetitions -> components -> subcomponents).
fn parse_field(text: &str, seps: &Arc<Separators>, _plan: &ParsePlan) -> Node {
    let rep_sep = seps.repetition;
    let comp_sep = seps.component;
    let sub_sep = seps.subcomponent;

    // Check if any sub-separators exist
    let has_rep = text.contains(rep_sep);
    let has_comp = text.contains(comp_sep);
    let has_sub = text.contains(sub_sep);

    if !has_rep && !has_comp && !has_sub {
        // Simple leaf value
        return Node::Leaf(text.to_string());
    }

    // Split by repetition separator
    let rep_parts: Vec<&str> = text.split(rep_sep).collect();

    if rep_parts.len() == 1 && !has_rep {
        // No repetitions — parse as single repetition
        let rep_node = parse_repetition(text, seps);
        return Node::Field(Field::new(vec![rep_node], seps.clone()));
    }

    let mut rep_children = Vec::new();
    for rep_part in &rep_parts {
        rep_children.push(parse_repetition(rep_part, seps));
    }

    Node::Field(Field::new(rep_children, seps.clone()))
}

/// Parse a repetition string into a Node (repetition -> components -> subcomponents).
fn parse_repetition(text: &str, seps: &Arc<Separators>) -> Node {
    let comp_sep = seps.component;
    let sub_sep = seps.subcomponent;

    let has_comp = text.contains(comp_sep);
    let has_sub = text.contains(sub_sep);

    if !has_comp && !has_sub {
        return Node::Leaf(text.to_string());
    }

    let comp_parts: Vec<&str> = text.split(comp_sep).collect();

    if comp_parts.len() == 1 && !has_comp {
        let comp_node = parse_component(text, seps);
        return Node::Repetition(Repetition::new(vec![comp_node], seps.clone()));
    }

    let mut comp_children = Vec::new();
    for comp_part in &comp_parts {
        comp_children.push(parse_component(comp_part, seps));
    }

    Node::Repetition(Repetition::new(comp_children, seps.clone()))
}

/// Parse a component string into a Node (component -> subcomponents).
fn parse_component(text: &str, seps: &Arc<Separators>) -> Node {
    let sub_sep = seps.subcomponent;

    if !text.contains(sub_sep) {
        return Node::Leaf(text.to_string());
    }

    let sub_parts: Vec<&str> = text.split(sub_sep).collect();
    let children: Vec<Node> = sub_parts
        .iter()
        .map(|s| Node::Leaf(s.to_string()))
        .collect();

    Node::Component(Component::new(children, seps.clone()))
}

/// Internal parse plan — tracks separator levels.
struct ParsePlan {
    _seps: Arc<Separators>,
}

impl ParsePlan {
    fn new(seps: Arc<Separators>) -> Self {
        ParsePlan { _seps: seps }
    }
}
