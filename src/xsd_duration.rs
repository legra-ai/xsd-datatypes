//! Exact raw XSD duration lexical mappings, without calendar arithmetic.
//!
//! Membership follows the defining productions of XSD 1.1 §3.3.6.2.
use crate::{ExactNumber, number::Digits};
use num_bigint::BigInt;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::cmp::Ordering;
use std::fmt;
mod canonical;
use std::hash::{Hash, Hasher};

/// Maximum original UTF-8 bytes per duration literal.
pub const XSD_DURATION_MAX_BYTES: usize = 1_048_576;
/// Maximum total ASCII numeric digits per duration literal.
pub const XSD_DURATION_MAX_DIGITS: usize = 4_096;

/// A lexical refusal or an explicit per-literal resource refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum XsdDurationError {
    /// The raw input does not belong to the selected lexical space.
    InvalidLexical,
    /// Original input exceeds [`XSD_DURATION_MAX_BYTES`].
    InputTooLarge,
    /// Numeric digits exceed [`XSD_DURATION_MAX_DIGITS`].
    NumericLimit,
}
impl fmt::Display for XsdDurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidLexical => "invalid XSD duration lexical form",
            Self::InputTooLarge => "XSD duration input byte limit exceeded",
            Self::NumericLimit => "XSD duration numeric digit limit exceeded",
        })
    }
}
impl std::error::Error for XsdDurationError {}

/// XSD duration selectors with checked full-IRI text and binary transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum XsdDurationDatatype {
    /// General months and seconds duration.
    Duration,
    /// Year and month components only.
    YearMonthDuration,
    /// Day, hour, minute and second components only.
    DayTimeDuration,
}
impl XsdDurationDatatype {
    /// All supported duration selectors.
    pub const ALL: [Self; 3] = [
        Self::Duration,
        Self::YearMonthDuration,
        Self::DayTimeDuration,
    ];
    /// Exact datatype IRI used in checked transport.
    pub const fn iri(self) -> &'static str {
        match self {
            Self::Duration => "http://www.w3.org/2001/XMLSchema#duration",
            Self::YearMonthDuration => "http://www.w3.org/2001/XMLSchema#yearMonthDuration",
            Self::DayTimeDuration => "http://www.w3.org/2001/XMLSchema#dayTimeDuration",
        }
    }
    /// Interpret raw input using the defining XSD 1.1 productions.
    ///
    /// `PT.5S` and `PT1.S` follow those productions, despite the conflicting
    /// later regex; no schema pre-lexical whitespace processing occurs.
    ///
    /// # Errors
    /// Returns lexical nonmembership or a distinct byte/numeric resource error.
    pub fn parse_lexical(self, lexical: &str) -> Result<XsdDurationValue, XsdDurationError> {
        if lexical.len() > XSD_DURATION_MAX_BYTES {
            return Err(XsdDurationError::InputTooLarge);
        }
        if lexical.bytes().filter(u8::is_ascii_digit).count() > XSD_DURATION_MAX_DIGITS {
            return Err(XsdDurationError::NumericLimit);
        }
        let (months, seconds) = self.parts(lexical)?.value()?;
        Ok(XsdDurationValue {
            datatype: self,
            lexical: lexical.to_owned(),
            months,
            seconds,
        })
    }
    /// Whether a text is in the lexical space, without its value.
    ///
    /// This builds no number and allocates nothing, so a number may have any length. Use it
    /// where only validity matters. The limits of [`Self::parse_lexical`] do not apply: for
    /// a longer valid text, that returns [`XsdDurationError::InputTooLarge`] or
    /// [`XsdDurationError::NumericLimit`].
    ///
    /// # Errors
    /// Returns [`XsdDurationError::InvalidLexical`] for every other text.
    pub fn check_lexical(self, lexical: &str) -> Result<(), XsdDurationError> {
        self.parts(lexical).map(|_| ())
    }
    fn parts(self, lexical: &str) -> Result<Parts<'_>, XsdDurationError> {
        let parts = Parts::parse(lexical)?;
        if (self == Self::YearMonthDuration && parts.values[2..].iter().any(Option::is_some))
            || (self == Self::DayTimeDuration && parts.values[..2].iter().any(Option::is_some))
        {
            return Err(XsdDurationError::InvalidLexical);
        }
        Ok(parts)
    }
}
impl Serialize for XsdDurationDatatype {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.iri())
    }
}
impl<'de> Deserialize<'de> for XsdDurationDatatype {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let iri = String::deserialize(deserializer)?;
        Self::ALL
            .into_iter()
            .find(|kind| kind.iri() == iri)
            .ok_or_else(|| serde::de::Error::custom("unknown XSD duration datatype IRI"))
    }
}

/// A shared duration value retaining selector and original lexical spelling.
///
/// Equality/hash compare only months and exact seconds, including across
/// derived datatypes. They do not change RDF literal term identity.
#[derive(Debug, Clone)]
pub struct XsdDurationValue {
    datatype: XsdDurationDatatype,
    lexical: String,
    months: BigInt,
    seconds: ExactNumber,
}
impl XsdDurationValue {
    /// Original lexical spelling.
    pub fn lexical(&self) -> &str {
        &self.lexical
    }
    /// Selected datatype, independently of value equality.
    pub const fn datatype(&self) -> XsdDurationDatatype {
        self.datatype
    }
    /// Exact signed month component; no conversion to days occurs.
    pub fn months(&self) -> &BigInt {
        &self.months
    }
    /// Exact signed decimal second component.
    pub fn seconds(&self) -> &ExactNumber {
        &self.seconds
    }
}
impl XsdDurationValue {
    /// Which duration is shorter, or `None` if that is not certain.
    ///
    /// Months have no fixed length in days, so there is an answer only if the months and
    /// the seconds do not disagree: `P1M` is shorter than `P1M1D`, and nothing is said about
    /// `P1M` and `P30D`. Two values of `xsd:dayTimeDuration`, or two of
    /// `xsd:yearMonthDuration`, always have one.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Option<Ordering> {
        let months = self.months.cmp(&other.months);
        let seconds = self.seconds.compare(&other.seconds)?;
        match (months, seconds) {
            (Ordering::Equal, order) | (order, Ordering::Equal) => Some(order),
            (months, seconds) => (months == seconds).then_some(months),
        }
    }
}
impl PartialEq for XsdDurationValue {
    fn eq(&self, other: &Self) -> bool {
        self.months == other.months && self.seconds == other.seconds
    }
}
impl Eq for XsdDurationValue {}
impl Hash for XsdDurationValue {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.months.hash(state);
        self.seconds.hash(state);
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire {
    datatype: XsdDurationDatatype,
    lexical: String,
}
impl Serialize for XsdDurationValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // bounded: one byte-capped lexical value, not a graph relation.
        Wire {
            datatype: self.datatype,
            lexical: self.lexical.clone(),
        }
        .serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for XsdDurationValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = Wire::deserialize(deserializer)?;
        wire.datatype
            .parse_lexical(&wire.lexical)
            .map_err(serde::de::Error::custom)
    }
}

struct Parts<'a> {
    negative: bool,
    values: [Option<&'a str>; 6],
}
impl<'a> Parts<'a> {
    fn parse(input: &'a str) -> Result<Self, XsdDurationError> {
        let negative = input.starts_with('-');
        let mut rest = input
            .strip_prefix('-')
            .unwrap_or(input)
            .strip_prefix('P')
            .ok_or(XsdDurationError::InvalidLexical)?;
        let mut result = Self {
            negative,
            values: [None; 6],
        };
        let mut time = false;
        let mut previous = None;
        let mut time_count = 0;
        while !rest.is_empty() {
            if let Some(after) = rest.strip_prefix('T') {
                if time || after.is_empty() {
                    return Err(XsdDurationError::InvalidLexical);
                }
                time = true;
                rest = after;
                continue;
            }
            let end = rest
                .find(|c: char| !c.is_ascii_digit() && c != '.')
                .ok_or(XsdDurationError::InvalidLexical)?;
            let numeral = &rest[..end];
            let unit = rest.as_bytes()[end];
            let index = match (time, unit) {
                (false, b'Y') => 0,
                (false, b'M') => 1,
                (false, b'D') => 2,
                (true, b'H') => 3,
                (true, b'M') => 4,
                (true, b'S') => 5,
                _ => return Err(XsdDurationError::InvalidLexical),
            };
            if previous.is_some_and(|prior| index <= prior) || !Self::numeral(numeral, index == 5) {
                return Err(XsdDurationError::InvalidLexical);
            }
            result.values[index] = Some(numeral);
            previous = Some(index);
            time_count += usize::from(time);
            rest = &rest[end + 1..];
        }
        if previous.is_none() || (time && time_count == 0) {
            return Err(XsdDurationError::InvalidLexical);
        }
        Ok(result)
    }
    fn numeral(text: &str, decimal: bool) -> bool {
        if text.is_empty() {
            return false;
        }
        if let Some((whole, fraction)) = text.split_once('.') {
            decimal
                && (!whole.is_empty() || !fraction.is_empty())
                && whole.bytes().all(|b| b.is_ascii_digit())
                && fraction.bytes().all(|b| b.is_ascii_digit())
        } else {
            text.bytes().all(|b| b.is_ascii_digit())
        }
    }
    fn integer(text: &str) -> BigInt {
        Digits::try_new(text)
            .expect("validated nonempty ASCII digits")
            .to_integer()
    }
    fn component(&self, index: usize) -> BigInt {
        self.values[index]
            .map(Self::integer)
            .unwrap_or_else(|| BigInt::from(0))
    }
    fn value(&self) -> Result<(BigInt, ExactNumber), XsdDurationError> {
        let mut months: BigInt = self.component(0) * 12 + self.component(1);
        let mut seconds: BigInt =
            self.component(2) * 86_400 + self.component(3) * 3_600 + self.component(4) * 60;
        let raw = self.values[5].unwrap_or("0");
        let (whole, fraction) = raw.split_once('.').unwrap_or((raw, ""));
        if !whole.is_empty() {
            seconds += Self::integer(whole);
        }
        if !fraction.is_empty() {
            // bounded: at most total input digits plus six carry digits; the digit limit
            // keeps the power small.
            seconds *= BigInt::from(10).pow(fraction.len() as u32);
            seconds += Self::integer(fraction);
        }
        if self.negative {
            months = -months;
            seconds = -seconds;
        }
        let seconds = ExactNumber::from_coefficient(seconds, -(fraction.len() as i64))
            .map_err(|_| XsdDurationError::NumericLimit)?;
        Ok((months, seconds))
    }
}
