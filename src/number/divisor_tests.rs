//! The common divisor against Euclid's algorithm, and against numbers with a known one.
use super::*;

/// The method before: one division of the whole numbers for each step.
fn euclid(mut left: BigUint, mut right: BigUint) -> BigUint {
    while right != BigUint::ZERO {
        let rest = left % &right;
        left = std::mem::replace(&mut right, rest);
    }
    left
}

fn divisor(left: &BigUint, right: &BigUint) -> BigUint {
    let divisor = Pair::new(left.clone(), right.clone()).common_divisor();
    let swapped = Pair::new(right.clone(), left.clone()).common_divisor();
    assert_eq!(divisor, swapped);
    divisor
}

/// The same numbers in every run.
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    /// A number that is not zero, with exactly this many bits.
    fn number(&mut self, bits: u64) -> BigUint {
        let words = (0..bits.div_ceil(32)).map(|_| (self.next() >> 16) as u32);
        let mut number = BigUint::new(words.collect()) >> (bits.div_ceil(32) * 32 - bits);
        number.set_bit(bits - 1, true);
        number
    }
    fn up_to(&mut self, bits: u64) -> BigUint {
        let bits = 1 + self.next() % bits;
        self.number(bits)
    }
}

fn power(base: u8, power: u32) -> BigUint {
    BigUint::from(base).pow(power)
}

/// The Fibonacci number and the next one, by doubling.
fn fibonacci(index: u32) -> (BigUint, BigUint) {
    if index == 0 {
        return (BigUint::ZERO, BigUint::from(1u8));
    }
    let (low, high) = fibonacci(index / 2);
    let even = &low * ((&high << 1u8) - &low);
    let odd = &low * &low + &high * &high;
    if index.is_multiple_of(2) {
        (even, odd)
    } else {
        let next = &even + &odd;
        (odd, next)
    }
}

#[test]
fn random_pairs_have_the_divisor_of_the_method_before() {
    let mut random = Random(88_172_645_463_325_252);
    for _ in 0..60 {
        let (left, right) = (random.up_to(12_000), random.up_to(12_000));
        assert_eq!(divisor(&left, &right), euclid(left.clone(), right.clone()));
        let common = random.up_to(9_000);
        let (left, right) = (left * &common, right * &common);
        assert_eq!(divisor(&left, &right), euclid(left, right));
    }
}

#[test]
fn numbers_with_many_equal_bits_have_the_divisor_of_the_method_before() {
    let one = BigUint::from(1u8);
    let mut random = Random(7);
    for bits in [2_999, 3_000, 3_001, 3_002, 6_000, 6_001, 9_973] {
        let near: BigUint = &one << bits;
        for left in [&near - 1u8, near.clone(), &near + 1u8] {
            for right in [
                &near - 1u8,
                near.clone(),
                &near + 2u8,
                &near + random.number(bits / 2),
                &left - random.number(bits / 2),
                (&near - 1u8) >> 1u8,
            ] {
                assert_eq!(divisor(&left, &right), euclid(left.clone(), right));
            }
        }
    }
}

#[test]
fn fibonacci_numbers_need_the_most_steps() {
    // About 100 to 21,000 digits. All quotients of consecutive ones are 1.
    for index in [500, 5_000, 20_011, 100_003] {
        let (number, next) = fibonacci(index);
        assert_eq!(divisor(&number, &next), BigUint::from(1u8));
    }
    // The divisor of two is the one at the common divisor of their places.
    for (left, right, common) in [(30_000, 20_000, 10_000), (60_000, 59_990, 10)] {
        let [left, right, common] = [left, right, common].map(|index| fibonacci(index).0);
        assert_eq!(divisor(&left, &right), common);
    }
}

#[test]
fn very_unequal_lengths_have_the_divisor_of_the_method_before() {
    let mut random = Random(4_242);
    for (long, short) in [
        (100_000, 1),
        (100_000, 64),
        (100_000, 2_999),
        (100_000, 3_001),
        (50_000, 7_000),
        (20_000, 10_001),
        (20_000, 9_999),
    ] {
        let (left, right) = (random.number(long), random.number(short));
        assert_eq!(divisor(&left, &right), euclid(left.clone(), right.clone()));
        // The shorter one divides the longer one.
        assert_eq!(divisor(&(left * &right), &right), right);
    }
}

#[test]
fn powers_of_two_and_five_have_their_smaller_power() {
    let one = BigUint::from(1u8);
    for (few, many) in [(10, 10_000), (7_000, 9_000), (9_999, 10_000)] {
        for base in [2, 5, 10] {
            let smaller = power(base, few);
            assert_eq!(divisor(&power(base, many), &smaller), smaller);
        }
        assert_eq!(divisor(&power(2, many), &power(5, few)), one);
        assert_eq!(divisor(&power(10, many), &power(5, few)), power(5, few));
        assert_eq!(divisor(&power(10, few), &power(2, many)), power(2, few));
    }
}

#[test]
fn zero_and_one_have_their_simple_divisors() {
    let one = BigUint::from(1u8);
    for number in [one.clone(), BigUint::from(12u8), power(3, 9_000)] {
        assert_eq!(divisor(&number, &BigUint::ZERO), number);
        assert_eq!(divisor(&number, &one), one);
        assert_eq!(divisor(&number, &number), number);
    }
    assert_eq!(divisor(&BigUint::ZERO, &BigUint::ZERO), BigUint::ZERO);
}

#[test]
fn ten_times_the_length_is_little_more_than_ten_times_the_work() {
    let work = |left: BigUint, right: BigUint| {
        let mut work = Work::default();
        Pair::new(left, right).common_divisor_with(&mut work);
        work.bits
    };
    let mut random = Random(99);
    let mut of_random = |bits| work(random.number(bits), random.number(bits));
    let of_fibonacci = |index| {
        let (number, next) = fibonacci(index);
        work(number, next)
    };
    for (short, long) in [
        (of_random(12_000), of_random(120_000)),
        (of_fibonacci(17_000), of_fibonacci(170_000)),
    ] {
        // A division of the whole numbers for each step would be a hundred times the work.
        assert!(long < 16 * short, "{short} {long}");
    }
}
