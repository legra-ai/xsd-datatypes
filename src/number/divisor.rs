//! The greatest common divisor of two numbers, in less than quadratic time.
//!
//! Euclid's algorithm replaces the larger number by the rest of a division, again and again.
//! Each of these steps works on the whole length, and there are about two for each digit, so
//! the time is quadratic. Lehmer (1938) saw that the first digits of both numbers decide
//! most quotients. Schönhage (1971) made that recursive, which is called the half-gcd: the
//! upper half of the digits gives the steps that make the numbers a quarter shorter, and
//! these steps are then done at once, as one product with a matrix. N. Möller describes
//! it in "On Schönhage's algorithm and subquadratic integer gcd computation", Mathematics of
//! Computation 77 (2008). The code here is simpler: it does not avoid steps that go too far,
//! but corrects the sign and the order after them.
//!
//! Why the common divisor stays the same: a step subtracts a multiple of one number from the
//! other, swaps the two, or changes a sign. Each can be undone by a step of the same kind,
//! so whatever divides both numbers before also divides both after, and the reverse. That
//! holds for every multiple, also for one that is not the true quotient. The digits that are
//! left out can therefore make a step less useful, but never wrong.
use num_bigint::{BigInt, BigUint, Sign};

/// Two numbers of which the common divisor is wanted.
pub(super) struct Pair {
    larger: BigUint,
    smaller: BigUint,
}

impl Pair {
    /// Up to this many bits, about 900 digits, Euclid's algorithm is faster.
    const SHORT: u64 = 3_000;

    pub(super) fn new(left: BigUint, right: BigUint) -> Self {
        let (larger, smaller) = if left < right {
            (right, left)
        } else {
            (left, right)
        };
        Self { larger, smaller }
    }

    /// The greatest number that divides both. If one of them is zero, that is the other.
    pub(super) fn common_divisor(self) -> BigUint {
        self.common_divisor_with(&mut Work::default())
    }

    fn common_divisor_with(mut self, work: &mut Work) -> BigUint {
        while self.smaller != BigUint::ZERO {
            if self.smaller.bits() > Self::SHORT {
                // The upper half shortens the pair by a quarter, if both are about as long.
                let half = self.larger.bits() / 2;
                let mut steps = Steps::halving(self.without_lower(half), work);
                self = steps.apply(&self, work);
                if self.smaller == BigUint::ZERO {
                    break;
                }
            }
            work.add(self.larger.bits());
            let rest = &self.larger % &self.smaller;
            self.larger = std::mem::replace(&mut self.smaller, rest);
        }
        self.larger
    }

    fn without_lower(&self, bits: u64) -> Self {
        Self {
            larger: &self.larger >> bits,
            smaller: &self.smaller >> bits,
        }
    }
}

/// Steps of Euclid's algorithm, done together: the new larger number is `a` times the old
/// larger plus `b` times the old smaller, and the new smaller number is `c` and `d` times
/// them. The determinant is 1 or -1, so the steps can be undone in whole numbers.
struct Steps {
    a: BigInt,
    b: BigInt,
    c: BigInt,
    d: BigInt,
}

impl Steps {
    fn none() -> Self {
        let [a, b, c, d] = [1, 0, 0, 1].map(BigInt::from);
        Self { a, b, c, d }
    }

    /// The steps after which the smaller number has at most half as many bits as the larger
    /// one has now.
    fn halving(mut pair: Pair, work: &mut Work) -> Self {
        let mut steps = Self::none();
        let bits = pair.larger.bits();
        let half = bits / 2 + 1;
        if bits > Pair::SHORT && pair.smaller.bits() > half {
            // From the upper half: down to about three quarters of the bits.
            steps = Self::halving(pair.without_lower(half), work);
            pair = steps.apply(&pair, work);
            if pair.smaller.bits() > half {
                steps.divide(&mut pair, work);
            }
            if pair.smaller.bits() > half {
                // From as many upper bits as are needed to come down to the half. The pair
                // has become shorter, so there are fewer than all.
                let lower = 2 * half - pair.larger.bits();
                let mut next = Self::halving(pair.without_lower(lower), work);
                pair = next.apply(&pair, work);
                steps = next.after(&steps, work);
            }
        }
        // All steps of a short pair, or the last few that the left out bits made unclear.
        while pair.smaller.bits() > half {
            steps.divide(&mut pair, work);
        }
        steps
    }

    /// One step of Euclid's algorithm.
    fn divide(&mut self, pair: &mut Pair, work: &mut Work) {
        work.add(pair.larger.bits());
        let quotient = &pair.larger / &pair.smaller;
        let rest = &pair.larger - &quotient * &pair.smaller;
        pair.larger = std::mem::replace(&mut pair.smaller, rest);
        let quotient = BigInt::from(quotient);
        self.a -= &quotient * &self.c;
        self.b -= &quotient * &self.d;
        self.swap();
    }

    /// The pair after these steps. Steps that were found without the lower bits can go a
    /// little too far for the whole pair, which gives a negative number or the wrong order.
    /// Both are put right here, as steps of their own.
    fn apply(&mut self, pair: &Pair, work: &mut Work) -> Pair {
        work.add(pair.larger.bits());
        let larger = BigInt::from(pair.larger.clone());
        let smaller = BigInt::from(pair.smaller.clone());
        let mut first = &self.a * &larger + &self.b * &smaller;
        let mut second = &self.c * &larger + &self.d * &smaller;
        for (number, factors) in [
            (&mut first, [&mut self.a, &mut self.b]),
            (&mut second, [&mut self.c, &mut self.d]),
        ] {
            if number.sign() == Sign::Minus {
                for value in factors.into_iter().chain([number]) {
                    *value = -std::mem::take(value);
                }
            }
        }
        if first < second {
            std::mem::swap(&mut first, &mut second);
            self.swap();
        }
        Pair {
            larger: first.into_parts().1,
            smaller: second.into_parts().1,
        }
    }

    /// These steps after others, as one product of two matrices.
    fn after(&self, first: &Self, work: &mut Work) -> Self {
        work.add(self.d.bits() + first.d.bits());
        Self {
            a: &self.a * &first.a + &self.b * &first.c,
            b: &self.a * &first.b + &self.b * &first.d,
            c: &self.c * &first.a + &self.d * &first.c,
            d: &self.c * &first.b + &self.d * &first.d,
        }
    }

    fn swap(&mut self) {
        std::mem::swap(&mut self.a, &mut self.c);
        std::mem::swap(&mut self.b, &mut self.d);
    }
}

/// The bits of all numbers that were worked on. Only tests count them.
#[derive(Default)]
struct Work {
    #[cfg(test)]
    bits: u64,
}

impl Work {
    #[cfg_attr(not(test), expect(clippy::unused_self, unused_variables))]
    fn add(&mut self, bits: u64) {
        #[cfg(test)]
        {
            self.bits += bits;
        }
    }
}

#[cfg(test)]
#[path = "divisor_tests.rs"]
mod tests;
