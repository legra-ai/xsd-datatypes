//! The parts of an exact number, and the exact order of any two of them.
use num_bigint::{BigInt, BigUint};
use std::cmp::Ordering::{Equal, Greater, Less};
use xsd_datatypes::ExactNumber;

fn fraction(numerator: &str, denominator: &str) -> ExactNumber {
    ExactNumber::try_from_fraction(numerator, denominator).unwrap()
}

#[test]
fn parts_are_the_normalized_fraction_and_its_powers() {
    for (number, numerator, denominator, power_two, power_five) in [
        (fraction("1", "3"), 1, 3_u32, 0, 0),
        (fraction("-10", "4"), -1, 1, -1, 1),
        (fraction("6", "-9"), -1, 3, 1, 0),
        (fraction("0", "-7"), 0, 1, 0, 0),
        (fraction("700", "3"), 7, 3, 2, 2),
        (fraction("21", "250"), 21, 1, -1, -3),
        (
            ExactNumber::try_from_decimal("125", -2).unwrap(),
            1,
            1,
            -2,
            1,
        ),
        (
            ExactNumber::try_from_decimal("3", i64::MAX).unwrap(),
            3,
            1,
            i64::MAX,
            i64::MAX,
        ),
        (ExactNumber::try_from_f64(-0.375).unwrap(), -3, 1, -3, 0),
    ] {
        assert_eq!(number.numerator(), &BigInt::from(numerator), "{number}");
        assert_eq!(
            number.denominator(),
            &BigUint::from(denominator),
            "{number}"
        );
        assert_eq!(number.power_two(), power_two, "{number}");
        assert_eq!(number.power_five(), power_five, "{number}");
    }
}

#[test]
fn parts_give_the_value_back() {
    for (numerator, denominator) in [("22", "7"), ("-1000", "3"), ("9", "-640"), ("0", "5")] {
        let number = fraction(numerator, denominator);
        let power = |base: u8, power: i64| BigInt::from(base).pow(power.unsigned_abs() as u32);
        let mut top = number.numerator().clone();
        let mut bottom = BigInt::from(number.denominator().clone());
        for (base, size) in [(2, number.power_two()), (5, number.power_five())] {
            if size < 0 {
                bottom *= power(base, size);
            } else {
                top *= power(base, size);
            }
        }
        let written: (BigInt, BigInt) = (numerator.parse().unwrap(), denominator.parse().unwrap());
        assert_eq!(top * written.1, written.0 * bottom);
    }
}

#[test]
fn any_two_exact_numbers_are_compared_exactly() {
    for (left, right, order) in [
        (fraction("1", "3"), fraction("2", "6"), Equal),
        (fraction("1", "3"), fraction("1", "2"), Less),
        (fraction("-1", "3"), fraction("-1", "2"), Greater),
        (fraction("-1", "3"), fraction("1", "7"), Less),
        (fraction("0", "3"), fraction("-1", "7"), Greater),
        (
            fraction("1", "3"),
            ExactNumber::try_from_decimal("33333333333333333333", -20).unwrap(),
            Greater,
        ),
        (
            fraction("1", "3"),
            ExactNumber::try_from_decimal("33333333333333333334", -20).unwrap(),
            Less,
        ),
        (
            fraction("1", "10"),
            ExactNumber::try_from_f64(0.1).unwrap(),
            Less,
        ),
        (
            fraction("1", "2"),
            ExactNumber::try_from_f64(0.5).unwrap(),
            Equal,
        ),
        (
            fraction("7", "3"),
            ExactNumber::try_from_decimal("1", i64::MAX).unwrap(),
            Less,
        ),
        (
            fraction("-7", "3"),
            ExactNumber::try_from_decimal("-1", i64::MIN).unwrap(),
            Less,
        ),
    ] {
        assert_eq!(left.compare(&right), Some(order), "{left} {right}");
        assert_eq!(
            right.compare(&left),
            Some(order.reverse()),
            "{right} {left}"
        );
    }
}

#[test]
fn numbers_of_the_same_size_with_far_powers_have_no_answer() {
    // Two to the power 232192809 is about five to the power 100000000, so this is near one.
    let near_one: ExactNumber = serde_json::from_str(
        r#"{"numerator":"1","denominator":"1","power_two":232192809,"power_five":-100000000}"#,
    )
    .unwrap();
    assert_eq!(near_one.power_two(), 232_192_809);
    assert_eq!(near_one.power_five(), -100_000_000);
    assert_eq!(near_one.compare(&fraction("1", "1")), None);
    assert_eq!(near_one.compare(&near_one.clone()), Some(Equal));
    assert_eq!(near_one.compare(&fraction("-1", "3")), Some(Greater));
    assert_eq!(near_one.compare(&fraction("1000", "3")), Some(Less));
}
