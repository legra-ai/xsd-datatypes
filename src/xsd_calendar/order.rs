//! The order of calendar values on the timeline.
use super::{DateFields, XsdCalendarDatatype, XsdCalendarValue, lexical::Lexical};
use crate::ExactNumber;
use num_bigint::BigInt;
use std::cmp::Ordering;

/// Minutes since the start of the year 0, and seconds.
struct Instant {
    minutes: BigInt,
    seconds: ExactNumber,
}
impl Instant {
    fn compare(&self, other: &Self) -> Option<Ordering> {
        let minutes = self.minutes.cmp(&other.minutes);
        if minutes.is_ne() {
            return Some(minutes);
        }
        self.seconds.compare(&other.seconds)
    }
}

impl XsdCalendarValue {
    /// The greatest offset of a time zone, in minutes.
    const GREATEST_OFFSET: i16 = 14 * 60;

    /// Which value is earlier, with the partial order of XML Schema.
    ///
    /// Values are compared as instants, so `2002-10-10T12:00:00Z` and
    /// `2002-10-10T13:00:00+01:00` are equal here, although `==` tells them apart. Two
    /// values without a time zone are compared as they are. If only one has a time zone,
    /// there is an answer only if it is the same for every zone that the other can be in.
    ///
    /// `None` if there is no such answer, or for values of different kinds, such as a date
    /// and a time. `xsd:dateTimeStamp` is of the kind of `xsd:dateTime`.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Option<Ordering> {
        if self.kind() != other.kind() {
            return None;
        }
        match (self.fields.timezone, other.fields.timezone) {
            (Some(zone), Some(other_zone)) => {
                let other = other.instant(other_zone);
                self.instant(zone).compare(&other)
            }
            (None, None) => self.instant(0).compare(&other.instant(0)),
            (Some(zone), None) => self.instant(zone).compare_with_any_zone(other),
            (None, Some(zone)) => {
                let order = other.instant(zone).compare_with_any_zone(self);
                order.map(Ordering::reverse)
            }
        }
    }
    fn kind(&self) -> XsdCalendarDatatype {
        match self.datatype {
            XsdCalendarDatatype::DateTimeStamp => XsdCalendarDatatype::DateTime,
            other => other,
        }
    }
    /// The start of the value in a time zone. What the value does not say is that of the
    /// last day of 1972, as XML Schema has it.
    fn instant(&self, zone: i16) -> Instant {
        let date = self.fields.date.as_ref();
        let year = date.and_then(|date| date.year.clone());
        let year = year.unwrap_or_else(|| BigInt::from(1972));
        let month = date.and_then(|date| date.month).unwrap_or(12);
        let day = date.and_then(|date| date.day);
        let day = day.unwrap_or_else(|| Lexical::days(Lexical::is_leap(&year), month));
        let zero = || ExactNumber::try_from_integer("0").expect("zero is an integer");
        let time = self.fields.time.clone();
        let (hour, minute, seconds) = time.unwrap_or_else(|| (0, 0, zero()));
        let minutes = DateFields::days_before(&year, month, day) * 1440
            + (i32::from(hour) * 60 + i32::from(minute) - i32::from(zone));
        Instant { minutes, seconds }
    }
}
impl Instant {
    fn compare_with_any_zone(&self, local: &XsdCalendarValue) -> Option<Ordering> {
        let greatest = XsdCalendarValue::GREATEST_OFFSET;
        let earliest = local.instant(greatest);
        let latest = local.instant(-greatest);
        match (self.compare(&earliest)?, self.compare(&latest)?) {
            (Ordering::Less, _) => Some(Ordering::Less),
            (_, Ordering::Greater) => Some(Ordering::Greater),
            _ => None,
        }
    }
}
impl DateFields {
    /// The days from the start of the year 0 to a day, in the Gregorian calendar of all
    /// time.
    fn days_before(year: &BigInt, month: u8, day: u8) -> BigInt {
        let one = BigInt::from(1);
        let before = year - &one;
        // The leap years up to the year before, rounded down for years before 0.
        let every = |years: u16| -> BigInt {
            let years = BigInt::from(years);
            let rest = ((&before % &years) + &years) % &years;
            (&before - rest) / years
        };
        let leaps = every(4) - every(100) + every(400);
        let is_leap = Lexical::is_leap(year);
        let months = (1..month).map(|month| u16::from(Lexical::days(is_leap, month)));
        year * 365 + leaps + (months.sum::<u16>() + u16::from(day) - 1)
    }
}
