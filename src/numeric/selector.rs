//! Explicit standard numeric selectors, independent of RDF/OWL policy.
use super::text::NumberText;
use crate::{ExactNumber, NumericLexicalError};
use num_bigint::Sign;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, Visitor},
};
use std::fmt;

/// One of sixteen supported XSD numeric datatypes, transported as its full IRI.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum XsdNumericDatatype {
    /// XML Schema decimal.
    Decimal,
    /// XML Schema integer, a subset of decimal.
    Integer,
    /// XML Schema binary32 float, including signed zeros, infinities and NaN.
    Float,
    /// XML Schema binary64 double, including signed zeros, infinities and NaN.
    Double,
    /// XML Schema nonPositiveInteger.
    NonPositiveInteger,
    /// XML Schema negativeInteger.
    NegativeInteger,
    /// XML Schema long.
    Long,
    /// XML Schema int.
    Int,
    /// XML Schema short.
    Short,
    /// XML Schema byte.
    Byte,
    /// XML Schema nonNegativeInteger.
    NonNegativeInteger,
    /// XML Schema unsignedLong.
    UnsignedLong,
    /// XML Schema unsignedInt.
    UnsignedInt,
    /// XML Schema unsignedShort.
    UnsignedShort,
    /// XML Schema unsignedByte.
    UnsignedByte,
    /// XML Schema positiveInteger.
    PositiveInteger,
}

impl XsdNumericDatatype {
    /// All sixteen supported selectors; OWL real/rational are outside this catalog.
    pub const ALL: [Self; 16] = [
        Self::Decimal,
        Self::Integer,
        Self::Float,
        Self::Double,
        Self::NonPositiveInteger,
        Self::NegativeInteger,
        Self::Long,
        Self::Int,
        Self::Short,
        Self::Byte,
        Self::NonNegativeInteger,
        Self::UnsignedLong,
        Self::UnsignedInt,
        Self::UnsignedShort,
        Self::UnsignedByte,
        Self::PositiveInteger,
    ];
    /// Exact, case-sensitive datatype IRI, suitable for constant metadata.
    pub const fn iri(self) -> &'static str {
        match self {
            Self::NonPositiveInteger => "http://www.w3.org/2001/XMLSchema#nonPositiveInteger",
            Self::NegativeInteger => "http://www.w3.org/2001/XMLSchema#negativeInteger",
            Self::Long => "http://www.w3.org/2001/XMLSchema#long",
            Self::Int => "http://www.w3.org/2001/XMLSchema#int",
            Self::Short => "http://www.w3.org/2001/XMLSchema#short",
            Self::Byte => "http://www.w3.org/2001/XMLSchema#byte",
            Self::NonNegativeInteger => "http://www.w3.org/2001/XMLSchema#nonNegativeInteger",
            Self::UnsignedLong => "http://www.w3.org/2001/XMLSchema#unsignedLong",
            Self::UnsignedInt => "http://www.w3.org/2001/XMLSchema#unsignedInt",
            Self::UnsignedShort => "http://www.w3.org/2001/XMLSchema#unsignedShort",
            Self::UnsignedByte => "http://www.w3.org/2001/XMLSchema#unsignedByte",
            Self::PositiveInteger => "http://www.w3.org/2001/XMLSchema#positiveInteger",
            Self::Decimal => "http://www.w3.org/2001/XMLSchema#decimal",
            Self::Integer => "http://www.w3.org/2001/XMLSchema#integer",
            Self::Float => "http://www.w3.org/2001/XMLSchema#float",
            Self::Double => "http://www.w3.org/2001/XMLSchema#double",
        }
    }
    /// Select a numeric datatype by its exact full IRI.
    /// # Errors
    /// Returns an unsupported-selection error for every other IRI.
    pub fn try_from_iri(iri: &str) -> Result<Self, NumericLexicalError> {
        Self::ALL
            .into_iter()
            .find(|d| d.iri() == iri)
            .ok_or(NumericLexicalError::UnsupportedDatatype)
    }
}
impl Serialize for XsdNumericDatatype {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.iri())
    }
}
impl<'de> Deserialize<'de> for XsdNumericDatatype {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Selected;
        impl Visitor<'_> for Selected {
            type Value = XsdNumericDatatype;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("one supported full XSD numeric datatype IRI")
            }
            fn visit_str<E: de::Error>(self, text: &str) -> Result<Self::Value, E> {
                XsdNumericDatatype::try_from_iri(text).map_err(E::custom)
            }
        }
        deserializer.deserialize_str(Selected)
    }
}

impl XsdNumericDatatype {
    pub(super) fn is_integer_datatype(self) -> bool {
        !matches!(self, Self::Decimal | Self::Float | Self::Double)
    }

    pub(super) fn contains_integer(self, value: &ExactNumber) -> bool {
        let Some(sign) = value.integer_sign() else {
            return false;
        };
        match self {
            Self::Integer => true,
            Self::NonPositiveInteger => sign != Sign::Plus,
            Self::NegativeInteger => sign == Sign::Minus,
            Self::NonNegativeInteger => sign != Sign::Minus,
            Self::PositiveInteger => sign == Sign::Plus,
            _ => self.integer_bounds().is_some_and(|(min, max)| {
                value
                    .range_integer()
                    .is_some_and(|integer| (min..=max).contains(&integer))
            }),
        }
    }

    /// [`Self::contains_integer`] for the text of a number, from its sign and its length.
    pub(super) fn admits(self, text: &NumberText) -> bool {
        match self {
            Self::NonPositiveInteger => text.negative || text.is_zero(),
            Self::NegativeInteger => text.negative && !text.is_zero(),
            Self::NonNegativeInteger => !text.negative || text.is_zero(),
            Self::PositiveInteger => !text.negative && !text.is_zero(),
            _ => self.integer_bounds().is_none_or(|(min, max)| {
                text.short()
                    .is_some_and(|integer| (min..=max).contains(&integer))
            }),
        }
    }

    fn integer_bounds(self) -> Option<(i128, i128)> {
        Some(match self {
            Self::Long => (i128::from(i64::MIN), i128::from(i64::MAX)),
            Self::Int => (i128::from(i32::MIN), i128::from(i32::MAX)),
            Self::Short => (i128::from(i16::MIN), i128::from(i16::MAX)),
            Self::Byte => (i128::from(i8::MIN), i128::from(i8::MAX)),
            Self::UnsignedLong => (0, i128::from(u64::MAX)),
            Self::UnsignedInt => (0, i128::from(u32::MAX)),
            Self::UnsignedShort => (0, i128::from(u16::MAX)),
            Self::UnsignedByte => (0, i128::from(u8::MAX)),
            _ => return None,
        })
    }
}
