//! The check of a text allocates nothing, whatever its length, and agrees with the value.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};
use xsd_datatypes::{
    NumericLexicalError, XsdBase64BinaryValue as Base64, XsdCalendarDatatype as Calendar,
    XsdDurationDatatype as Duration, XsdHexBinaryValue as Hex, XsdNumericDatatype as Numeric,
};

/// Counts the allocations of each thread, so that tests do not disturb each other.
struct Counting;
thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}
// SAFETY: every call goes to the system allocator unchanged. The default `realloc` and
// `alloc_zeroed` call `alloc`, so they are counted too.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        // SAFETY: the caller keeps the contract of `alloc`.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: the pointer came from `System.alloc` with this layout.
        unsafe { System.dealloc(pointer, layout) }
    }
}
#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn allocations(action: impl FnOnce()) -> usize {
    let before = ALLOCATIONS.with(Cell::get);
    action();
    ALLOCATIONS.with(Cell::get) - before
}

const LENGTHS: [usize; 3] = [10_000, 100_000, 1_000_000];

#[test]
fn checks_of_long_numbers_allocate_nothing() {
    assert_ne!(allocations(|| drop(Box::new(1))), 0);
    for length in LENGTHS {
        let digits = "7".repeat(length);
        for datatype in Numeric::ALL {
            let texts = [digits.clone(), format!("-{digits}"), "0".repeat(length)];
            for text in texts {
                let count = allocations(|| {
                    let _ = datatype.check_lexical(&text);
                });
                assert_eq!(count, 0, "{datatype:?}");
            }
        }
        for text in [format!("-{digits}.5"), format!("0.{digits}")] {
            for datatype in [Numeric::Decimal, Numeric::Double] {
                let count = allocations(|| datatype.check_lexical(&text).unwrap());
                assert_eq!(count, 0);
            }
        }
        for (datatype, text) in [
            (Calendar::GYear, format!("-{digits}")),
            (Calendar::GYearMonth, format!("{digits}-02")),
            (Calendar::Date, format!("{digits}-02-28Z")),
            (Calendar::DateTime, format!("{digits}-02-28T24:00:00")),
            (
                Calendar::DateTimeStamp,
                format!("2000-02-29T01:02:03.{digits}Z"),
            ),
            (Calendar::Time, format!("01:02:03.{digits}")),
        ] {
            let count = allocations(|| datatype.check_lexical(&text).unwrap());
            assert_eq!(count, 0, "{datatype:?}");
        }
        for text in [format!("P{digits}Y"), format!("-P1DT{digits}.{digits}S")] {
            let count = allocations(|| Duration::Duration.check_lexical(&text).unwrap());
            assert_eq!(count, 0);
        }
    }
}

#[test]
fn checks_of_long_binary_texts_allocate_nothing() {
    for length in LENGTHS {
        let digits = "AA".repeat(length / 2);
        let spaced = "A A ".repeat(length / 4);
        for (text, hex, base64) in [
            (digits.as_str(), true, true),
            (spaced.trim_end(), false, (length / 2).is_multiple_of(4)),
            (&digits[1..], false, false),
        ] {
            let count = allocations(|| {
                assert_eq!(Hex::check_lexical(text).is_ok(), hex);
                assert_eq!(Base64::check_lexical(text).is_ok(), base64);
            });
            assert_eq!(count, 0);
        }
    }
}

#[test]
fn a_number_outside_its_range_is_refused_before_it_is_built() {
    let digits = "7".repeat(1_000_000);
    for datatype in [Numeric::Byte, Numeric::UnsignedLong] {
        let count = allocations(|| {
            let refused = datatype.parse_lexical(&digits);
            assert_eq!(refused, Err(NumericLexicalError::OutOfRange));
        });
        assert_eq!(count, 0);
    }
}

#[test]
fn ranges_are_decided_at_their_bounds() {
    let bounds: [(Numeric, i128, i128); 8] = [
        (Numeric::Long, i64::MIN.into(), i64::MAX.into()),
        (Numeric::Int, i32::MIN.into(), i32::MAX.into()),
        (Numeric::Short, i16::MIN.into(), i16::MAX.into()),
        (Numeric::Byte, i8::MIN.into(), i8::MAX.into()),
        (Numeric::UnsignedLong, 0, u64::MAX.into()),
        (Numeric::UnsignedInt, 0, u32::MAX.into()),
        (Numeric::UnsignedShort, 0, u16::MAX.into()),
        (Numeric::UnsignedByte, 0, u8::MAX.into()),
    ];
    for (datatype, least, greatest) in bounds {
        for number in [least - 1, least, 0, greatest, greatest + 1, greatest * 100] {
            let expected = if (least..=greatest).contains(&number) {
                Ok(())
            } else {
                Err(NumericLexicalError::OutOfRange)
            };
            let sign = if number < 0 { "-" } else { "+" };
            for zeros in ["", "0", &"0".repeat(50)] {
                let text = format!("{sign}{zeros}{}", number.unsigned_abs());
                assert_eq!(datatype.check_lexical(&text), expected, "{text}");
                assert_eq!(datatype.parse_lexical(&text).map(|_| ()), expected);
            }
        }
    }
}

/// Every text of up to four characters that matter to a grammar, after a valid start.
fn texts(starts: &[&str], alphabet: &str) -> Vec<String> {
    let mut texts: Vec<String> = starts.iter().map(ToString::to_string).collect();
    let mut from = 0;
    for _ in 0..4 {
        let to = texts.len();
        for index in from..to {
            let longer = alphabet.chars().map(|c| format!("{}{c}", texts[index]));
            texts.extend(longer.collect::<Vec<_>>());
        }
        from = to;
    }
    texts
}

#[test]
fn the_check_agrees_with_the_value() {
    for text in texts(&["", "12"], "019+-.eN ") {
        for datatype in Numeric::ALL {
            let value = datatype.parse_lexical(&text).map(|_| ());
            assert_eq!(
                datatype.check_lexical(&text),
                value,
                "{datatype:?} {text:?}"
            );
        }
    }
    let starts = [
        "",
        "2000",
        "2000-02-2",
        "1900-02-2",
        "--0",
        "---3",
        "23:59:59",
        "0004-02-29T24:00:00",
    ];
    for text in texts(&starts, "029-:.TZ\u{e9}") {
        for datatype in [
            Calendar::DateTime,
            Calendar::DateTimeStamp,
            Calendar::Date,
            Calendar::Time,
            Calendar::GYear,
            Calendar::GYearMonth,
            Calendar::GMonth,
            Calendar::GDay,
            Calendar::GMonthDay,
        ] {
            let value = datatype.parse_lexical(&text).map(|_| ());
            assert_eq!(
                datatype.check_lexical(&text),
                value,
                "{datatype:?} {text:?}"
            );
        }
    }
    for text in texts(&["", "P", "-P1Y"], "1.YMDTS") {
        for datatype in Duration::ALL {
            let value = datatype.parse_lexical(&text).map(|_| ());
            assert_eq!(
                datatype.check_lexical(&text),
                value,
                "{datatype:?} {text:?}"
            );
        }
    }
}
