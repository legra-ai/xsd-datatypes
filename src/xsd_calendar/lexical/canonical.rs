//! The canonical form of a valid text, written from its parts without any number.
use super::Lexical;
use crate::canonical::Repeated;
use std::fmt;

impl Lexical<'_> {
    /// The canonical mappings of XSD 1.1, appendix E.3.6.
    pub(in crate::xsd_calendar) fn write_canonical<W: fmt::Write>(
        &self,
        out: &mut W,
    ) -> fmt::Result {
        let (mut month, mut day, mut next_year) = (self.month, self.day, false);
        // The end of a day is the start of the next one, if the value has a day.
        if let (Some((24, ..)), Some(year), Some(this_month), Some(this_day)) =
            (self.time, self.year, self.month, self.day)
        {
            if this_day < Self::days(Self::is_leap_text(year), this_month) {
                day = Some(this_day + 1);
            } else {
                day = Some(1);
                month = Some(this_month % 12 + 1);
                next_year = this_month == 12;
            }
        }
        match self.year {
            Some(year) if next_year => Year::new(year).write_next(out)?,
            Some(year) => Year::new(year).write(out)?,
            // `--MM` and `--MM-DD` have one more hyphen than their parts, `---DD` two more.
            None if month.is_some() => out.write_char('-')?,
            None if day.is_some() => out.write_str("--")?,
            None => {}
        }
        for part in [month, day].into_iter().flatten() {
            write!(out, "-{part:02}")?;
        }
        if let Some((hour, minute, second, fraction)) = self.time {
            if self.year.is_some() {
                out.write_char('T')?;
            }
            write!(out, "{:02}:{minute:02}:{second}", hour % 24)?;
            let fraction = fraction.trim_end_matches('0');
            if !fraction.is_empty() {
                write!(out, ".{fraction}")?;
            }
        }
        match self.timezone {
            None => Ok(()),
            Some(0) => out.write_char('Z'),
            Some(offset) => {
                let sign = if offset < 0 { '-' } else { '+' };
                let minutes = offset.unsigned_abs();
                write!(out, "{sign}{:02}:{:02}", minutes / 60, minutes % 60)
            }
        }
    }
}

/// The text of a valid year: at least four digits, and more only without a zero in front.
struct Year<'a> {
    negative: bool,
    digits: &'a str,
}
impl<'a> Year<'a> {
    fn new(text: &'a str) -> Self {
        let digits = text.strip_prefix('-').unwrap_or(text);
        Self {
            // The year zero has no sign, although `-0000` is a valid text.
            negative: text.starts_with('-') && digits.bytes().any(|digit| digit != b'0'),
            digits,
        }
    }

    fn write<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        if self.negative {
            out.write_char('-')?;
        }
        out.write_str(self.digits)
    }

    /// The year after this one, in digits: no number is built, so a year may be long.
    fn write_next<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        let count = self.digits.len();
        if self.negative {
            // One less than a number that is not zero: the zeros at its end become nines.
            let kept = self.digits.trim_end_matches('0');
            let (head, last) = kept.split_at(kept.len() - 1);
            let last = char::from(last.as_bytes()[0] - 1);
            let nines = count - kept.len();
            let is_zero = nines == 0 && last == '0' && head.bytes().all(|digit| digit == b'0');
            if !is_zero {
                out.write_char('-')?;
            }
            out.write_str(head)?;
            // A year of more than four digits loses the zero that comes in front.
            if !(head.is_empty() && last == '0' && count > 4) {
                out.write_char(last)?;
            }
            return Repeated('9', nines).write(out);
        }
        // One more: the nines at its end become zeros.
        let kept = self.digits.trim_end_matches('9');
        if kept.is_empty() {
            out.write_char('1')?;
        } else {
            let (head, last) = kept.split_at(kept.len() - 1);
            out.write_str(head)?;
            out.write_char(char::from(last.as_bytes()[0] + 1))?;
        }
        Repeated('0', count - kept.len()).write(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_year_is_one_more_for_every_year_near_a_change_of_length() {
        let mut years: Vec<i64> = (-20_005..=20_005).collect();
        years.extend([-100_000, -99_999, 99_999, 999_999, -1_000_000, -1_000_001]);
        for year in years {
            let text = |year: i64| {
                let sign = if year < 0 { "-" } else { "" };
                format!("{sign}{:04}", year.unsigned_abs())
            };
            let mut next = String::new();
            Year::new(&text(year)).write_next(&mut next).unwrap();
            assert_eq!(next, text(year + 1), "{year}");
        }
        let mut next = String::new();
        Year::new("-0000").write_next(&mut next).unwrap();
        assert_eq!(next, "0001");
    }
}
