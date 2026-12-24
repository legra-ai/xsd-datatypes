//! `compare` of numbers, calendar values and durations.
use std::cmp::Ordering::{self, Equal, Greater, Less};
use xsd_datatypes::{
    XsdCalendarDatatype, XsdDurationDatatype, XsdNumericDatatype, XsdNumericValue,
};

fn number(datatype: XsdNumericDatatype, lexical: &str) -> XsdNumericValue {
    datatype.parse_lexical(lexical).unwrap()
}
fn decimals(a: &str, b: &str) -> Option<Ordering> {
    let decimal = |lexical| number(XsdNumericDatatype::Decimal, lexical);
    let order = decimal(a).compare(&decimal(b));
    let reversed = decimal(b).compare(&decimal(a));
    assert_eq!(reversed, order.map(Ordering::reverse), "{a} {b}");
    order
}
fn calendar(datatype: XsdCalendarDatatype, a: &str, b: &str) -> Option<Ordering> {
    let value = |lexical| datatype.parse_lexical(lexical).unwrap();
    let order = value(a).compare(&value(b));
    let reversed = value(b).compare(&value(a));
    assert_eq!(reversed, order.map(Ordering::reverse), "{a} {b}");
    order
}

#[test]
fn decimals_are_compared_exactly() {
    for (a, b, order) in [
        ("1", "1.0", Equal),
        ("0", "-0.0", Equal),
        ("-1", "0", Less),
        ("-2", "-1", Less),
        ("9", "10", Less),
        ("0.1", "0.10000000000000000000000000001", Less),
        ("100000000000000000000", "99999999999999999999.9", Greater),
        ("0.5", "0.4999", Greater),
        ("1024", "1000", Greater),
        ("625", "0.625", Greater),
    ] {
        assert_eq!(decimals(a, b), Some(order), "{a} {b}");
    }
}

#[test]
fn small_decimals_have_the_order_of_integers() {
    // Powers of two and five take different ways through the comparison.
    let numbers: Vec<i64> = (-130..130).chain([625, 1024, 3125, 4096, 10_000]).collect();
    for a in &numbers {
        for b in &numbers {
            let text = |n: i64| {
                let sign = if n < 0 { "-" } else { "" };
                format!("{sign}{}.{:02}", n.abs() / 100, n.abs() % 100)
            };
            assert_eq!(decimals(&text(*a), &text(*b)), Some(a.cmp(b)), "{a} {b}");
        }
    }
}

#[test]
fn enormous_powers_are_not_multiplied_out() {
    let made = |digits, exponent| XsdNumericValue::try_from_decimal(digits, exponent).unwrap();
    let (large, larger) = (made("7", i64::MAX / 2), made("8", i64::MAX / 2));
    assert_eq!(large.compare(&made("1", 0)), Some(Greater));
    assert_eq!(large.compare(&made("-1", i64::MAX / 2)), Some(Greater));
    assert_eq!(made("7", i64::MIN / 2).compare(&made("1", 0)), Some(Less));
    assert_eq!(large.compare(&larger), Some(Less));
    let float = number(XsdNumericDatatype::Double, "1e300");
    assert_eq!(large.compare(&float), Some(Greater));
}

#[test]
fn other_numbers_are_promoted() {
    use XsdNumericDatatype::{Decimal, Double, Float, Integer};
    for (a, b, order) in [
        ((Float, "0.1"), (Decimal, "0.1"), Some(Equal)),
        ((Double, "0.1"), (Decimal, "0.1"), Some(Equal)),
        ((Float, "0.1"), (Double, "0.1"), Some(Greater)),
        ((Double, "-0"), (Integer, "0"), Some(Equal)),
        ((Float, "-0"), (Float, "0"), Some(Equal)),
        ((Double, "INF"), (Integer, "5"), Some(Greater)),
        ((Float, "-INF"), (Double, "-INF"), Some(Equal)),
        ((Double, "NaN"), (Double, "NaN"), None),
        ((Integer, "1"), (Float, "NaN"), None),
        ((Integer, "16777217"), (Float, "16777216"), Some(Equal)),
        ((Integer, "16777217"), (Double, "16777216"), Some(Greater)),
    ] {
        let [a_value, b_value] = [a, b].map(|(datatype, lexical)| number(datatype, lexical));
        assert_eq!(a_value.compare(&b_value), order, "{a:?} {b:?}");
        let reversed = order.map(Ordering::reverse);
        assert_eq!(b_value.compare(&a_value), reversed, "{b:?} {a:?}");
    }
}

#[test]
fn date_times_are_compared_as_instants() {
    for (a, b, order) in [
        (
            "2002-10-10T12:00:00Z",
            "2002-10-10T13:00:00+01:00",
            Some(Equal),
        ),
        (
            "2002-10-10T12:00:00Z",
            "2002-10-10T12:00:00+01:00",
            Some(Greater),
        ),
        ("2002-10-10T12:00:00", "2002-10-10T12:00:00.5", Some(Less)),
        ("2002-12-31T24:00:00", "2003-01-01T00:00:00", Some(Equal)),
        (
            "2002-12-31T23:30:00-01:00",
            "2003-01-01T00:30:00Z",
            Some(Equal),
        ),
        // Only one has a time zone: certain beyond 14 hours, and not at them.
        ("2002-10-10T12:00:00-05:00", "2002-10-10T12:00:00", None),
        ("2000-01-15T12:00:00", "2000-01-16T12:00:00Z", Some(Less)),
        ("2000-01-15T00:00:00", "2000-01-15T14:00:00Z", None),
        ("2000-01-15T00:00:00", "2000-01-15T14:00:01Z", Some(Less)),
        ("2000-01-15T14:00:00", "2000-01-15T00:00:00Z", None),
        ("2000-01-15T14:00:01", "2000-01-15T00:00:00Z", Some(Greater)),
        ("-0001-12-31T00:00:00Z", "0000-01-01T00:00:00Z", Some(Less)),
        (
            "12002-01-01T00:00:00Z",
            "2002-01-01T00:00:00Z",
            Some(Greater),
        ),
    ] {
        assert_eq!(
            calendar(XsdCalendarDatatype::DateTime, a, b),
            order,
            "{a} {b}"
        );
    }
}

#[test]
fn a_day_follows_the_one_before() {
    // An offset of one day is one day, over leap years, centuries and the year 0.
    let days = |year: i32, month: u32| match month {
        4 | 6 | 9 | 11 => 30,
        2 if year.rem_euclid(4) == 0
            && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0) =>
        {
            29
        }
        2 => 28,
        _ => 31,
    };
    let text = |year: i32, month: u32, day: u32, time: &str| {
        let sign = if year < 0 { "-" } else { "" };
        format!("{sign}{:04}-{month:02}-{day:02}T{time}", year.abs())
    };
    for year in [
        -401, -400, -101, -100, -5, -4, -1, 0, 1, 4, 100, 400, 1900, 1999, 2000, 2024,
    ] {
        let mut previous = text(year - 1, 12, 31, "18:00:00-06:00");
        for month in 1..=12 {
            for day in 1..=days(year, month) {
                let start = text(year, month, day, "00:00:00Z");
                let order = calendar(XsdCalendarDatatype::DateTime, &previous, &start);
                assert_eq!(order, Some(Equal), "{previous} {start}");
                previous = text(year, month, day, "18:00:00-06:00");
            }
        }
    }
}

#[test]
fn other_calendar_values() {
    use XsdCalendarDatatype::{
        Date, DateTime, DateTimeStamp, GDay, GMonthDay, GYear, GYearMonth, Time,
    };
    for (datatype, a, b, order) in [
        (Date, "2024-02-29", "2024-03-01", Some(Less)),
        (Date, "2024-02-29Z", "2024-02-29+01:00", Some(Greater)),
        (Date, "2024-02-29Z", "2024-02-29", None),
        (Time, "09:00:00", "10:00:00", Some(Less)),
        (Time, "09:00:00Z", "10:00:00+01:00", Some(Equal)),
        (GYear, "1999", "2000", Some(Less)),
        (GYearMonth, "2000-02", "2000-01", Some(Greater)),
        (GMonthDay, "--02-29", "--03-01", Some(Less)),
        (GDay, "---31", "---30", Some(Greater)),
    ] {
        assert_eq!(calendar(datatype, a, b), order, "{a} {b}");
    }
    let [date, time] = [(Date, "2024-01-01"), (Time, "00:00:00")]
        .map(|(datatype, lexical)| datatype.parse_lexical(lexical).unwrap());
    assert_eq!(date.compare(&time), None);
    let [plain, stamp] = [DateTime, DateTimeStamp]
        .map(|datatype| datatype.parse_lexical("2024-01-01T00:00:00Z").unwrap());
    assert_eq!(plain.compare(&stamp), Some(Equal));
}

#[test]
fn durations_have_an_order_if_months_and_seconds_agree() {
    let value = |lexical| {
        XsdDurationDatatype::Duration
            .parse_lexical(lexical)
            .unwrap()
    };
    for (a, b, order) in [
        ("P1Y", "P12M", Some(Equal)),
        ("P1D", "PT24H", Some(Equal)),
        ("PT1.5S", "PT1.25S", Some(Greater)),
        ("P1M", "P1M1D", Some(Less)),
        ("P1M", "P2M1D", Some(Less)),
        ("-P1D", "P1D", Some(Less)),
        ("P1M", "P30D", None),
    ] {
        assert_eq!(value(a).compare(&value(b)), order, "{a} {b}");
        assert_eq!(
            value(b).compare(&value(a)),
            order.map(Ordering::reverse),
            "{b} {a}"
        );
    }
}
