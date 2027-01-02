//! What the canonical forms allocate, and that their work grows with the text only.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    borrow::Cow,
    cell::Cell,
    fmt,
};
use xsd_datatypes::{
    XsdCalendarDatatype as Calendar, XsdDurationDatatype as Duration, XsdNumericDatatype as Numeric,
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

/// A writer that keeps nothing: the characters and the calls that it got.
#[derive(Default)]
struct Counted {
    characters: usize,
    calls: usize,
}
impl fmt::Write for Counted {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.characters += text.len();
        self.calls += 1;
        Ok(())
    }
}

const LENGTHS: [usize; 3] = [10_000, 100_000, 1_000_000];

#[test]
fn the_form_of_a_long_number_allocates_nothing_unless_a_digit_has_to_move() {
    assert_ne!(allocations(|| drop(Box::new(1))), 0);
    for length in LENGTHS {
        let digits = "7".repeat(length);
        let texts = [
            (Numeric::Integer, format!("+000{digits}"), length),
            (Numeric::Integer, format!("-{digits}"), length + 1),
            (Numeric::NonNegativeInteger, "0".repeat(length), 1),
            (
                Numeric::Decimal,
                format!("-{digits}.{digits}000"),
                2 * length + 2,
            ),
            (Numeric::Decimal, format!("+0.{digits}"), length + 2),
            (
                Numeric::Decimal,
                format!("-{}.{}", "0".repeat(length), "0".repeat(length)),
                1,
            ),
        ];
        for (datatype, text, expected) in texts {
            let mut out = Counted::default();
            let count = allocations(|| {
                let form = datatype.decimal_canonical_form(&text).unwrap();
                form.write_canonical(&mut out).unwrap();
                assert!(matches!(form.canonical_lexical(), Cow::Borrowed(_)));
            });
            assert_eq!(count, 0, "{datatype:?}");
            assert_eq!(out.characters, expected, "{datatype:?}");
            // A few parts of the text, however long it is.
            assert!(out.calls <= 4, "{}", out.calls);
        }
        let text = format!("-0{digits}");
        let form = Numeric::Integer.decimal_canonical_form(&text).unwrap();
        assert_eq!(allocations(|| drop(form.canonical_lexical())), 1);
    }
}

#[test]
fn the_form_of_a_long_calendar_value_allocates_nothing_when_it_is_written() {
    for length in [1_000, 10_000, 100_000] {
        let digits = "9".repeat(length);
        let texts = [
            (
                Calendar::DateTime,
                format!("{digits}-12-31T24:00:00.000+00:00"),
            ),
            (Calendar::DateTime, format!("-{digits}-12-31T24:00:00")),
            (
                Calendar::DateTimeStamp,
                format!("2026-01-01T00:00:00.{digits}000Z"),
            ),
            (
                Calendar::Time,
                format!("24:00:00.{}-00:00", "0".repeat(length)),
            ),
            (Calendar::GYear, format!("-{digits}-14:00")),
            (Calendar::Date, format!("{digits}-02-28+00:00")),
        ];
        for (datatype, text) in texts {
            let value = datatype.parse_lexical(&text).unwrap();
            let mut out = Counted::default();
            let count = allocations(|| value.write_canonical(&mut out).unwrap());
            assert_eq!(count, 0, "{datatype:?}");
            assert_eq!(
                out.characters,
                value.canonical_lexical().len(),
                "{datatype:?}"
            );
            // The digits of a year that changes are written one by one, and nothing else is.
            assert!(out.calls <= length + 40, "{}", out.calls);
            // A new text is one allocation; the original text is none.
            let canonical = value.canonical_lexical().into_owned();
            let new_texts = usize::from(canonical != text);
            assert_eq!(
                allocations(|| drop(value.canonical_lexical())),
                new_texts,
                "{datatype:?}"
            );
            let value = datatype.parse_lexical(&canonical).unwrap();
            let count = allocations(|| {
                assert!(matches!(value.canonical_lexical(), Cow::Borrowed(_)));
            });
            assert_eq!(count, 0, "{datatype:?}");
        }
    }
}

#[test]
fn the_form_of_a_duration_allocates_only_the_numbers_of_that_value() {
    let small = Duration::Duration.parse_lexical("P14MT36H0.50S").unwrap();
    let count = allocations(|| small.write_canonical(&mut Counted::default()).unwrap());
    assert!(count <= 40, "{count}");
    // The numbers of a duration have a limit, and so has what they cost.
    let digits = "9".repeat(2_000);
    let text = format!("-P{digits}MT{digits}.{}1S", "0".repeat(95));
    let great = Duration::Duration.parse_lexical(&text).unwrap();
    let mut out = Counted::default();
    let great_count = allocations(|| great.write_canonical(&mut out).unwrap());
    assert!(great_count <= 1_000, "{great_count}");
    assert!(
        out.characters > 4_000 && out.characters < 4_200,
        "{}",
        out.characters
    );
}
