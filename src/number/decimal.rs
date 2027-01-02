//! A finite decimal as a whole number and a count of fraction digits.
use super::ExactNumber;
use num_bigint::BigInt;

impl ExactNumber {
    /// The whole number `c` and the least count `n` of fraction digits for which the value
    /// is `c / 10^n`. `None` if the value has no finite decimal form, or if a power does not
    /// fit: the caller bounds the digits of the value.
    pub(crate) fn to_scaled(&self) -> Option<(BigInt, u32)> {
        if !self.is_finite_decimal() {
            return None;
        }
        let scale = self.power_two.min(self.power_five).min(0).checked_neg()?;
        let two = u32::try_from(self.power_two.checked_add(scale)?).ok()?;
        let five = u32::try_from(self.power_five.checked_add(scale)?).ok()?;
        // bounded: one value whose digits the caller has bounded.
        let coefficient = (&self.numerator << two) * BigInt::from(5u8).pow(five);
        Some((coefficient, u32::try_from(scale).ok()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decimal_is_its_whole_number_and_its_fraction_digits() {
        for (coefficient, exponent, expected) in [
            ("0", 0, (0, 0)),
            ("15", -1, (15, 1)),
            ("-1500", -3, (-15, 1)),
            ("25", -2, (25, 2)),
            ("8", -3, (8, 3)),
            ("12", 3, (12_000, 0)),
            ("-7", 0, (-7, 0)),
        ] {
            let number = ExactNumber::try_from_decimal(coefficient, exponent).unwrap();
            let expected = Some((BigInt::from(expected.0), expected.1));
            assert_eq!(number.to_scaled(), expected, "{coefficient}e{exponent}");
        }
        let third = ExactNumber::try_from_fraction("1", "3").unwrap();
        assert_eq!(third.to_scaled(), None);
        let huge = ExactNumber::try_from_decimal("1", i64::MAX).unwrap();
        assert_eq!(huge.to_scaled(), None);
        let tiny = ExactNumber::try_from_decimal("1", i64::MIN).unwrap();
        assert_eq!(tiny.to_scaled(), None);
    }
}
