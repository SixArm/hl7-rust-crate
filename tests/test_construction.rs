mod samples;

use hl7::{parse, Node};

#[test]
fn test_assign_field() {
    let mut msg = parse(samples::SAMPLE_HL7).unwrap();
    msg.set("PID.5.1.1", "NEWNAME").unwrap();
    let val = msg.get("PID.5.1.1").unwrap();
    assert_eq!(val, "NEWNAME");
}

#[test]
fn test_assign_field_extends_segment() {
    let mut msg = parse("MSH|^~\\&|A|B|C|D|||||2.4\rPID|1\r").unwrap();
    msg.set("PID.3", "NEW_ID").unwrap();
    let val = msg.get("PID.3").unwrap();
    assert_eq!(val, "NEW_ID");
}

#[test]
fn test_create_ack() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let ack = msg
        .create_ack("AA", Some("TEST123"), None, None)
        .unwrap();

    // Check the ACK has MSH and MSA segments
    let msh = ack.segment("MSH").unwrap();
    assert_eq!(msh.id(), "MSH");

    let msa = ack.segment("MSA").unwrap();
    assert_eq!(msa.id(), "MSA");

    // Check ACK code
    let ack_code = ack.extract_field("MSA", 1, 1, 1, 1, 1).unwrap();
    assert_eq!(ack_code, "AA");

    // Check original message control ID is preserved
    let orig_id = ack.extract_field("MSA", 1, 2, 1, 1, 1).unwrap();
    assert_eq!(orig_id, "CNTRL-3456");

    // Check message type is ACK
    let msg_type = ack.extract_field("MSH", 1, 9, 1, 1, 1).unwrap();
    assert_eq!(msg_type, "ACK");

    // Check sending/receiving apps are swapped
    let recv_app = ack.extract_field("MSH", 1, 3, 1, 1, 1).unwrap();
    assert_eq!(recv_app, "GHH LAB"); // Was the sending app in original
}

#[test]
fn test_create_ack_with_custom_app() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let ack = msg
        .create_ack("AA", None, Some("MY_APP"), Some("MY_FAC"))
        .unwrap();

    let app = ack.extract_field("MSH", 1, 3, 1, 1, 1).unwrap();
    assert_eq!(app, "MY_APP");

    let fac = ack.extract_field("MSH", 1, 4, 1, 1, 1).unwrap();
    assert_eq!(fac, "MY_FAC");
}

#[test]
fn test_create_ack_nack() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let ack = msg.create_ack("AE", None, None, None).unwrap();

    let ack_code = ack.extract_field("MSA", 1, 1, 1, 1, 1).unwrap();
    assert_eq!(ack_code, "AE");
}

#[test]
fn test_message_clone() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let cloned = msg.clone();
    assert_eq!(msg.to_string(), cloned.to_string());
}

#[test]
fn test_segment_children_mut() {
    let mut msg = parse("MSH|^~\\&|A|B|C|D|||||2.4\rPID|1\r").unwrap();
    // Add a new segment
    let seps = msg.separators.clone();
    let new_seg = hl7::Segment::new(
        vec![
            Node::Leaf("ZZZ".to_string()),
            Node::Leaf("custom".to_string()),
        ],
        seps,
    );
    msg.children.push(Node::Segment(new_seg));
    assert!(msg.segment("ZZZ").is_ok());
}
