//! The canonical form of decimals and integers, as `decimalCanonicalMap` of XSD 1.1 has it.
use std::borrow::Cow;
use xsd_datatypes::{NumericLexicalError, XsdNumericDatatype as Numeric};

fn canonical(datatype: Numeric, text: &str) -> String {
    let form = datatype.decimal_canonical_form(text).unwrap();
    let mut written = String::new();
    form.write_canonical(&mut written).unwrap();
    assert_eq!(written, form.to_string(), "{text:?}");
    assert_eq!(written, form.canonical_lexical(), "{text:?}");
    written
}

#[test]
fn every_rule_of_the_decimal_and_integer_forms() {
    for (text, expected) in [
        ("0", "0"),
        ("-0", "0"),
        ("+0", "0"),
        ("000", "0"),
        ("010", "10"),
        ("+10", "10"),
        ("-010", "-10"),
        ("00000000000000000000000000000001", "1"),
        ("9223372036854775808", "9223372036854775808"),
        ("-9223372036854775809", "-9223372036854775809"),
        ("0009223372036854775807", "9223372036854775807"),
        (
            "340282366920938463463374607431768211456",
            "340282366920938463463374607431768211456",
        ),
        (
            "-999999999999999999999999999999999999999999999999999999999999",
            "-999999999999999999999999999999999999999999999999999999999999",
        ),
    ] {
        for datatype in [Numeric::Integer, Numeric::Decimal] {
            assert_eq!(canonical(datatype, text), expected, "{datatype:?} {text:?}");
        }
    }
    for (text, expected) in [
        ("10.0", "10"),
        ("010.00", "10"),
        ("1.0", "1"),
        ("1.", "1"),
        ("-.0", "0"),
        ("-0.0", "0"),
        ("+0.0", "0"),
        (".0", "0"),
        ("0.", "0"),
        ("9223372036854775808.000", "9223372036854775808"),
        (
            "-1000000000000000000000000000000.0",
            "-1000000000000000000000000000000",
        ),
        (".5", "0.5"),
        ("+.5", "0.5"),
        ("-.5", "-0.5"),
        ("-0.50", "-0.5"),
        ("00.5", "0.5"),
        ("0.000001000", "0.000001"),
        ("123456789012345678.9", "123456789012345678.9"),
        ("0.1234567890123456789012345", "0.1234567890123456789012345"),
        ("-9223372036854775807.25", "-9223372036854775807.25"),
        ("1.10", "1.1"),
        ("100.001", "100.001"),
        ("100", "100"),
        ("-0.0010", "-0.001"),
    ] {
        assert_eq!(canonical(Numeric::Decimal, text), expected, "{text:?}");
    }
}

#[test]
fn the_derived_integer_types_have_the_form_of_an_integer_in_their_range() {
    for (datatype, text, expected) in [
        (
            Numeric::Long,
            "009223372036854775807",
            Ok("9223372036854775807"),
        ),
        (
            Numeric::Long,
            "-9223372036854775808",
            Ok("-9223372036854775808"),
        ),
        (
            Numeric::Long,
            "9223372036854775808",
            Err(NumericLexicalError::OutOfRange),
        ),
        (Numeric::Int, "-0", Ok("0")),
        (Numeric::Short, "+00032767", Ok("32767")),
        (Numeric::Byte, "-0128", Ok("-128")),
        (Numeric::Byte, "128", Err(NumericLexicalError::OutOfRange)),
        (
            Numeric::UnsignedLong,
            "+18446744073709551615",
            Ok("18446744073709551615"),
        ),
        (Numeric::UnsignedInt, "-0", Ok("0")),
        (Numeric::UnsignedShort, "065535", Ok("65535")),
        (
            Numeric::UnsignedByte,
            "-1",
            Err(NumericLexicalError::OutOfRange),
        ),
        (Numeric::NonPositiveInteger, "+0", Ok("0")),
        (Numeric::NonPositiveInteger, "-007", Ok("-7")),
        (
            Numeric::NegativeInteger,
            "-0",
            Err(NumericLexicalError::OutOfRange),
        ),
        (Numeric::NegativeInteger, "-01", Ok("-1")),
        (Numeric::NonNegativeInteger, "-0", Ok("0")),
        (Numeric::PositiveInteger, "+01", Ok("1")),
        (
            Numeric::PositiveInteger,
            "0",
            Err(NumericLexicalError::OutOfRange),
        ),
        (
            Numeric::Integer,
            "1.0",
            Err(NumericLexicalError::InvalidLexicalForm),
        ),
    ] {
        let form = datatype.decimal_canonical_form(text);
        let form = form.map(|form| form.to_string());
        assert_eq!(
            form.as_deref(),
            expected.as_deref(),
            "{datatype:?} {text:?}"
        );
    }
}

#[test]
fn nothing_is_trimmed_and_no_other_numeral_is_read() {
    let invalid = [
        "", " 3", "3 ", " 3 ", "\t3", "3\n", "+", "-", ".", "1e3", "1E3", "0x10", "1_000", "+-1",
        "--1", "1,000", "1.2.3", "INF", "NaN", "\u{0661}",
    ];
    for text in invalid {
        for datatype in [Numeric::Integer, Numeric::Decimal, Numeric::Long] {
            let form = datatype
                .decimal_canonical_form(text)
                .map(|form| form.to_string());
            assert_eq!(
                form,
                Err(NumericLexicalError::InvalidLexicalForm),
                "{text:?}"
            );
        }
    }
}

#[test]
fn float_and_double_have_no_decimal_form() {
    for datatype in [Numeric::Float, Numeric::Double] {
        for text in ["1", "1.0", "1e0", "NaN", "not a number"] {
            let form = datatype
                .decimal_canonical_form(text)
                .map(|form| form.to_string());
            assert_eq!(form, Err(NumericLexicalError::UnsupportedDatatype));
        }
        let interpretation = datatype.borrow_lexical("1.0").unwrap();
        assert!(interpretation.decimal_canonical_form().is_none());
    }
}

#[test]
fn an_interpretation_keeps_its_text_and_gives_the_form() {
    for datatype in Numeric::ALL {
        if matches!(datatype, Numeric::Float | Numeric::Double) {
            continue;
        }
        let text = match datatype {
            Numeric::NegativeInteger => "-007",
            Numeric::PositiveInteger => "+07",
            _ => "-0",
        };
        let interpretation = datatype.borrow_lexical(text).unwrap();
        let form = interpretation.decimal_canonical_form().unwrap();
        assert_eq!(form.to_string(), canonical(datatype, text));
        assert_eq!(interpretation.lexical(), text);
    }
    let decimal = Numeric::Decimal.interpret("+01.50").unwrap();
    assert_eq!(
        decimal
            .decimal_canonical_form()
            .unwrap()
            .canonical_lexical(),
        "1.5"
    );
    assert_eq!(decimal.lexical(), "+01.50");
}

#[test]
fn the_form_borrows_from_the_text_where_it_is_a_part_of_it() {
    let part = |text: &'static str| {
        let form = Numeric::Decimal.decimal_canonical_form(text).unwrap();
        match form.canonical_lexical() {
            Cow::Borrowed(part) => Some((part.as_ptr() as usize - text.as_ptr() as usize, part)),
            Cow::Owned(_) => None,
        }
    };
    assert_eq!(part("12.5"), Some((0, "12.5")));
    assert_eq!(part("-12.5"), Some((0, "-12.5")));
    assert_eq!(part("+001.50"), Some((3, "1.5")));
    assert_eq!(part("-1.50"), Some((0, "-1.5")));
    assert_eq!(part("-0.0"), Some((1, "0")));
    assert_eq!(part("000"), Some((2, "0")));
    assert_eq!(part("-0.50"), Some((0, "-0.5")));
    assert_eq!(part("1."), Some((0, "1")));
    // A digit or a sign has to move, so these are new texts.
    assert_eq!(part(".5"), None);
    assert_eq!(part("-.5"), None);
    assert_eq!(part("-01"), None);
    assert_eq!(part("-00.5"), None);
    // There is no digit to borrow, and none is needed.
    assert!(matches!(
        Numeric::Decimal
            .decimal_canonical_form("-.0")
            .unwrap()
            .canonical_lexical(),
        Cow::Borrowed("0")
    ));
}

/// The rule in its simplest form, for a text that is short enough for machine numbers.
fn simple_form(text: &str) -> String {
    let negative = text.starts_with('-');
    let unsigned = text.trim_start_matches(['+', '-']);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    let whole: u64 = if whole.is_empty() {
        0
    } else {
        whole.parse().unwrap()
    };
    let mut fraction = fraction.to_owned();
    while fraction.ends_with('0') {
        fraction.pop();
    }
    let is_zero = whole == 0 && fraction.is_empty();
    let sign = if negative && !is_zero { "-" } else { "" };
    if fraction.is_empty() {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole}.{fraction}")
    }
}

/// Every text of at most `length` characters of an alphabet.
fn texts(alphabet: &[u8], length: usize, mut action: impl FnMut(&str)) {
    let mut indexes = Vec::new();
    loop {
        let text: Vec<u8> = indexes.iter().map(|index| alphabet[*index]).collect();
        action(std::str::from_utf8(&text).unwrap());
        let mut place = indexes.len();
        loop {
            if place == 0 {
                indexes.insert(0, 0);
                break;
            }
            place -= 1;
            indexes[place] += 1;
            if indexes[place] < alphabet.len() {
                break;
            }
            indexes[place] = 0;
        }
        if indexes.len() > length {
            return;
        }
    }
}

#[test]
fn every_short_text_has_the_simple_form_and_reads_back_to_its_value() {
    let datatypes = [
        Numeric::Decimal,
        Numeric::Integer,
        Numeric::Byte,
        Numeric::NonPositiveInteger,
        Numeric::PositiveInteger,
        Numeric::UnsignedShort,
    ];
    let mut valid = 0;
    texts(b"+-.0159 ", 7, |text| {
        for datatype in datatypes {
            let form = match datatype.decimal_canonical_form(text) {
                Ok(form) => form,
                Err(error) => {
                    assert_eq!(
                        datatype.check_lexical(text),
                        Err(error),
                        "{datatype:?} {text:?}"
                    );
                    continue;
                }
            };
            valid += 1;
            let canonical = form.canonical_lexical();
            assert_eq!(canonical, simple_form(text), "{datatype:?} {text:?}");
            assert_eq!(form.to_string(), canonical);
            // The form is a text of the datatype with the same value.
            let value = datatype.parse_lexical(text).unwrap();
            assert_eq!(datatype.parse_lexical(&canonical), Ok(value), "{text:?}");
            // The form of the form is the form itself, and all of it is borrowed.
            let again = datatype.decimal_canonical_form(&canonical).unwrap();
            match again.canonical_lexical() {
                Cow::Borrowed(same) => {
                    assert_eq!(same.as_ptr(), canonical.as_ptr());
                    assert_eq!(same.len(), canonical.len());
                }
                Cow::Owned(other) => panic!("{canonical:?} gave the new text {other:?}"),
            }
        }
    });
    assert!(valid > 100_000, "{valid}");
}

#[test]
fn numbers_of_many_digits_keep_every_digit() {
    let digits = "1234567890".repeat(20_000);
    let integer = format!("+000{digits}");
    assert_eq!(canonical(Numeric::Integer, &integer), digits);
    let negative = format!("-{digits}");
    assert_eq!(canonical(Numeric::Integer, &negative), negative);
    let decimal = format!("-000{digits}.{digits}000");
    let expected = format!("-{digits}.{}", digits.trim_end_matches('0'));
    assert_eq!(canonical(Numeric::Decimal, &decimal), expected);
    let small = format!(".{}1", "0".repeat(100_000));
    assert_eq!(canonical(Numeric::Decimal, &small), format!("0{small}"));
    let zero = format!("-{}.{}", "0".repeat(100_000), "0".repeat(100_000));
    assert_eq!(canonical(Numeric::Decimal, &zero), "0");
    assert_eq!(
        Numeric::UnsignedByte
            .decimal_canonical_form(&integer)
            .map(|form| form.to_string()),
        Err(NumericLexicalError::OutOfRange)
    );
}
