mod samples;

use hl7::{ishl7, isbatch, isfile, split_file, generate_message_control_id};

#[test]
fn test_ishl7_true() {
    assert!(ishl7(samples::SAMPLE_HL7));
}

#[test]
fn test_ishl7_false_for_batch() {
    assert!(!ishl7(samples::SAMPLE_BATCH));
}

#[test]
fn test_ishl7_false_for_file() {
    assert!(!ishl7(samples::SAMPLE_FILE));
}

#[test]
fn test_ishl7_false_for_empty() {
    assert!(!ishl7(""));
}

#[test]
fn test_ishl7_false_for_short() {
    assert!(!ishl7("MSH"));
}

#[test]
fn test_ishl7_false_for_non_hl7() {
    assert!(!ishl7("NOT HL7 DATA"));
}

#[test]
fn test_isbatch_bhs() {
    assert!(isbatch(samples::SAMPLE_BATCH));
}

#[test]
fn test_isbatch_multiple_msh() {
    assert!(isbatch(samples::SAMPLE_BATCH2));
}

#[test]
fn test_isbatch_false_for_single() {
    assert!(!isbatch(samples::SAMPLE_HL7));
}

#[test]
fn test_isbatch_false_for_file() {
    assert!(!isbatch(samples::SAMPLE_FILE));
}

#[test]
fn test_isfile_fhs() {
    assert!(isfile(samples::SAMPLE_FILE));
}

#[test]
fn test_isfile_batch_is_file() {
    // A batch is also a valid file per the Python implementation
    assert!(isfile(samples::SAMPLE_BATCH));
}

#[test]
fn test_isfile_false_for_single() {
    assert!(!isfile(samples::SAMPLE_HL7));
}

#[test]
fn test_split_file() {
    let messages = split_file(samples::SAMPLE_FILE);
    assert_eq!(messages.len(), 1);
    assert!(messages[0].starts_with("MSH"));
}

#[test]
fn test_split_file_batch2() {
    let messages = split_file(samples::SAMPLE_BATCH2);
    assert_eq!(messages.len(), 2);
    assert!(messages[0].starts_with("MSH"));
    assert!(messages[1].starts_with("MSH"));
}

#[test]
fn test_generate_message_control_id() {
    let id = generate_message_control_id();
    assert_eq!(id.len(), 20);
    // Should only contain alphanumeric characters and digits
    assert!(id.chars().all(|c| c.is_alphanumeric()));
}

#[test]
fn test_generate_message_control_id_unique() {
    let id1 = generate_message_control_id();
    let id2 = generate_message_control_id();
    // While not guaranteed, they should almost certainly be different
    assert_ne!(id1, id2);
}
