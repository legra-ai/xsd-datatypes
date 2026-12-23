//! The mathematical value of a number, whatever its datatype.
use crate::ExactNumber;

/// The exact mathematical value of an XSD number, without its value space.
///
/// Binary floating values keep the value that they were rounded to:
/// `"0.5"^^xsd:float` and `"0.5"^^xsd:decimal` have the same exact value, and
/// `"0.1"^^xsd:float` and `"0.1"^^xsd:decimal` do not. Positive and negative
/// zero are one value, and so are the NaN values of float and double.
///
/// Equal exact values are not equal XSD values: [`crate::XsdNumericValue`]
/// compares those, with decimal, float and double apart from each other.
#[derive(Clone, Debug, Eq, PartialEq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum XsdExactValue {
    /// `-INF` of float or double.
    NegativeInfinity,
    /// A finite number.
    Finite(ExactNumber),
    /// `INF` of float or double.
    PositiveInfinity,
    /// `NaN` of float or double.
    NaN,
}
impl From<f64> for XsdExactValue {
    /// A float has the same value as a double, so this is for both.
    fn from(value: f64) -> Self {
        match ExactNumber::try_from_f64(value) {
            Ok(number) => Self::Finite(number),
            Err(_) if value.is_nan() => Self::NaN,
            Err(_) if value.is_sign_negative() => Self::NegativeInfinity,
            Err(_) => Self::PositiveInfinity,
        }
    }
}
