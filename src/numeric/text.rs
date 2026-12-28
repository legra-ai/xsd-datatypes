//! What one pass over the text of a decimal or integer tells, without its value.
use crate::{ExactNumber, NumericLexicalError, XsdNumericValue};

/// A valid text of a decimal or integer.
pub(super) struct NumberText {
    pub(super) negative: bool,
    /// The number of digits after the point, if there is one.
    fraction: Option<usize>,
    /// The number of digits from the first that is not zero.
    significant: usize,
    /// The number that all digits make without the point, if it is short.
    magnitude: i128,
}

impl NumberText {
    /// The digits of the greatest bound of a datatype, that of `xsd:unsignedLong`.
    const SHORT: usize = 20;

    /// `None` if this is not a sign, digits and, if allowed, one point.
    pub(super) fn scan(bytes: impl Iterator<Item = u8>, point: bool) -> Option<Self> {
        let mut text = Self {
            negative: false,
            fraction: None,
            significant: 0,
            magnitude: 0,
        };
        let mut digits = 0usize;
        for (index, byte) in bytes.enumerate() {
            match byte {
                b'0'..=b'9' => {
                    digits += 1;
                    if text.significant > 0 || byte != b'0' {
                        text.significant += 1;
                    }
                    if text.significant <= Self::SHORT {
                        text.magnitude = text.magnitude * 10 + i128::from(byte - b'0');
                    }
                    if let Some(fraction) = &mut text.fraction {
                        *fraction += 1;
                    }
                }
                b'+' | b'-' if index == 0 => text.negative = byte == b'-',
                b'.' if point && text.fraction.is_none() => text.fraction = Some(0),
                _ => return None,
            }
        }
        (digits > 0).then_some(text)
    }

    pub(super) fn is_zero(&self) -> bool {
        self.significant == 0
    }

    /// The number that all digits make without the point, or `None` if it is long.
    pub(super) fn short(&self) -> Option<i128> {
        let magnitude = (self.significant <= Self::SHORT).then_some(self.magnitude)?;
        Some(if self.negative { -magnitude } else { magnitude })
    }

    /// The value of the text that was scanned.
    pub(super) fn to_value(&self, lexical: &str) -> Result<XsdNumericValue, NumericLexicalError> {
        let scale = i64::try_from(self.fraction.unwrap_or(0))
            .map_err(|_| NumericLexicalError::RepresentationOverflow)?;
        let value = match (self.short(), self.fraction) {
            (Some(coefficient), _) => ExactNumber::from_coefficient(coefficient.into(), -scale),
            (None, None) => ExactNumber::try_from_integer(lexical),
            // bounded: one caller-supplied lexical value; no graph data is retained.
            (None, Some(_)) => ExactNumber::try_from_decimal(&lexical.replace('.', ""), -scale),
        };
        value
            .map(XsdNumericValue::from_finite_decimal)
            .map_err(|_| NumericLexicalError::RepresentationOverflow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scan_reads_every_byte_once() {
        for length in [10_000, 100_000, 1_000_000] {
            for text in ["9".repeat(length), format!("-0.{}", "0".repeat(length - 3))] {
                let mut steps = 0;
                let bytes = text.bytes().inspect(|_| steps += 1);
                assert!(NumberText::scan(bytes, true).is_some());
                assert_eq!(steps, length);
            }
        }
    }
}
