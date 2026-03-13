use crate::accessor::Accessor;
use crate::containers::{Container, Node, Segment};
use crate::error::{Hl7Error, Hl7Result};
use crate::separators::Separators;
use crate::util::generate_message_control_id;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// An HL7 message, containing segments separated by '\r'.
///
/// Provides high-level field access via accessor strings (e.g., "PID.3.1")
/// and ACK generation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub children: Vec<Node>,
    #[serde(skip)]
    pub separators: Arc<Separators>,
}

impl Message {
    pub fn new(children: Vec<Node>, separators: Arc<Separators>) -> Self {
        Message {
            children,
            separators,
        }
    }

    /// Get all segments from this message as Segment references.
    pub fn segments_all(&self) -> Vec<&Segment> {
        self.children
            .iter()
            .filter_map(|n| match n {
                Node::Segment(s) => Some(s),
                _ => None,
            })
            .collect()
    }

    /// Get all segments matching a given segment ID.
    pub fn segments(&self, segment_id: &str) -> Hl7Result<Vec<&Segment>> {
        let result: Vec<&Segment> = self
            .segments_all()
            .into_iter()
            .filter(|s| s.id() == segment_id)
            .collect();
        if result.is_empty() {
            Err(Hl7Error::SegmentNotFound(segment_id.to_string()))
        } else {
            Ok(result)
        }
    }

    /// Get the first segment matching a given segment ID.
    pub fn segment(&self, segment_id: &str) -> Hl7Result<&Segment> {
        self.segments(segment_id).map(|v| v[0])
    }

    /// Extract a field value using an Accessor.
    pub fn extract_field_by_accessor(&self, accessor: &Accessor) -> Hl7Result<String> {
        self.extract_field(
            &accessor.segment,
            accessor.segment_num,
            accessor.field_num.unwrap_or(1),
            accessor.repeat_num.unwrap_or(1),
            accessor.component_num.unwrap_or(1),
            accessor.subcomponent_num.unwrap_or(1),
        )
    }

    /// Extract a field value by segment ID and field coordinates.
    pub fn extract_field(
        &self,
        segment_id: &str,
        segment_num: usize,
        field_num: usize,
        repeat_num: usize,
        component_num: usize,
        subcomponent_num: usize,
    ) -> Hl7Result<String> {
        let segs = self.segments(segment_id)?;
        if segment_num == 0 || segment_num > segs.len() {
            return Err(Hl7Error::IndexOutOfBounds(format!(
                "Segment {} occurrence {} not found (have {})",
                segment_id,
                segment_num,
                segs.len()
            )));
        }
        segs[segment_num - 1].extract_field(field_num, repeat_num, component_num, subcomponent_num)
    }

    /// Assign a value using an Accessor.
    pub fn assign_field_by_accessor(&mut self, accessor: &Accessor, value: &str) -> Hl7Result<()> {
        self.assign_field(
            value,
            &accessor.segment,
            accessor.segment_num,
            accessor.field_num,
            accessor.repeat_num,
            accessor.component_num,
            accessor.subcomponent_num,
        )
    }

    /// Assign a value to a specific location in the message.
    #[allow(clippy::too_many_arguments)]
    pub fn assign_field(
        &mut self,
        value: &str,
        segment_id: &str,
        segment_num: usize,
        field_num: Option<usize>,
        repeat_num: Option<usize>,
        component_num: Option<usize>,
        subcomponent_num: Option<usize>,
    ) -> Hl7Result<()> {
        let mut count = 0usize;
        for node in self.children.iter_mut() {
            if let Node::Segment(seg) = node {
                if seg.id() == segment_id {
                    count += 1;
                    if count == segment_num {
                        return seg.assign_field(
                            value,
                            field_num.unwrap_or(1),
                            repeat_num,
                            component_num,
                            subcomponent_num,
                        );
                    }
                }
            }
        }
        Err(Hl7Error::SegmentNotFound(format!(
            "{} occurrence {}",
            segment_id, segment_num
        )))
    }

    /// Get a field value using an accessor string like "PID.3.1".
    pub fn get(&self, key: &str) -> Hl7Result<String> {
        let accessor = Accessor::parse_key(key)?;
        self.extract_field_by_accessor(&accessor)
    }

    /// Set a field value using an accessor string like "PID.3.1".
    pub fn set(&mut self, key: &str, value: &str) -> Hl7Result<()> {
        let accessor = Accessor::parse_key(key)?;
        self.assign_field_by_accessor(&accessor, value)
    }

    /// Create an ACK (acknowledgment) message for this message.
    ///
    /// Builds an ACK per HL7 spec 2.9.2:
    /// - Swaps sending/receiving application and facility
    /// - Sets message type to ACK with original trigger event
    /// - Copies processing ID and version
    /// - Builds MSA segment with ack_code and original message control ID
    pub fn create_ack(
        &self,
        ack_code: &str,
        message_id: Option<&str>,
        application: Option<&str>,
        facility: Option<&str>,
    ) -> Hl7Result<Message> {
        let seps = &self.separators;

        // Extract fields from the original MSH
        let recv_app = self.extract_field("MSH", 1, 3, 1, 1, 1).unwrap_or_default();
        let recv_fac = self.extract_field("MSH", 1, 4, 1, 1, 1).unwrap_or_default();
        let send_app = self.extract_field("MSH", 1, 5, 1, 1, 1).unwrap_or_default();
        let send_fac = self.extract_field("MSH", 1, 6, 1, 1, 1).unwrap_or_default();
        let msg_type = self.extract_field("MSH", 1, 9, 1, 1, 1).unwrap_or_default();
        let trigger_event = self.extract_field("MSH", 1, 9, 1, 2, 1).unwrap_or_default();
        let original_msg_id = self.extract_field("MSH", 1, 10, 1, 1, 1).unwrap_or_default();
        let processing_id = self.extract_field("MSH", 1, 11, 1, 1, 1).unwrap_or_default();
        let version = self.extract_field("MSH", 1, 12, 1, 1, 1).unwrap_or_default();

        let new_msg_id = message_id
            .map(|s| s.to_string())
            .unwrap_or_else(generate_message_control_id);

        let ack_app = application.unwrap_or(&recv_app);
        let ack_fac = facility.unwrap_or(&recv_fac);

        // Build the message type field
        let msg_type_str = if msg_type == "ACK" {
            "ACK".to_string()
        } else if !trigger_event.is_empty() {
            format!("ACK{}{}", seps.component, trigger_event)
        } else {
            "ACK".to_string()
        };

        // Build MSH segment string
        // MSH fields: 1=|, 2=enc, 3=send_app, 4=send_fac, 5=recv_app, 6=recv_fac,
        //             7=datetime, 8=security, 9=msg_type, 10=msg_id, 11=proc_id, 12=ver
        let msh_str = format!(
            "MSH{fs}{enc}{fs}{app}{fs}{fac}{fs}{send_app}{fs}{send_fac}{fs}{fs}{fs}{msg_type}{fs}{msg_id}{fs}{proc_id}{fs}{ver}",
            fs = seps.field,
            enc = seps.encoding_chars(),
            app = ack_app,
            fac = ack_fac,
            send_app = send_app,
            send_fac = send_fac,
            msg_type = msg_type_str,
            msg_id = new_msg_id,
            proc_id = processing_id,
            ver = version,
        );

        // Build MSA segment string
        let msa_str = format!(
            "MSA{fs}{code}{fs}{orig_id}",
            fs = seps.field,
            code = ack_code,
            orig_id = original_msg_id,
        );

        let ack_str = format!("{}\r{}\r", msh_str, msa_str);
        crate::parser::parse(&ack_str)
    }
}

impl Container for Message {
    fn children(&self) -> &[Node] {
        &self.children
    }

    fn children_mut(&mut self) -> &mut Vec<Node> {
        &mut self.children
    }

    fn separators(&self) -> &Arc<Separators> {
        &self.separators
    }

    fn separator_char(&self) -> char {
        self.separators.segment
    }
}

impl std::fmt::Display for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sep = self.separators.segment.to_string();
        let parts: Vec<String> = self.children.iter().map(|n| n.to_string()).collect();
        // HL7 spec Section 2.6: message ends with segment separator
        write!(f, "{}{}", parts.join(&sep), sep)
    }
}
