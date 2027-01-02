//! The order of exact numbers, without expanding their powers unless they are close.
use super::ExactNumber;
use num_bigint::{BigInt, BigUint, Sign};
use std::cmp::Ordering;

impl ExactNumber {
    /// Powers of two and five that differ by more are not multiplied out. A lexical form of
    /// the greatest size stays well below it.
    const MAXIMUM_SPREAD: u64 = 1 << 24;

    /// Which number is less, exactly. Two numbers are `Equal` exactly when `==` says so.
    ///
    /// Every pair of numbers has an order; this gives it for all numbers that a lexical form
    /// can make, fractions included. `None` only for two numbers of about the same size whose
    /// powers of two, or of five, differ by more than 2^24 (16,777,216): those powers are
    /// not multiplied out.
    ///
    /// Numbers of clearly different sizes are decided from their sizes alone. For two of
    /// about the same size, the differences of their powers are multiplied out. Just below
    /// the limit that builds a power of two and a power of five of that size, which takes
    /// memory and time in proportion to it.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Option<Ordering> {
        if self == other {
            return Some(Ordering::Equal);
        }
        let signs = self.numerator.sign().cmp(&other.numerator.sign());
        if signs.is_ne() {
            return Some(signs);
        }
        let magnitudes = self.compare_magnitudes(other)?;
        Some(match self.numerator.sign() {
            Sign::Minus => magnitudes.reverse(),
            _ => magnitudes,
        })
    }
    fn compare_magnitudes(&self, other: &Self) -> Option<Ordering> {
        let ((low, high), (other_low, other_high)) = (self.log_range(), other.log_range());
        if high < other_low {
            return Some(Ordering::Less);
        }
        if other_high < low {
            return Some(Ordering::Greater);
        }
        let mut left = self.numerator.magnitude() * &other.denominator;
        let mut right = other.numerator.magnitude() * &self.denominator;
        let twos = (self.power_two, other.power_two);
        let fives = (self.power_five, other.power_five);
        for (base, (power, other)) in [(2_u8, twos), (5, fives)] {
            let spread = power.abs_diff(other);
            if spread > Self::MAXIMUM_SPREAD {
                return None;
            }
            let factor = BigUint::from(base).pow(u32::try_from(spread).ok()?);
            if power > other {
                left *= factor;
            } else {
                right *= factor;
            }
        }
        Some(left.cmp(&right))
    }
    /// The binary logarithm of the magnitude is in this range, both ends included.
    fn log_range(&self) -> (i128, i128) {
        /// The binary logarithm of five, rounded down.
        const FIVE: i128 = 2_321_928_094_887_362_347;
        const SCALE: i128 = 1_000_000_000_000_000_000;
        let bits = |number: &BigUint| i128::from(number.bits());
        let known =
            i128::from(self.power_two) + bits(self.numerator.magnitude()) - bits(&self.denominator);
        let fives = i128::from(self.power_five);
        let (a, b) = (fives * FIVE, fives * (FIVE + 1));
        // The bits of a number are its logarithm rounded down, and one.
        (
            known - 1 + a.min(b).div_euclid(SCALE),
            known + 1 + a.max(b).div_euclid(SCALE) + 1,
        )
    }
    /// The decimal digits of a finite decimal and its power of ten, for the parser of
    /// floating point numbers, which rounds correctly.
    fn scientific(&self) -> Option<String> {
        let exponent = self.power_two.min(self.power_five);
        let mut digits: BigInt = self.numerator.clone();
        for (base, power) in [(2_u8, self.power_two), (5, self.power_five)] {
            let spread = power.abs_diff(exponent);
            if !self.is_finite_decimal() || spread > Self::MAXIMUM_SPREAD {
                return None;
            }
            digits *= BigInt::from(base).pow(u32::try_from(spread).ok()?);
        }
        Some(format!("{digits}e{exponent}"))
    }
    /// The nearest binary32 number.
    pub(crate) fn to_f32(&self) -> Option<f32> {
        self.scientific()?.parse().ok()
    }
    /// The nearest binary64 number.
    pub(crate) fn to_f64(&self) -> Option<f64> {
        self.scientific()?.parse().ok()
    }
}
