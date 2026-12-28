//! Remove the factors of five of an integer, in a number of divisions that is logarithmic.
use num_bigint::BigUint;

/// A nonzero integer without factors of five, and how many it had.
pub(super) struct WithoutFives {
    pub(super) value: BigUint,
    pub(super) power: u64,
    /// The work: how often the whole number was tested for a factor.
    #[cfg(test)]
    tests: u32,
}

impl WithoutFives {
    /// The greatest power of five in a `u64`.
    const FIRST: (u64, u64) = (7_450_580_596_923_828_125, 27);

    pub(super) fn new(value: BigUint) -> Self {
        let mut result = Self {
            value,
            power: 0,
            #[cfg(test)]
            tests: 0,
        };
        let (factor, count) = Self::FIRST;
        // bounded: each factor is the square of the one before, up to the size of the value.
        let mut factors = Vec::new();
        let mut next = (BigUint::from(factor), count);
        while result.divide(&next.0, next.1) {
            let square = (&next.0 * &next.0, next.1 * 2);
            factors.push(std::mem::replace(&mut next, square));
        }
        while let Some((factor, count)) = factors.pop() {
            result.divide(&factor, count);
        }
        let five = BigUint::from(5u8);
        while result.divide(&five, 1) {}
        result
    }

    fn divide(&mut self, factor: &BigUint, count: u64) -> bool {
        #[cfg(test)]
        {
            self.tests += 1;
        }
        let divisible = &self.value % factor == BigUint::ZERO;
        if divisible {
            self.value /= factor;
            self.power += count;
        }
        divisible
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_power_of_five_is_found() {
        for power in (0..120).chain([1_727, 1_728, 1_729, 10_000]) {
            for rest in [1u32, 2, 7, 1_000_003] {
                let found = WithoutFives::new(BigUint::from(5u8).pow(power) * rest);
                assert_eq!((found.value, found.power), (rest.into(), power.into()));
            }
        }
    }

    /// The number of tests for the numbers of a kind with 1,000 and with 100,000 digits.
    fn work(number: impl Fn(u32) -> BigUint) -> [u32; 2] {
        [1_000, 100_000].map(|digits| WithoutFives::new(number(digits)).tests)
    }

    #[test]
    fn a_hundred_times_the_digits_need_a_few_more_divisions() {
        let power = |base: u8, power: u32| BigUint::from(base).pow(power);
        // Numbers without fives, whatever their length: one test for each first factor.
        assert_eq!(work(|digits| power(10, digits) / 9u8), [2, 2]);
        assert_eq!(work(|digits| power(2, digits * 10 / 3)), [2, 2]);
        // As many fives as fit: up and down the squares, and up to 26 single fives.
        for [short, long] in [
            work(|digits| power(10, digits - 1)),
            work(|digits| power(5, digits * 10 / 7)),
            work(|digits| power(10, digits / 2) * 314u32),
        ] {
            assert!(short <= 2 * 11 + 27, "{short}");
            assert!(long <= short + 2 * 7 + 26, "{short} {long}");
        }
    }
}
