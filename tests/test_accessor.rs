use hl7::Accessor;

#[test]
fn test_parse_key_simple() {
    let acc = Accessor::parse_key("PID.3").unwrap();
    assert_eq!(acc.segment, "PID");
    assert_eq!(acc.segment_num, 1);
    assert_eq!(acc.field_num, Some(3));
    assert_eq!(acc.repeat_num, None);
    assert_eq!(acc.component_num, None);
    assert_eq!(acc.subcomponent_num, None);
}

#[test]
fn test_parse_key_with_all_parts() {
    let acc = Accessor::parse_key("PID.3.1.2.1").unwrap();
    assert_eq!(acc.segment, "PID");
    assert_eq!(acc.segment_num, 1);
    assert_eq!(acc.field_num, Some(3));
    assert_eq!(acc.repeat_num, Some(1));
    assert_eq!(acc.component_num, Some(2));
    assert_eq!(acc.subcomponent_num, Some(1));
}

#[test]
fn test_parse_key_with_segment_num() {
    let acc = Accessor::parse_key("OBX2.5").unwrap();
    assert_eq!(acc.segment, "OBX");
    assert_eq!(acc.segment_num, 2);
    assert_eq!(acc.field_num, Some(5));
}

#[test]
fn test_parse_key_with_prefixes() {
    let acc = Accessor::parse_key("PID.F3.R1.C2.S2").unwrap();
    assert_eq!(acc.segment, "PID");
    assert_eq!(acc.field_num, Some(3));
    assert_eq!(acc.repeat_num, Some(1));
    assert_eq!(acc.component_num, Some(2));
    assert_eq!(acc.subcomponent_num, Some(2));
}

#[test]
fn test_parse_key_lowercase_prefixes() {
    let acc = Accessor::parse_key("PID.f3.r1.c2.s2").unwrap();
    assert_eq!(acc.field_num, Some(3));
    assert_eq!(acc.repeat_num, Some(1));
    assert_eq!(acc.component_num, Some(2));
    assert_eq!(acc.subcomponent_num, Some(2));
}

#[test]
fn test_key_roundtrip() {
    let acc = Accessor::new("PID", 1, Some(3), Some(1), Some(2), None);
    let key = acc.key();
    assert_eq!(key, "PID.3.1.2");

    let parsed = Accessor::parse_key(&key).unwrap();
    assert_eq!(parsed.segment, acc.segment);
    assert_eq!(parsed.field_num, acc.field_num);
    assert_eq!(parsed.repeat_num, acc.repeat_num);
    assert_eq!(parsed.component_num, acc.component_num);
}

#[test]
fn test_key_with_segment_num() {
    let acc = Accessor::new("OBX", 2, Some(5), None, None, None);
    assert_eq!(acc.key(), "OBX2.5");
}

#[test]
fn test_key_segment_num_1_omitted() {
    let acc = Accessor::new("PID", 1, Some(3), None, None, None);
    assert_eq!(acc.key(), "PID.3");
}

#[test]
fn test_display() {
    let acc = Accessor::new("MSH", 1, Some(9), Some(1), Some(2), None);
    assert_eq!(format!("{}", acc), "MSH.9.1.2");
}

#[test]
fn test_parse_key_segment_only() {
    let acc = Accessor::parse_key("MSH").unwrap();
    assert_eq!(acc.segment, "MSH");
    assert_eq!(acc.segment_num, 1);
    assert_eq!(acc.field_num, None);
}

#[test]
fn test_parse_key_too_short_fails() {
    assert!(Accessor::parse_key("MS").is_err());
}

#[test]
fn test_parse_key_empty_fails() {
    assert!(Accessor::parse_key("").is_err());
}

#[test]
fn test_accessor_with_message() {
    let msg = hl7::parse(
        "MSH|^~\\&|GHH LAB|ELAB-3|GHH OE|BLDG4|200202150930||ORU^R01|CNTRL-3456|P|2.4\r\
         PID|||555-44-4444\r",
    )
    .unwrap();

    let val = msg.get("MSH.9.1.1").unwrap();
    assert_eq!(val, "ORU");

    let val = msg.get("MSH.9.1.2").unwrap();
    assert_eq!(val, "R01");
}
