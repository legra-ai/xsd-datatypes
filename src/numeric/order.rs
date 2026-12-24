use super::value::{NumericWire, XsdNumericValue};
use std::cmp::Ordering;

impl XsdNumericValue {
    /// Which number is less, as `<` and `=` of SPARQL and XPath 3.1 have it.
    ///
    /// Numbers of one value space are compared exactly. Otherwise a decimal becomes the
    /// nearest float or double, and a float becomes a double. So `0.1` equals
    /// `"0.1"^^xsd:float`, although their exact values differ, and both zeros are equal.
    ///
    /// `None` if one of them is `NaN`. A decimal that was not read from a lexical form, but
    /// made with enormous powers of two and five that nearly cancel, has no answer either.
    ///
    /// This is not the identity that `==` tests.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Option<Ordering> {
        use NumericWire::{Decimal, Double, Float};
        match (&self.0, &other.0) {
            (Decimal(a), Decimal(b)) => a.compare(b),
            (Double(_), _) | (_, Double(_)) => self.as_double()?.partial_cmp(&other.as_double()?),
            (Float(_), _) | (_, Float(_)) => self.as_float()?.partial_cmp(&other.as_float()?),
        }
    }
    fn as_double(&self) -> Option<f64> {
        match &self.0 {
            NumericWire::Decimal(value) => value.to_f64(),
            NumericWire::Float(bits) => Some(f32::from_bits(*bits).into()),
            NumericWire::Double(bits) => Some(f64::from_bits(*bits)),
        }
    }
    fn as_float(&self) -> Option<f32> {
        match &self.0 {
            NumericWire::Decimal(value) => value.to_f32(),
            NumericWire::Float(bits) => Some(f32::from_bits(*bits)),
            NumericWire::Double(_) => None,
        }
    }
}
