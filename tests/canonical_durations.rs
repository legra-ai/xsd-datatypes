//! The canonical forms of the duration types, as appendix E.2 of XSD 1.1 has them.
use std::borrow::Cow;
use xsd_datatypes::{XSD_DURATION_MAX_DIGITS, XsdDurationDatatype as Duration, XsdDurationError};

fn canonical(datatype: Duration, text: &str) -> String {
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
fn every_rule_of_duration() {
    for (text, expected) in [
        ("P1Y2M3DT4H5M6.7S", "P1Y2M3DT4H5M6.7S"),
        ("P14M", "P1Y2M"),
        ("P12M", "P1Y"),
        ("P1Y12M", "P2Y"),
        ("PT36H", "P1DT12H"),
        ("PT24H", "P1D"),
        ("PT60S", "PT1M"),
        ("PT3600S", "PT1H"),
        ("PT86400S", "P1D"),
        ("PT90061.5S", "P1DT1H1M1.5S"),
        ("PT60M", "PT1H"),
        ("-P1Y", "-P1Y"),
        ("P1M", "P1M"),
        ("P30D", "P30D"),
        ("P00Y00M1D", "P1D"),
        ("P0Y0M0DT0H0M1S", "PT1S"),
        ("P0001Y", "P1Y"),
        // One sign, in front of `P`, and none for zero.
        ("-P14MT36H", "-P1Y2M1DT12H"),
        ("-PT.5S", "-PT0.5S"),
        ("-PT0S", "PT0S"),
        ("-P0Y0M0DT0H0M0.000S", "PT0S"),
        ("P0Y", "PT0S"),
        ("P0M", "PT0S"),
        ("P0D", "PT0S"),
        ("PT0H", "PT0S"),
        ("PT0.0S", "PT0S"),
        ("PT0S", "PT0S"),
        // The point of the seconds.
        ("PT.5S", "PT0.5S"),
        ("PT1.S", "PT1S"),
        ("PT1.50S", "PT1.5S"),
        ("PT01.050S", "PT1.05S"),
        ("PT60.5S", "PT1M0.5S"),
        (
            "PT0.0000000000000000000000001S",
            "PT0.0000000000000000000000001S",
        ),
        ("PT1M.000S", "PT1M"),
        // Months and seconds stay apart: no days become months, and no months days.
        ("P1M31D", "P1M31D"),
        ("P45D", "P45D"),
        ("P366D", "P366D"),
        ("P13MT744H", "P1Y1M31D"),
        ("P1Y2M", "P1Y2M"),
        ("P1YT1S", "P1YT1S"),
        ("P1Y1D", "P1Y1D"),
        ("P99999999999999999999999Y", "P99999999999999999999999Y"),
        ("-P99999999999999999999999D", "-P99999999999999999999999D"),
        ("PT99999999999999999999999H", "P4166666666666666666666DT15H"),
    ] {
        assert_eq!(canonical(Duration::Duration, text), expected, "{text:?}");
    }
}

#[test]
fn the_derived_types_have_the_form_of_their_part_and_their_own_zero() {
    for (datatype, text, expected) in [
        (Duration::YearMonthDuration, "P13M", "P1Y1M"),
        (Duration::YearMonthDuration, "-P2Y", "-P2Y"),
        (Duration::YearMonthDuration, "-P0Y24M", "-P2Y"),
        (Duration::YearMonthDuration, "P0Y11M", "P11M"),
        (Duration::YearMonthDuration, "P0Y", "P0M"),
        (Duration::YearMonthDuration, "P0M", "P0M"),
        (Duration::YearMonthDuration, "-P0M", "P0M"),
        (Duration::YearMonthDuration, "-P0Y0M", "P0M"),
        (Duration::DayTimeDuration, "P1DT24H", "P2D"),
        (Duration::DayTimeDuration, "-PT1.50S", "-PT1.5S"),
        (Duration::DayTimeDuration, "PT0S", "PT0S"),
        (Duration::DayTimeDuration, "P0D", "PT0S"),
        (Duration::DayTimeDuration, "-P0DT0H", "PT0S"),
        (Duration::DayTimeDuration, "PT1440M", "P1D"),
        (Duration::DayTimeDuration, "PT.5S", "PT0.5S"),
        (Duration::DayTimeDuration, "PT1.S", "PT1S"),
    ] {
        assert_eq!(canonical(datatype, text), expected, "{datatype:?} {text:?}");
    }
    // Equal values of different datatypes keep their own forms.
    let months = Duration::YearMonthDuration.parse_lexical("P0Y").unwrap();
    let general = Duration::Duration.parse_lexical("P0Y").unwrap();
    assert_eq!(months, general);
    assert_eq!(months.canonical_lexical(), "P0M");
    assert_eq!(general.canonical_lexical(), "PT0S");
}

/// The parts of a valid text: years, months, days, hours, minutes, and the seconds in
/// units of `10^-6`. Every number of the tests here fits.
fn parts(text: &str) -> (bool, [u128; 5], u128) {
    let negative = text.starts_with('-');
    let (date, time) = text.trim_start_matches('-')[1..]
        .split_once('T')
        .unwrap_or((&text.trim_start_matches('-')[1..], ""));
    let mut whole = [0; 5];
    let mut micros = 0;
    for (part, units, first) in [(date, "YMD", 0), (time, "HMS", 3)] {
        let mut rest = part;
        while let Some(end) = rest.find(|unit: char| unit.is_ascii_alphabetic()) {
            let (number, unit) = (&rest[..end], &rest[end..=end]);
            let index = first + units.find(unit).unwrap();
            if index == 5 {
                let (seconds, fraction) = number.split_once('.').unwrap_or((number, ""));
                let seconds: u128 = if seconds.is_empty() {
                    0
                } else {
                    seconds.parse().unwrap()
                };
                let fraction: u128 = format!("{fraction:0<6}").parse().unwrap();
                micros = seconds * 1_000_000 + fraction;
            } else {
                whole[index] = number.parse().unwrap();
            }
            rest = &rest[end + 1..];
        }
    }
    (negative, whole, micros)
}

/// `durationCanonicalMap` with `yearMonthDurationCanonicalMap`, with machine numbers.
fn simple_form(datatype: Duration, text: &str) -> String {
    let (negative, [years, months, days, hours, minutes], micros) = parts(text);
    let m = years * 12 + months;
    let ss = ((days * 24 + hours) * 60 + minutes) * 60_000_000 + micros;
    let sign = if negative && (m != 0 || ss != 0) {
        "-"
    } else {
        ""
    };
    // duYearMonthCanonicalFragmentMap
    let (y, mo) = (m / 12, m % 12);
    let year_month = match (y, mo) {
        (0, mo) => format!("{mo}M"),
        (y, 0) => format!("{y}Y"),
        (y, mo) => format!("{y}Y{mo}M"),
    };
    // duDayTimeCanonicalFragmentMap
    let second = 1_000_000;
    let (d, h) = (
        ss / (86_400 * second),
        ss % (86_400 * second) / (3_600 * second),
    );
    let (mi, s) = (ss % (3_600 * second) / (60 * second), ss % (60 * second));
    let mut day_time = if d == 0 {
        String::new()
    } else {
        format!("{d}D")
    };
    if ss == 0 {
        day_time = "T0S".to_owned();
    } else if h != 0 || mi != 0 || s != 0 {
        day_time += "T";
        if h != 0 {
            day_time += &format!("{h}H");
        }
        if mi != 0 {
            day_time += &format!("{mi}M");
        }
        if s != 0 && s % second == 0 {
            day_time += &format!("{}S", s / second);
        } else if s != 0 {
            let fraction = format!("{:06}", s % second);
            day_time += &format!("{}.{}S", s / second, fraction.trim_end_matches('0'));
        }
    }
    if datatype == Duration::YearMonthDuration || (m != 0 && ss == 0) {
        format!("{sign}P{year_month}")
    } else if m != 0 {
        format!("{sign}P{year_month}{day_time}")
    } else {
        format!("{sign}P{day_time}")
    }
}

/// Every text of at most `length` characters of an alphabet.
fn texts(alphabet: &[u8], length: usize, mut action: impl FnMut(&str)) {
    let mut indexes = Vec::new();
    loop {
        let text: Vec<u8> = indexes.iter().map(|index| alphabet[*index]).collect();
        action(std::str::from_utf8(&text).unwrap());
        let mut place = indexes.len();
        loop {
            if place == 0 {
                indexes.insert(0, 0);
                break;
            }
            place -= 1;
            indexes[place] += 1;
            if indexes[place] < alphabet.len() {
                break;
            }
            indexes[place] = 0;
        }
        if indexes.len() > length {
            return;
        }
    }
}

#[test]
fn every_short_text_has_the_form_that_the_mappings_of_appendix_e_give() {
    let mut valid = 0;
    texts(b"-PT.019YMDHS", 6, |text| {
        for datatype in Duration::ALL {
            if datatype.check_lexical(text).is_ok() {
                valid += 1;
                assert_eq!(
                    canonical(datatype, text),
                    simple_form(datatype, text),
                    "{text:?}"
                );
            }
        }
    });
    assert!(valid > 1_000, "{valid}");
}

#[test]
fn every_carry_between_the_parts_has_the_form_that_the_mappings_give() {
    let numbers = ["", "0", "1", "11", "12", "13", "24", "25", "60", "1000"];
    let seconds = [
        "",
        "0",
        "59",
        "60",
        "61.50",
        ".5",
        "1.",
        "59.999999",
        "86400",
        "3599.010",
    ];
    let mut count = 0;
    for years in ["", "0", "1", "10"] {
        for months in numbers {
            for days in ["", "0", "1", "31", "366"] {
                for hours in ["", "0", "1", "23", "24", "25", "1000"] {
                    for minutes in ["", "0", "1", "59", "60", "1439", "1440"] {
                        for second in seconds {
                            let part = |number: &str, unit: &str| {
                                if number.is_empty() {
                                    String::new()
                                } else {
                                    format!("{number}{unit}")
                                }
                            };
                            let date = [part(years, "Y"), part(months, "M"), part(days, "D")];
                            let time = [part(hours, "H"), part(minutes, "M"), part(second, "S")];
                            let (date, time) = (date.concat(), time.concat());
                            if date.is_empty() && time.is_empty() {
                                continue;
                            }
                            let time = if time.is_empty() {
                                time
                            } else {
                                format!("T{time}")
                            };
                            for sign in ["", "-"] {
                                let text = format!("{sign}P{date}{time}");
                                for datatype in Duration::ALL {
                                    if datatype.check_lexical(&text).is_err() {
                                        continue;
                                    }
                                    let expected = simple_form(datatype, &text);
                                    assert_eq!(canonical(datatype, &text), expected, "{text:?}");
                                    count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(count > 100_000, "{count}");
}

#[test]
fn numbers_up_to_the_digit_limit_keep_every_digit() {
    let nines = "9".repeat(XSD_DURATION_MAX_DIGITS - 200);
    let fraction = "0".repeat(49) + "1" + &"0".repeat(50);
    let text = format!("-P{nines}DT3661.{fraction}S");
    let expected = format!("-P{nines}DT1H1M1.{}1S", "0".repeat(49));
    assert_eq!(canonical(Duration::DayTimeDuration, &text), expected);
    // 864 with zeros is a whole number of days.
    let text = format!("PT864{}S", "0".repeat(4_000));
    let expected = format!("P1{}D", "0".repeat(3_998));
    assert_eq!(canonical(Duration::Duration, &text), expected);
    // Nines are three more than a multiple of twelve.
    let text = format!("P{nines}M");
    let expected = format!("P8{}Y3M", "3".repeat(nines.len() - 2));
    assert_eq!(canonical(Duration::YearMonthDuration, &text), expected);
    let text = format!("PT.{}1S", "0".repeat(XSD_DURATION_MAX_DIGITS - 2));
    assert_eq!(
        canonical(Duration::Duration, &text),
        format!("PT0{}", &text[2..])
    );
}

#[test]
fn the_form_of_a_text_at_the_digit_limit_can_have_more_digits_than_the_limit() {
    let text = format!("PT.{}1S", "0".repeat(XSD_DURATION_MAX_DIGITS - 1));
    let value = Duration::Duration.parse_lexical(&text).unwrap();
    let form = value.canonical_lexical();
    assert_eq!(form, format!("PT0{}", &text[2..]));
    // The form is valid, but the value of a text with so many digits is not made.
    assert_eq!(Duration::Duration.check_lexical(&form), Ok(()));
    assert_eq!(
        Duration::Duration.parse_lexical(&form).map(|_| ()),
        Err(XsdDurationError::NumericLimit)
    );
}
