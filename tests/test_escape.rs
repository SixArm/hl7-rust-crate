use hl7::{escape, unescape, Separators};

#[test]
fn test_escape_field_separator() {
    let seps = Separators::default();
    let result = escape(&seps, "value|with|pipes");
    assert_eq!(result, "value\\F\\with\\F\\pipes");
}

#[test]
fn test_escape_component_separator() {
    let seps = Separators::default();
    let result = escape(&seps, "a^b");
    assert_eq!(result, "a\\S\\b");
}

#[test]
fn test_escape_repetition_separator() {
    let seps = Separators::default();
    let result = escape(&seps, "a~b");
    assert_eq!(result, "a\\R\\b");
}

#[test]
fn test_escape_subcomponent_separator() {
    let seps = Separators::default();
    let result = escape(&seps, "a&b");
    assert_eq!(result, "a\\T\\b");
}

#[test]
fn test_escape_escape_character() {
    let seps = Separators::default();
    let result = escape(&seps, "a\\b");
    assert_eq!(result, "a\\E\\b");
}

#[test]
fn test_escape_carriage_return() {
    let seps = Separators::default();
    let result = escape(&seps, "line1\rline2");
    assert_eq!(result, "line1\\.br\\line2");
}

#[test]
fn test_escape_empty() {
    let seps = Separators::default();
    assert_eq!(escape(&seps, ""), "");
}

#[test]
fn test_escape_no_special_chars() {
    let seps = Separators::default();
    assert_eq!(escape(&seps, "hello world"), "hello world");
}

#[test]
fn test_unescape_field_separator() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, "a\\F\\b"), "a|b");
}

#[test]
fn test_unescape_component_separator() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, "a\\S\\b"), "a^b");
}

#[test]
fn test_unescape_repetition_separator() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, "a\\R\\b"), "a~b");
}

#[test]
fn test_unescape_subcomponent_separator() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, "a\\T\\b"), "a&b");
}

#[test]
fn test_unescape_escape_character() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, "a\\E\\b"), "a\\b");
}

#[test]
fn test_unescape_line_break() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, "line1\\.br\\line2"), "line1\rline2");
}

#[test]
fn test_unescape_hex() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, "\\X41\\"), "A");
}

#[test]
fn test_unescape_hex_multi_byte() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, "\\X4142\\"), "AB");
}

#[test]
fn test_unescape_highlight() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, "\\H\\bold\\N\\"), "_bold_");
}

#[test]
fn test_unescape_empty() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, ""), "");
}

#[test]
fn test_unescape_no_escapes() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, "hello"), "hello");
}

#[test]
fn test_roundtrip_escape_unescape() {
    let seps = Separators::default();
    let original = "test|value^with~special&chars\\and\rmore";
    let escaped = escape(&seps, original);
    let unescaped = unescape(&seps, &escaped);
    assert_eq!(unescaped, original);
}

#[test]
fn test_unescape_space() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, "a\\.sk\\b"), "a b");
}

#[test]
fn test_unescape_indent() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, "\\.in\\text"), "    text");
}

#[test]
fn test_unescape_repeated_sp() {
    let seps = Separators::default();
    assert_eq!(unescape(&seps, "\\.sp3\\"), "\r\r\r");
}
