//! Raw ASCII grammar and Gregorian mapping, bounded by the caller's input cap.
use super::{DateFields, Fields, XsdCalendarDatatype, XsdCalendarError};
use crate::{ExactNumber, number::Digits};
use num_bigint::BigInt;

/// A valid text in its parts. Long numbers are still text, so this allocates nothing.
pub(super) struct Lexical<'a> {
    year: Option<&'a str>,
    month: Option<u8>,
    day: Option<u8>,
    time: Option<Clock<'a>>,
    timezone: Option<i16>,
}
/// Hour, minute, two digits of the second and the digits of its fraction.
type Clock<'a> = (u8, u8, &'a str, &'a str);
mod canonical;
mod partial;
impl<'a> Lexical<'a> {
    pub(super) fn parse(
        input: &'a str,
        datatype: XsdCalendarDatatype,
    ) -> Result<Self, XsdCalendarError> {
        let (body, timezone) = Self::timezone(input)?;
        let mut result = match datatype {
            XsdCalendarDatatype::Date => Self::date(body)?,
            XsdCalendarDatatype::Time => Self::empty(),
            XsdCalendarDatatype::DateTime | XsdCalendarDatatype::DateTimeStamp => {
                let (date, time) = body
                    .split_once('T')
                    .ok_or(XsdCalendarError::InvalidLexical)?;
                let mut result = Self::date(date)?;
                result.time = Some(Self::time(time)?);
                result
            }
            _ => Self::partial(body, datatype)?,
        };
        if datatype == XsdCalendarDatatype::Time {
            result.time = Some(Self::time(body)?);
        }
        if datatype == XsdCalendarDatatype::DateTimeStamp && timezone.is_none() {
            return Err(XsdCalendarError::InvalidLexical);
        }
        result.timezone = timezone;
        Ok(result)
    }

    fn empty() -> Self {
        Self {
            year: None,
            month: None,
            day: None,
            time: None,
            timezone: None,
        }
    }

    /// The value of the text, with its numbers.
    pub(super) fn to_fields(&self) -> Result<Fields, XsdCalendarError> {
        let year = match self.year {
            Some(year) => Some(
                Digits::try_new(year)
                    .ok_or(XsdCalendarError::InvalidLexical)?
                    .to_integer(),
            ),
            None => None,
        };
        let has_date = year.is_some() || self.month.is_some() || self.day.is_some();
        let mut date = has_date.then_some(DateFields {
            year,
            month: self.month,
            day: self.day,
        });
        let time = match self.time {
            Some((hour, minute, second, fraction)) => {
                let second = Self::second(second, fraction)?;
                if let (24, Some(date)) = (hour, &mut date) {
                    Self::next_date(date);
                }
                Some((hour % 24, minute, second))
            }
            None => None,
        };
        Ok(Fields {
            date,
            time,
            timezone: self.timezone,
        })
    }

    fn second(whole: &str, fraction: &str) -> Result<ExactNumber, XsdCalendarError> {
        // bounded: at most one capped lexical value's second digits.
        let coefficient = [whole, fraction].concat();
        ExactNumber::try_from_decimal(&coefficient, -(fraction.len() as i64))
            .map_err(|_| XsdCalendarError::RepresentationLimit)
    }

    fn timezone(input: &str) -> Result<(&str, Option<i16>), XsdCalendarError> {
        if let Some(body) = input.strip_suffix('Z') {
            return Ok((body, Some(0)));
        }
        if input.len() >= 6 {
            let start = input.len() - 6;
            let suffix = &input.as_bytes()[start..];
            if matches!(suffix[0], b'+' | b'-') && suffix[3] == b':' {
                let hour = Self::pair(&suffix[1..3])?;
                let minute = Self::pair(&suffix[4..6])?;
                if suffix[3] != b':' || hour > 14 || minute > 59 || (hour == 14 && minute != 0) {
                    return Err(XsdCalendarError::InvalidLexical);
                }
                let offset = i16::from(hour) * 60 + i16::from(minute);
                // All six suffix bytes are ASCII, so start is a UTF-8 boundary.
                return Ok((
                    &input[..start],
                    Some(if suffix[0] == b'-' { -offset } else { offset }),
                ));
            }
        }
        Ok((input, None))
    }

    fn date(input: &'a str) -> Result<Self, XsdCalendarError> {
        let digits = input.strip_prefix('-').unwrap_or(input);
        let year_len = digits.bytes().take_while(u8::is_ascii_digit).count();
        if year_len < 4 || (year_len > 4 && digits.starts_with('0')) {
            return Err(XsdCalendarError::InvalidLexical);
        }
        let tail = digits
            .as_bytes()
            .get(year_len..)
            .ok_or(XsdCalendarError::InvalidLexical)?;
        if tail.len() != 6 || tail[0] != b'-' || tail[3] != b'-' {
            return Err(XsdCalendarError::InvalidLexical);
        }
        let year_end = year_len + usize::from(input.starts_with('-'));
        let year = &input[..year_end];
        let month = Self::pair(&tail[1..3])?;
        let day = Self::pair(&tail[4..6])?;
        if !(1..=12).contains(&month)
            || day == 0
            || day > Self::days(Self::is_leap_text(year), month)
        {
            return Err(XsdCalendarError::InvalidLexical);
        }
        Ok(Self {
            year: Some(year),
            month: Some(month),
            day: Some(day),
            ..Self::empty()
        })
    }

    fn time(input: &'a str) -> Result<Clock<'a>, XsdCalendarError> {
        let bytes = input.as_bytes();
        if bytes.len() < 8 || bytes[2] != b':' || bytes[5] != b':' {
            return Err(XsdCalendarError::InvalidLexical);
        }
        let hour = Self::pair(&bytes[..2])?;
        let minute = Self::pair(&bytes[3..5])?;
        let second = Self::pair(&bytes[6..8])?;
        let fraction = if bytes.len() == 8 {
            &bytes[8..]
        } else {
            if bytes[8] != b'.' || bytes.len() == 9 || !bytes[9..].iter().all(u8::is_ascii_digit) {
                return Err(XsdCalendarError::InvalidLexical);
            }
            &bytes[9..]
        };
        if hour > 24
            || minute > 59
            || second > 59
            || (hour == 24
                && (minute != 0 || second != 0 || fraction.iter().any(|byte| *byte != b'0')))
        {
            return Err(XsdCalendarError::InvalidLexical);
        }
        // All bytes are ASCII, so these are UTF-8 boundaries.
        Ok((
            hour,
            minute,
            &input[6..8],
            &input[bytes.len() - fraction.len()..],
        ))
    }

    fn pair(input: &[u8]) -> Result<u8, XsdCalendarError> {
        if input.len() != 2 || !input.iter().all(u8::is_ascii_digit) {
            return Err(XsdCalendarError::InvalidLexical);
        }
        Ok((input[0] - b'0') * 10 + input[1] - b'0')
    }

    pub(super) fn days(is_leap: bool, month: u8) -> u8 {
        match month {
            4 | 6 | 9 | 11 => 30,
            2 => 28 + u8::from(is_leap),
            _ => 31,
        }
    }

    pub(super) fn is_leap(year: &BigInt) -> bool {
        year % 4 == BigInt::from(0)
            && (year % 100 != BigInt::from(0) || year % 400 == BigInt::from(0))
    }

    /// [`Self::is_leap`] of the text of a year. Its last four digits decide, because 400
    /// divides 10,000. The grammar demands four.
    fn is_leap_text(year: &str) -> bool {
        let last = year.bytes().skip(year.len() - 4);
        let year = last.fold(0u16, |year, digit| year * 10 + u16::from(digit - b'0'));
        year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
    }
}
