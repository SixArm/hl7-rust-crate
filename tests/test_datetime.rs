use hl7::parse_datetime;

#[test]
fn test_parse_datetime_full() {
    let dt = parse_datetime("20070101123401").unwrap().unwrap();
    assert_eq!(dt.format("%Y-%m-%d %H:%M:%S").to_string(), "2007-01-01 12:34:01");
}

#[test]
fn test_parse_datetime_year_only() {
    let dt = parse_datetime("2007").unwrap().unwrap();
    assert_eq!(dt.format("%Y-%m-%d").to_string(), "2007-01-01");
}

#[test]
fn test_parse_datetime_year_month() {
    let dt = parse_datetime("200703").unwrap().unwrap();
    assert_eq!(dt.format("%Y-%m").to_string(), "2007-03");
}

#[test]
fn test_parse_datetime_year_month_day() {
    let dt = parse_datetime("20070315").unwrap().unwrap();
    assert_eq!(dt.format("%Y-%m-%d").to_string(), "2007-03-15");
}

#[test]
fn test_parse_datetime_with_hours() {
    let dt = parse_datetime("2007031514").unwrap().unwrap();
    assert_eq!(dt.format("%Y-%m-%d %H").to_string(), "2007-03-15 14");
}

#[test]
fn test_parse_datetime_with_minutes() {
    let dt = parse_datetime("200703151430").unwrap().unwrap();
    assert_eq!(
        dt.format("%Y-%m-%d %H:%M").to_string(),
        "2007-03-15 14:30"
    );
}

#[test]
fn test_parse_datetime_with_seconds() {
    let dt = parse_datetime("20070315143025").unwrap().unwrap();
    assert_eq!(
        dt.format("%Y-%m-%d %H:%M:%S").to_string(),
        "2007-03-15 14:30:25"
    );
}

#[test]
fn test_parse_datetime_with_fractional_seconds() {
    let dt = parse_datetime("20070315143025.1234").unwrap().unwrap();
    assert_eq!(
        dt.format("%Y-%m-%d %H:%M:%S%.6f").to_string(),
        "2007-03-15 14:30:25.123400"
    );
}

#[test]
fn test_parse_datetime_with_positive_tz() {
    let dt = parse_datetime("20070315143025+0530").unwrap().unwrap();
    assert_eq!(
        dt.format("%Y-%m-%d %H:%M:%S %:z").to_string(),
        "2007-03-15 14:30:25 +05:30"
    );
}

#[test]
fn test_parse_datetime_with_negative_tz() {
    let dt = parse_datetime("20070315143025-0500").unwrap().unwrap();
    assert_eq!(
        dt.format("%Y-%m-%d %H:%M:%S %:z").to_string(),
        "2007-03-15 14:30:25 -05:00"
    );
}

#[test]
fn test_parse_datetime_empty() {
    let result = parse_datetime("").unwrap();
    assert!(result.is_none());
}

#[test]
fn test_parse_datetime_too_short() {
    assert!(parse_datetime("200").is_err());
}
