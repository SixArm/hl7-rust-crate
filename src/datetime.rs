//! HL7 DTM (datetime) string parsing with variable precision and timezone support.

use crate::error::{Hl7Error, Hl7Result};
use chrono::{FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};

/// Parse an HL7 DTM (datetime) string.
///
/// Format: `YYYY[MM[DD[HH[MM[SS[.S[S[S[S]]]]]]]]][+/-HHMM]`
///
/// Returns None if the input is empty.
/// Returns an error if the format is invalid.
pub fn parse_datetime(value: &str) -> Hl7Result<Option<chrono::DateTime<FixedOffset>>> {
    if value.is_empty() {
        return Ok(None);
    }

    // Split off timezone offset if present
    let (dt_str, tz_offset) = parse_tz_offset(value)?;

    if dt_str.len() < 4 {
        return Err(Hl7Error::InvalidDatetime(format!(
            "Year requires at least 4 digits, got: {}",
            dt_str
        )));
    }

    // Parse the datetime digits
    let (date_part, time_part) = if dt_str.contains('.') {
        let dot_pos = dt_str.find('.').unwrap();
        (&dt_str[..dot_pos], Some(&dt_str[dot_pos..]))
    } else {
        (dt_str.as_str(), None)
    };

    let year: i32 = date_part[..4]
        .parse()
        .map_err(|_| Hl7Error::InvalidDatetime(format!("Invalid year: {}", &date_part[..4])))?;

    let month: u32 = if date_part.len() >= 6 {
        date_part[4..6].parse().map_err(|_| {
            Hl7Error::InvalidDatetime(format!("Invalid month: {}", &date_part[4..6]))
        })?
    } else {
        1
    };

    let day: u32 = if date_part.len() >= 8 {
        date_part[6..8].parse().map_err(|_| {
            Hl7Error::InvalidDatetime(format!("Invalid day: {}", &date_part[6..8]))
        })?
    } else {
        1
    };

    let hour: u32 = if date_part.len() >= 10 {
        date_part[8..10].parse().map_err(|_| {
            Hl7Error::InvalidDatetime(format!("Invalid hour: {}", &date_part[8..10]))
        })?
    } else {
        0
    };

    let minute: u32 = if date_part.len() >= 12 {
        date_part[10..12].parse().map_err(|_| {
            Hl7Error::InvalidDatetime(format!("Invalid minute: {}", &date_part[10..12]))
        })?
    } else {
        0
    };

    let (second, microsecond) = if date_part.len() >= 14 {
        let sec_str = &date_part[12..14];
        let sec: u32 = sec_str
            .parse()
            .map_err(|_| Hl7Error::InvalidDatetime(format!("Invalid second: {}", sec_str)))?;

        let micro = if let Some(frac) = time_part {
            // frac starts with '.', e.g., ".1234"
            let frac_digits = &frac[1..];
            // Pad to 6 digits for microseconds
            let padded = format!("{:0<6}", frac_digits);
            padded[..6].parse::<u32>().unwrap_or(0)
        } else {
            0
        };

        (sec, micro)
    } else {
        (0, 0)
    };

    let date = NaiveDate::from_ymd_opt(year, month, day).ok_or_else(|| {
        Hl7Error::InvalidDatetime(format!("Invalid date: {}-{}-{}", year, month, day))
    })?;

    let time = NaiveTime::from_hms_micro_opt(hour, minute, second, microsecond).ok_or_else(
        || {
            Hl7Error::InvalidDatetime(format!(
                "Invalid time: {}:{}:{}.{}",
                hour, minute, second, microsecond
            ))
        },
    )?;

    let naive = NaiveDateTime::new(date, time);

    let offset = FixedOffset::east_opt(tz_offset * 60).ok_or_else(|| {
        Hl7Error::InvalidDatetime(format!("Invalid timezone offset: {} minutes", tz_offset))
    })?;

    let dt = offset
        .from_local_datetime(&naive)
        .single()
        .ok_or_else(|| {
            Hl7Error::InvalidDatetime(format!("Ambiguous datetime: {}", value))
        })?;

    Ok(Some(dt))
}

/// Parse timezone offset from the end of a datetime string.
/// Returns (datetime_digits, offset_in_minutes).
fn parse_tz_offset(value: &str) -> Hl7Result<(String, i32)> {
    // Look for +/- followed by 4 digits at the end
    let bytes = value.as_bytes();
    let len = bytes.len();

    if len >= 5 {
        let sign_pos = len - 5;
        let sign = bytes[sign_pos];
        if (sign == b'+' || sign == b'-') && bytes[sign_pos + 1..].iter().all(|b| b.is_ascii_digit())
        {
            let hours: i32 = value[sign_pos + 1..sign_pos + 3]
                .parse()
                .map_err(|_| Hl7Error::InvalidDatetime("Invalid TZ hours".to_string()))?;
            let minutes: i32 = value[sign_pos + 3..sign_pos + 5]
                .parse()
                .map_err(|_| Hl7Error::InvalidDatetime("Invalid TZ minutes".to_string()))?;
            let total_minutes = hours * 60 + minutes;
            let offset = if sign == b'-' {
                -total_minutes
            } else {
                total_minutes
            };
            return Ok((value[..sign_pos].to_string(), offset));
        }
    }

    Ok((value.to_string(), 0))
}
