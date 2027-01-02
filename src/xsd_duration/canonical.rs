//! The canonical form of a duration, from its months and its seconds.
use super::{XsdDurationDatatype, XsdDurationValue};
use crate::canonical::{CanonicalForm, Repeated};
use num_bigint::{BigUint, Sign};
use std::{borrow::Cow, fmt};

impl CanonicalForm for XsdDurationValue {
    fn original(&self) -> &str {
        &self.lexical
    }
    fn write_form<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        let months = self.months.magnitude();
        let seconds = Seconds::new(self);
        let zero = BigUint::ZERO;
        let negative = self.months.sign() == Sign::Minus || seconds.negative;
        if negative {
            out.write_char('-')?;
        }
        out.write_char('P')?;
        let no_seconds = seconds.whole == zero && seconds.fraction.is_empty();
        // `yearMonthDurationCanonicalMap` writes the months also if there are none.
        let only_months = self.datatype == XsdDurationDatatype::YearMonthDuration;
        if *months != zero || only_months {
            let (years, months) = (months / 12u8, months % 12u8);
            if years != zero {
                write!(out, "{years}Y")?;
            }
            if months != zero || years == zero {
                write!(out, "{months}M")?;
            }
            if no_seconds {
                return Ok(());
            }
        }
        seconds.write(out)
    }
}

/// The size of the seconds of a duration: a whole number and the digits of a fraction.
struct Seconds {
    negative: bool,
    whole: BigUint,
    /// Digits after the point, without zeros at the end.
    fraction: String,
    /// Zeros between the point and the digits.
    zeros: usize,
}
impl Seconds {
    fn new(value: &XsdDurationValue) -> Self {
        // bounded: the numbers of one duration, whose text has at most
        // `XSD_DURATION_MAX_DIGITS` digits.
        let (coefficient, scale) = value
            .seconds
            .to_scaled()
            .expect("the seconds of a duration are a decimal of bounded digits");
        let power = BigUint::from(10u8).pow(scale);
        let magnitude = coefficient.magnitude();
        let rest = magnitude % &power;
        let fraction = if rest == BigUint::ZERO {
            String::new()
        } else {
            rest.to_string()
        };
        Self {
            negative: coefficient.sign() == Sign::Minus,
            whole: magnitude / power,
            zeros: (scale as usize).saturating_sub(fraction.len()),
            fraction,
        }
    }

    /// `duDayTimeCanonicalFragmentMap` of XSD 1.1.
    fn write<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        let zero = BigUint::ZERO;
        let (days, rest) = (&self.whole / 86_400u32, &self.whole % 86_400u32);
        let (hours, rest) = (&rest / 3_600u32, rest % 3_600u32);
        let (minutes, seconds) = (&rest / 60u8, rest % 60u8);
        if days != zero {
            write!(out, "{days}D")?;
        }
        let has_seconds = seconds != zero || !self.fraction.is_empty();
        if days != zero && hours == zero && minutes == zero && !has_seconds {
            return Ok(());
        }
        out.write_char('T')?;
        if hours != zero {
            write!(out, "{hours}H")?;
        }
        if minutes != zero {
            write!(out, "{minutes}M")?;
        }
        // The zero duration is `PT0S`.
        if !has_seconds && (hours != zero || minutes != zero) {
            return Ok(());
        }
        write!(out, "{seconds}")?;
        if !self.fraction.is_empty() {
            out.write_char('.')?;
            Repeated('0', self.zeros).write(out)?;
            out.write_str(&self.fraction)?;
        }
        out.write_char('S')
    }
}

impl XsdDurationValue {
    /// The canonical form, as `durationCanonicalMap` of XSD 1.1 (appendix E.2) has it.
    ///
    /// The months are written as years and months below twelve, and the seconds as days,
    /// hours below 24, minutes below 60 and seconds below 60: `P14M` is `P1Y2M`, `PT36H` is
    /// `P1DT12H` and `PT60S` is `PT1M`. A part that is zero is left out. The seconds have no
    /// zeros at the end of their fraction and at least one digit before the point: `PT.50S`
    /// is `PT0.5S`, and `PT1.S` is `PT1S`.
    ///
    /// Months and seconds stay apart, as they do in the value. Days are never carried into
    /// months, and months never into days: `P1M31D` and `P45D` stay as they are.
    ///
    /// A negative duration has one `-`, in front of `P`. The zero duration has no sign, so
    /// `-PT0S` is `PT0S`. It is `PT0S` for `xsd:duration` and `xsd:dayTimeDuration`, also
    /// if it was written `P0M`, and `P0M` for `xsd:yearMonthDuration`, which has no seconds
    /// to write. So the form depends on the datatype of the value, and it is not a key for
    /// equality: the zero values of the three datatypes are equal.
    ///
    /// This borrows the original text if that is the canonical form already, and allocates
    /// one text otherwise. The original text of the value does not change.
    ///
    /// The form can have a few more digits than the original text, as `PT0.5S` has one more
    /// than `PT.5S`. So the form of a text at [`crate::XSD_DURATION_MAX_DIGITS`] can be
    /// above that limit of [`XsdDurationDatatype::parse_lexical`].
    #[must_use]
    pub fn canonical_lexical(&self) -> Cow<'_, str> {
        self.borrowed_or_written()
    }

    /// Write the canonical form of [`Self::canonical_lexical`].
    ///
    /// This allocates the numbers of this one value, which have at most
    /// [`crate::XSD_DURATION_MAX_DIGITS`] digits together.
    ///
    /// # Errors
    /// Only the error of the writer.
    pub fn write_canonical(&self, out: &mut impl fmt::Write) -> fmt::Result {
        self.write_form(out)
    }
}
