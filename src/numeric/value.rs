//! Checked numeric primitive identities, separate from mathematical equality.
use crate::{ExactNumber, ExactNumberError, XsdExactValue, XsdNumericDatatype};

#[derive(Clone, Debug, Eq, PartialEq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub(super) enum NumericWire {
    Decimal(ExactNumber),
    Float(u32),
    Double(u64),
}

/// A decimal, float or double XSD value identity, including non-finite floats.
///
/// Equality and hashing mean datatype value identity, not IEEE arithmetic
/// equality or facet comparison. Each floating space has one NaN identity:
/// payload, sign and signaling bits do not denote separate XML Schema values.
/// Signed zeros and the three value spaces remain distinct. This does not parse
/// literals, implement facets, or enable datatype rules or complete presets.
#[derive(Clone, Debug, Eq, PartialEq, Hash, serde::Deserialize)]
#[serde(try_from = "NumericWire")]
pub struct XsdNumericValue(pub(super) NumericWire);

impl XsdNumericValue {
    // XML Schema has a single NaN value in each floating space. Use fixed
    // canonical quiet-NaN encodings, independent of the host's NAN constants.
    const FLOAT_NAN: u32 = 0x7fc00000;
    const DOUBLE_NAN: u64 = 0x7ff8000000000000;

    /// Construct a decimal-space value coefficient × 10^exponent.
    ///
    /// # Errors
    /// Rejects invalid ASCII integer coefficients and normalized exponent overflow.
    pub fn try_from_decimal(coefficient: &str, exponent: i64) -> Result<Self, ExactNumberError> {
        ExactNumber::try_from_decimal(coefficient, exponent).map(Self::from_finite_decimal)
    }

    /// The caller made the number from a coefficient and a power of ten.
    pub(super) fn from_finite_decimal(value: ExactNumber) -> Self {
        Self(NumericWire::Decimal(value))
    }

    /// Construct a float-space identity, canonicalizing all NaN encodings.
    pub fn from_float(value: f32) -> Self {
        Self(NumericWire::Float(if value.is_nan() {
            Self::FLOAT_NAN
        } else {
            value.to_bits()
        }))
    }

    /// Construct a double-space identity, canonicalizing all NaN encodings.
    pub fn from_double(value: f64) -> Self {
        Self(NumericWire::Double(if value.is_nan() {
            Self::DOUBLE_NAN
        } else {
            value.to_bits()
        }))
    }

    /// Whether this value is finite in its selected primitive numeric space.
    pub fn is_finite(&self) -> bool {
        match &self.0 {
            NumericWire::Decimal(_) => true,
            NumericWire::Float(bits) => f32::from_bits(*bits).is_finite(),
            NumericWire::Double(bits) => f64::from_bits(*bits).is_finite(),
        }
    }

    /// The mathematical value, which numbers of different value spaces can share.
    #[must_use]
    pub fn to_exact(&self) -> XsdExactValue {
        match &self.0 {
            NumericWire::Decimal(value) => XsdExactValue::Finite(value.clone()),
            NumericWire::Float(bits) => f64::from(f32::from_bits(*bits)).into(),
            NumericWire::Double(bits) => f64::from_bits(*bits).into(),
        }
    }

    /// Test membership in a selected datatype's value space, without coercion.
    ///
    /// Decimal values belong to integer exactly when integral.
    /// Float and double values belong only to their own selected
    /// space, even for equal magnitudes, zeros, infinities or NaN. This query
    /// evaluates interpreted values, not literal lexical validity.
    pub fn is_member_of(&self, datatype: XsdNumericDatatype) -> bool {
        match (&self.0, datatype) {
            (NumericWire::Decimal(value), datatype) if datatype.is_integer_datatype() => {
                datatype.contains_integer(value)
            }
            (NumericWire::Decimal(_), XsdNumericDatatype::Decimal)
            | (NumericWire::Float(_), XsdNumericDatatype::Float)
            | (NumericWire::Double(_), XsdNumericDatatype::Double) => true,
            _ => false,
        }
    }
}

impl TryFrom<NumericWire> for XsdNumericValue {
    type Error = &'static str;

    fn try_from(value: NumericWire) -> Result<Self, Self::Error> {
        let valid = match &value {
            NumericWire::Decimal(value) => value.is_finite_decimal(),
            NumericWire::Float(bits) => !f32::from_bits(*bits).is_nan() || *bits == Self::FLOAT_NAN,
            NumericWire::Double(bits) => {
                !f64::from_bits(*bits).is_nan() || *bits == Self::DOUBLE_NAN
            }
        };
        if !valid {
            return Err("expected decimal or canonical floating value identity");
        }
        Ok(Self(value))
    }
}

impl serde::Serialize for XsdNumericValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}
