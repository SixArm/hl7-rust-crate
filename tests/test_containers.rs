mod samples;

use hl7::{parse, Container, Node};
use std::sync::Arc;

#[test]
fn test_segment_id() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let segs = msg.segments_all();
    assert_eq!(segs[0].id(), "MSH");
    assert_eq!(segs[1].id(), "PID");
    assert_eq!(segs[2].id(), "OBR");
}

#[test]
fn test_segment_is_header() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let segs = msg.segments_all();
    assert!(segs[0].is_header()); // MSH
    assert!(!segs[1].is_header()); // PID
}

#[test]
fn test_message_segment_lookup() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let msh = msg.segment("MSH").unwrap();
    assert_eq!(msh.id(), "MSH");
}

#[test]
fn test_message_segments_lookup() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let obx = msg.segments("OBX").unwrap();
    assert_eq!(obx.len(), 2);
}

#[test]
fn test_message_segment_not_found() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    assert!(msg.segment("ZZZ").is_err());
}

#[test]
fn test_message_display() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let output = msg.to_string();
    assert!(output.starts_with("MSH|"));
    assert!(output.ends_with('\r'));
}

#[test]
fn test_component_display() {
    let seps = Arc::new(hl7::Separators::default());
    let comp = hl7::Component::new(
        vec![
            Node::Leaf("a".to_string()),
            Node::Leaf("b".to_string()),
        ],
        seps,
    );
    assert_eq!(comp.to_string(), "a&b");
}

#[test]
fn test_repetition_display() {
    let seps = Arc::new(hl7::Separators::default());
    let rep = hl7::Repetition::new(
        vec![
            Node::Leaf("x".to_string()),
            Node::Leaf("y".to_string()),
        ],
        seps,
    );
    assert_eq!(rep.to_string(), "x^y");
}

#[test]
fn test_field_display() {
    let seps = Arc::new(hl7::Separators::default());
    let field = hl7::Field::new(
        vec![
            Node::Leaf("r1".to_string()),
            Node::Leaf("r2".to_string()),
        ],
        seps,
    );
    assert_eq!(field.to_string(), "r1~r2");
}

#[test]
fn test_segment_display_normal() {
    let seps = Arc::new(hl7::Separators::default());
    let seg = hl7::Segment::new(
        vec![
            Node::Leaf("PID".to_string()),
            Node::Leaf("1".to_string()),
            Node::Leaf("John".to_string()),
        ],
        seps,
    );
    assert_eq!(seg.to_string(), "PID|1|John");
}

#[test]
fn test_container_trait_children() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    assert_eq!(msg.children().len(), 5);
}

#[test]
fn test_extract_field_rep_sample_components() {
    let msg = parse(samples::REP_SAMPLE_HL7).unwrap();
    // PID.2.1.1 = Component1
    let val = msg.extract_field("PID", 1, 2, 1, 1, 1).unwrap();
    assert_eq!(val, "Component1");
    // PID.2.1.2 = Component2
    let val = msg.extract_field("PID", 1, 2, 1, 2, 1).unwrap();
    assert_eq!(val, "Component2");
}

#[test]
fn test_extract_field_rep_sample_subcomponents() {
    let msg = parse(samples::REP_SAMPLE_HL7).unwrap();
    // PID.3.1.2.1 = Sub-Component1
    let val = msg.extract_field("PID", 1, 3, 1, 2, 1).unwrap();
    assert_eq!(val, "Sub-Component1");
    // PID.3.1.2.2 = Sub-Component2
    let val = msg.extract_field("PID", 1, 3, 1, 2, 2).unwrap();
    assert_eq!(val, "Sub-Component2");
}

#[test]
fn test_extract_field_rep_sample_repetitions() {
    let msg = parse(samples::REP_SAMPLE_HL7).unwrap();
    // PID.4.1 = Repeat1
    let val = msg.extract_field("PID", 1, 4, 1, 1, 1).unwrap();
    assert_eq!(val, "Repeat1");
    // PID.4.2 = Repeat2
    let val = msg.extract_field("PID", 1, 4, 2, 1, 1).unwrap();
    assert_eq!(val, "Repeat2");
}

#[test]
fn test_extract_nonexistent_field_returns_empty() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let val = msg.extract_field("MSH", 1, 99, 1, 1, 1).unwrap();
    assert_eq!(val, "");
}
