mod samples;

use hl7::{parse, parse_batch, parse_file, parse_hl7, Hl7Content};

#[test]
fn test_parse_simple_message() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let segments = msg.segments_all();
    assert_eq!(segments.len(), 5); // MSH, PID, OBR, OBX, OBX
    assert_eq!(segments[0].id(), "MSH");
    assert_eq!(segments[1].id(), "PID");
    assert_eq!(segments[2].id(), "OBR");
    assert_eq!(segments[3].id(), "OBX");
    assert_eq!(segments[4].id(), "OBX");
}

#[test]
fn test_parse_extracts_field_separator() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    assert_eq!(msg.separators.field, '|');
}

#[test]
fn test_parse_extracts_encoding_chars() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    assert_eq!(msg.separators.component, '^');
    assert_eq!(msg.separators.repetition, '~');
    assert_eq!(msg.separators.escape, '\\');
    assert_eq!(msg.separators.subcomponent, '&');
}

#[test]
fn test_parse_msh_field_1() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    // MSH.1 is the field separator
    let val = msg.extract_field("MSH", 1, 1, 1, 1, 1).unwrap();
    assert_eq!(val, "|");
}

#[test]
fn test_parse_msh_field_2() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    // MSH.2 is the encoding characters
    let val = msg.extract_field("MSH", 1, 2, 1, 1, 1).unwrap();
    assert_eq!(val, "^~\\&");
}

#[test]
fn test_parse_msh_field_3() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let val = msg.extract_field("MSH", 1, 3, 1, 1, 1).unwrap();
    assert_eq!(val, "GHH LAB");
}

#[test]
fn test_parse_msh_field_9() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let val = msg.extract_field("MSH", 1, 9, 1, 1, 1).unwrap();
    assert_eq!(val, "ORU");
}

#[test]
fn test_parse_msh_field_9_component_2() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let val = msg.extract_field("MSH", 1, 9, 1, 2, 1).unwrap();
    assert_eq!(val, "R01");
}

#[test]
fn test_parse_pid_field() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let val = msg.extract_field("PID", 1, 3, 1, 1, 1).unwrap();
    assert_eq!(val, "555-44-4444");
}

#[test]
fn test_parse_obx_segment() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let segs = msg.segments("OBX").unwrap();
    assert_eq!(segs.len(), 2);
}

#[test]
fn test_parse_rep_sample() {
    let msg = parse(samples::REP_SAMPLE_HL7).unwrap();
    let segments = msg.segments_all();
    assert_eq!(segments.len(), 2); // MSH, PID
}

#[test]
fn test_round_trip_simple() {
    let msg = parse(samples::SAMPLE_HL7).unwrap();
    let output = msg.to_string();
    assert_eq!(output, samples::SAMPLE_HL7);
}

#[test]
fn test_round_trip_rep_sample() {
    let msg = parse(samples::REP_SAMPLE_HL7).unwrap();
    let output = msg.to_string();
    assert_eq!(output, samples::REP_SAMPLE_HL7);
}

#[test]
fn test_round_trip_complex_msh() {
    let msg = parse(samples::SAMPLE_MSH).unwrap();
    let output = msg.to_string();
    assert_eq!(output, samples::SAMPLE_MSH);
}

#[test]
fn test_parse_batch() {
    let batch = parse_batch(samples::SAMPLE_BATCH).unwrap();
    assert_eq!(batch.children.len(), 1); // 1 message
    assert!(batch.header.is_some());
    assert!(batch.trailer.is_some());
}

#[test]
fn test_parse_batch_two_messages() {
    let batch = parse_batch(samples::SAMPLE_BATCH1).unwrap();
    assert_eq!(batch.children.len(), 2); // 2 messages
}

#[test]
fn test_parse_batch_no_header() {
    let batch = parse_batch(samples::SAMPLE_BATCH2).unwrap();
    assert_eq!(batch.children.len(), 2);
    assert!(batch.header.is_none());
    assert!(batch.trailer.is_none());
}

#[test]
fn test_parse_file() {
    let file = parse_file(samples::SAMPLE_FILE).unwrap();
    assert!(file.header.is_some());
    assert!(file.trailer.is_some());
    assert_eq!(file.children.len(), 1); // 1 batch
}

#[test]
fn test_parse_hl7_auto_detect_message() {
    let result = parse_hl7(samples::SAMPLE_HL7).unwrap();
    assert!(matches!(result, Hl7Content::Message(_)));
}

#[test]
fn test_parse_hl7_auto_detect_batch() {
    let result = parse_hl7(samples::SAMPLE_BATCH).unwrap();
    assert!(matches!(result, Hl7Content::Batch(_)));
}

#[test]
fn test_parse_hl7_auto_detect_file() {
    let result = parse_hl7(samples::SAMPLE_FILE).unwrap();
    assert!(matches!(result, Hl7Content::File(_)));
}

#[test]
fn test_parse_empty_fails() {
    assert!(parse("").is_err());
}

#[test]
fn test_parse_invalid_fails() {
    assert!(parse("NOT HL7").is_err());
}
