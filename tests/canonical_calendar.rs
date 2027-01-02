//! The canonical forms of the calendar types, as appendix E.3.6 of XSD 1.1 has them.
use std::borrow::Cow;
use xsd_datatypes::XsdCalendarDatatype as Calendar;

fn canonical(datatype: Calendar, text: &str) -> String {
    let value = datatype.parse_lexical(text).unwrap();
    let mut written = String::new();
    value.write_canonical(&mut written).unwrap();
    let form = value.canonical_lexical();
    assert_eq!(written, form, "{datatype:?} {text:?}");
    // The text is borrowed exactly if it is the form already.
    assert_eq!(
        matches!(form, Cow::Borrowed(_)),
        written == text,
        "{text:?}"
    );
    assert_eq!(value.lexical(), text);
    // The form is a text of the datatype with the same value, and is its own form.
    let again = datatype.parse_lexical(&written).unwrap();
    assert_eq!(again, value, "{datatype:?} {text:?} gave {written:?}");
    assert!(matches!(again.canonical_lexical(), Cow::Borrowed(same) if same == written));
    written
}

#[test]
fn every_rule_of_date_time() {
    for (text, expected) in [
        ("2026-12-22T10:20:30", "2026-12-22T10:20:30"),
        ("2026-12-22T10:20:30Z", "2026-12-22T10:20:30Z"),
        ("2026-12-22T10:20:30+00:00", "2026-12-22T10:20:30Z"),
        ("2026-12-22T10:20:30-00:00", "2026-12-22T10:20:30Z"),
        // The offset stays: nothing is moved to UTC.
        ("2026-12-22T11:20:30+01:00", "2026-12-22T11:20:30+01:00"),
        ("2026-12-22T00:20:30+14:00", "2026-12-22T00:20:30+14:00"),
        ("2026-12-22T23:20:30-14:00", "2026-12-22T23:20:30-14:00"),
        ("2026-12-22T10:20:30-00:01", "2026-12-22T10:20:30-00:01"),
        ("2026-12-22T10:20:30+05:30", "2026-12-22T10:20:30+05:30"),
        ("2026-12-22T10:20:30.1230", "2026-12-22T10:20:30.123"),
        ("2026-12-22T10:20:30.000Z", "2026-12-22T10:20:30Z"),
        ("2026-12-22T10:20:30.0", "2026-12-22T10:20:30"),
        ("2026-12-22T10:20:00.050", "2026-12-22T10:20:00.05"),
        (
            "2026-12-22T10:20:30.1234567890123456789012Z",
            "2026-12-22T10:20:30.1234567890123456789012Z",
        ),
        ("2026-12-22T00:00:00", "2026-12-22T00:00:00"),
        // The end of a day is the start of the next one.
        ("2026-12-22T24:00:00", "2026-12-23T00:00:00"),
        ("2026-12-31T24:00:00", "2027-01-01T00:00:00"),
        ("2026-04-30T24:00:00.000", "2026-05-01T00:00:00"),
        ("2024-02-28T24:00:00.00-14:00", "2024-02-29T00:00:00-14:00"),
        ("2024-02-29T24:00:00+14:00", "2024-03-01T00:00:00+14:00"),
        ("2026-02-28T24:00:00", "2026-03-01T00:00:00"),
        ("1900-02-28T24:00:00", "1900-03-01T00:00:00"),
        ("2000-02-28T24:00:00", "2000-02-29T00:00:00"),
        ("-0001-12-31T24:00:00", "0000-01-01T00:00:00"),
        ("0000-12-31T24:00:00Z", "0001-01-01T00:00:00Z"),
        ("-0002-12-31T24:00:00", "-0001-01-01T00:00:00"),
        ("9999-12-31T24:00:00", "10000-01-01T00:00:00"),
        ("-10000-12-31T24:00:00", "-9999-01-01T00:00:00"),
        ("-0001-02-28T24:00:00", "-0001-03-01T00:00:00"),
        ("-0004-02-28T24:00:00", "-0004-02-29T00:00:00"),
        ("0000-02-28T24:00:00", "0000-02-29T00:00:00"),
        (
            "99999999999999999999-12-31T24:00:00Z",
            "100000000000000000000-01-01T00:00:00Z",
        ),
        // The year.
        ("0001-01-01T00:00:00", "0001-01-01T00:00:00"),
        ("0000-12-31T23:59:59.5", "0000-12-31T23:59:59.5"),
        ("-0000-02-29T00:00:00", "0000-02-29T00:00:00"),
        ("-0004-02-29T00:00:00", "-0004-02-29T00:00:00"),
        ("10000-02-29T00:00:00", "10000-02-29T00:00:00"),
        ("-12345-01-01T00:00:00Z", "-12345-01-01T00:00:00Z"),
    ] {
        assert_eq!(canonical(Calendar::DateTime, text), expected, "{text:?}");
        if Calendar::DateTimeStamp.check_lexical(text).is_ok() {
            assert_eq!(
                canonical(Calendar::DateTimeStamp, text),
                expected,
                "{text:?}"
            );
        }
    }
    assert_eq!(
        canonical(Calendar::DateTimeStamp, "2026-12-22T24:00:00+05:30"),
        "2026-12-23T00:00:00+05:30"
    );
}

#[test]
fn a_time_has_no_day_to_go_to() {
    for (text, expected) in [
        ("12:00:00", "12:00:00"),
        ("12:00:00Z", "12:00:00Z"),
        ("12:00:00+00:00", "12:00:00Z"),
        ("12:00:00-00:00", "12:00:00Z"),
        ("13:00:00+01:00", "13:00:00+01:00"),
        ("24:00:00", "00:00:00"),
        ("24:00:00.0Z", "00:00:00Z"),
        ("24:00:00.000-14:00", "00:00:00-14:00"),
        ("00:00:00", "00:00:00"),
        ("23:59:59.999999999", "23:59:59.999999999"),
        ("23:59:59.9990", "23:59:59.999"),
        ("01:02:03.00", "01:02:03"),
    ] {
        assert_eq!(canonical(Calendar::Time, text), expected, "{text:?}");
    }
}

#[test]
fn dates_and_the_partial_types_keep_their_fields_and_write_the_zero_offset_as_z() {
    for (datatype, text, expected) in [
        (Calendar::Date, "2026-12-18", "2026-12-18"),
        (Calendar::Date, "2026-12-18Z", "2026-12-18Z"),
        (Calendar::Date, "2026-12-18+00:00", "2026-12-18Z"),
        (Calendar::Date, "2026-12-18-00:00", "2026-12-18Z"),
        (Calendar::Date, "2000-01-01+13:00", "2000-01-01+13:00"),
        (Calendar::Date, "1999-12-31-11:00", "1999-12-31-11:00"),
        (Calendar::Date, "2000-02-29", "2000-02-29"),
        (Calendar::Date, "-0044-03-15", "-0044-03-15"),
        (Calendar::Date, "0000-01-01", "0000-01-01"),
        (Calendar::Date, "-0000-01-01-00:00", "0000-01-01Z"),
        (Calendar::GYearMonth, "2026-12", "2026-12"),
        (Calendar::GYearMonth, "2024-02+02:00", "2024-02+02:00"),
        (Calendar::GYearMonth, "-0000-02+00:00", "0000-02Z"),
        (Calendar::GYearMonth, "-0001-02-00:00", "-0001-02Z"),
        (Calendar::GYear, "2026", "2026"),
        (Calendar::GYear, "-0001-05:00", "-0001-05:00"),
        (Calendar::GYear, "12026Z", "12026Z"),
        (Calendar::GYear, "-0000", "0000"),
        (Calendar::GYear, "0000+00:00", "0000Z"),
        (Calendar::GYear, "-123456-00:00", "-123456Z"),
        (Calendar::GMonthDay, "--12-22", "--12-22"),
        (Calendar::GMonthDay, "--02-29Z", "--02-29Z"),
        (Calendar::GMonthDay, "--02-29+00:00", "--02-29Z"),
        (Calendar::GMonthDay, "--01-01-14:00", "--01-01-14:00"),
        (Calendar::GDay, "---15", "---15"),
        (Calendar::GDay, "---15-11:00", "---15-11:00"),
        (Calendar::GDay, "---16+13:00", "---16+13:00"),
        (Calendar::GDay, "---01-00:00", "---01Z"),
        (Calendar::GMonth, "--02", "--02"),
        (Calendar::GMonth, "--12Z", "--12Z"),
        (Calendar::GMonth, "--12+00:00", "--12Z"),
        (Calendar::GMonth, "--12+14:00", "--12+14:00"),
    ] {
        assert_eq!(canonical(datatype, text), expected, "{datatype:?} {text:?}");
    }
}

#[test]
fn equal_instants_keep_their_own_forms() {
    let utc = Calendar::Time.parse_lexical("12:00:00Z").unwrap();
    let other = Calendar::Time.parse_lexical("13:00:00+01:00").unwrap();
    assert_eq!(utc.compare(&other), Some(std::cmp::Ordering::Equal));
    assert_eq!(utc.canonical_lexical(), "12:00:00Z");
    assert_eq!(other.canonical_lexical(), "13:00:00+01:00");
}

/// `yearCanonicalFragmentMap`: `noDecimalPtCanonicalMap` if the size is above 9999, and else
/// `fourDigitCanonicalFragmentMap`.
fn year_fragment(year: i64) -> String {
    if year.abs() > 9999 {
        return year.to_string();
    }
    let sign = if year < 0 { "-" } else { "" };
    let (high, low) = (year.abs() / 100, year.abs() % 100);
    format!("{sign}{high:02}{low:02}")
}

/// `timezoneCanonicalFragmentMap` of an offset in minutes.
fn timezone_fragment(offset: Option<i64>) -> String {
    match offset {
        None => String::new(),
        Some(0) => "Z".to_owned(),
        Some(offset) if offset < 0 => format!("-{:02}:{:02}", -offset / 60, -offset % 60),
        Some(offset) => format!("+{:02}:{:02}", offset / 60, offset % 60),
    }
}

fn days_in_month(year: i64, month: i64) -> i64 {
    let leap = year.rem_euclid(4) == 0 && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0);
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// A valid text of a year, which is not always its canonical fragment.
fn year_texts(year: i64) -> Vec<String> {
    let mut texts = vec![year_fragment(year)];
    if year == 0 {
        texts.push("-0000".to_owned());
    }
    texts
}

const YEARS: [i64; 24] = [
    -100_000,
    -10_001,
    -10_000,
    -9_999,
    -1_000,
    -401,
    -400,
    -100,
    -5,
    -4,
    -1,
    0,
    1,
    4,
    99,
    100,
    400,
    1_900,
    2_000,
    2_024,
    9_999,
    10_000,
    99_999,
    999_999_999_999,
];
/// An offset as it can be written, and its minutes.
const OFFSETS: [(&str, Option<i64>); 9] = [
    ("", None),
    ("Z", Some(0)),
    ("+00:00", Some(0)),
    ("-00:00", Some(0)),
    ("+14:00", Some(840)),
    ("-14:00", Some(-840)),
    ("+05:30", Some(330)),
    ("-00:01", Some(-1)),
    ("-13:59", Some(-839)),
];
/// A time as it can be written, its canonical fragment, and whether it ends the day.
const TIMES: [(&str, &str, bool); 7] = [
    ("00:00:00", "00:00:00", false),
    ("24:00:00", "00:00:00", true),
    ("24:00:00.000", "00:00:00", true),
    ("23:59:59.5", "23:59:59.5", false),
    ("12:30:00.0", "12:30:00", false),
    ("09:05:07.0102030", "09:05:07.010203", false),
    ("23:59:59", "23:59:59", false),
];

#[test]
fn every_date_time_and_date_has_the_form_that_the_mappings_of_appendix_e_give() {
    let mut count = 0;
    for year in YEARS {
        for year_text in year_texts(year) {
            for month in 1..=12 {
                for day in 1..=days_in_month(year, month) {
                    for (offset_text, offset) in OFFSETS {
                        let zone = timezone_fragment(offset);
                        let date = format!("{year_text}-{month:02}-{day:02}{offset_text}");
                        let expected = format!("{}-{month:02}-{day:02}{zone}", year_fragment(year));
                        assert_eq!(canonical(Calendar::Date, &date), expected);
                        for (time_text, time, ends_day) in TIMES {
                            // Only the edges of a month matter for the time of day.
                            if day > 2 && day < 27 && month % 5 != 2 {
                                continue;
                            }
                            let (mut y, mut m, mut d) = (year, month, day);
                            if ends_day {
                                d += 1;
                                if d > days_in_month(y, m) {
                                    (m, d) = (m + 1, 1);
                                }
                                if m > 12 {
                                    (y, m) = (y + 1, 1);
                                }
                            }
                            let text =
                                format!("{year_text}-{month:02}-{day:02}T{time_text}{offset_text}");
                            let expected =
                                format!("{}-{m:02}-{d:02}T{time}{zone}", year_fragment(y));
                            assert_eq!(canonical(Calendar::DateTime, &text), expected);
                            if offset.is_some() {
                                assert_eq!(canonical(Calendar::DateTimeStamp, &text), expected);
                            }
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(count > 100_000, "{count}");
}

#[test]
fn every_time_and_partial_value_has_the_form_that_the_mappings_of_appendix_e_give() {
    for (offset_text, offset) in OFFSETS {
        let zone = timezone_fragment(offset);
        for (time_text, time, _) in TIMES {
            let text = format!("{time_text}{offset_text}");
            assert_eq!(canonical(Calendar::Time, &text), format!("{time}{zone}"));
        }
        for year in YEARS {
            for year_text in year_texts(year) {
                let fragment = year_fragment(year);
                let text = format!("{year_text}{offset_text}");
                assert_eq!(
                    canonical(Calendar::GYear, &text),
                    format!("{fragment}{zone}")
                );
                for month in 1..=12 {
                    let text = format!("{year_text}-{month:02}{offset_text}");
                    let expected = format!("{fragment}-{month:02}{zone}");
                    assert_eq!(canonical(Calendar::GYearMonth, &text), expected);
                }
            }
        }
        for month in 1..=12 {
            let text = format!("--{month:02}{offset_text}");
            assert_eq!(
                canonical(Calendar::GMonth, &text),
                format!("--{month:02}{zone}")
            );
            for day in 1..=days_in_month(2000, month) {
                let text = format!("--{month:02}-{day:02}{offset_text}");
                let expected = format!("--{month:02}-{day:02}{zone}");
                assert_eq!(canonical(Calendar::GMonthDay, &text), expected);
            }
        }
        for day in 1..=31 {
            let text = format!("---{day:02}{offset_text}");
            assert_eq!(
                canonical(Calendar::GDay, &text),
                format!("---{day:02}{zone}")
            );
        }
    }
}

#[test]
fn long_years_and_long_fractions_keep_every_digit() {
    let nines = "9".repeat(50_000);
    let text = format!("{nines}-12-31T24:00:00.000Z");
    let expected = format!("1{}-01-01T00:00:00Z", "0".repeat(50_000));
    assert_eq!(canonical(Calendar::DateTime, &text), expected);
    let text = format!("-1{}-12-31T24:00:00", "0".repeat(50_000));
    assert_eq!(
        canonical(Calendar::DateTime, &text),
        format!("-{nines}-01-01T00:00:00")
    );
    let year = "1234567892".repeat(5_000);
    let text = format!("-{year}-02-29T24:00:00-00:00");
    assert_eq!(
        canonical(Calendar::DateTime, &text),
        format!("-{year}-03-01T00:00:00Z")
    );
    let fraction = "0123456789".repeat(50_000);
    let text = format!("2026-12-22T10:20:30.{fraction}000+00:00");
    let expected = format!("2026-12-22T10:20:30.{}Z", fraction.trim_end_matches('0'));
    assert_eq!(canonical(Calendar::DateTimeStamp, &text), expected);
    let text = format!("10:20:30.{}", "0".repeat(500_000));
    assert_eq!(canonical(Calendar::Time, &text), "10:20:30");
}
