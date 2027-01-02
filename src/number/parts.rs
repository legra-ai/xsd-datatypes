//! The four parts that an exact number is held in.
use super::ExactNumber;
use num_bigint::{BigInt, BigUint};

impl ExactNumber {
    /// The numerator, which has the sign of the number. It has no factor of two or five
    /// and no factor in common with the denominator. That of zero is zero.
    ///
    /// The number is `numerator / denominator × 2^power_two × 5^power_five`. These four
    /// parts are the same for equal numbers.
    #[must_use]
    pub const fn numerator(&self) -> &BigInt {
        &self.numerator
    }

    /// The denominator, which is positive and has no factor of two or five. It is one
    /// exactly when the number has a finite decimal expansion.
    #[must_use]
    pub const fn denominator(&self) -> &BigUint {
        &self.denominator
    }

    /// The power of two, negative for a two in the denominator. It is not multiplied out,
    /// so it can be far larger than any number that fits in memory. That of zero is zero.
    #[must_use]
    pub const fn power_two(&self) -> i64 {
        self.power_two
    }

    /// The power of five, negative for a five in the denominator. It is not multiplied
    /// out either. That of zero is zero.
    #[must_use]
    pub const fn power_five(&self) -> i64 {
        self.power_five
    }
}
