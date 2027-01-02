# Implemented coverage

This source contains lexical-to-value mappings for the following 39 XSD
1.1 datatypes. These are reusable operations for RDF 1.1 and RDF 1.2 callers;
the crate does not select an RDF datatype recognition map or prove graph entailment.
Released coverage is the coverage file at that version’s Git tag.

| Family | Datatypes | Implemented values |
| --- | --- | --- |
| Numeric | `decimal`, `integer`, `float`, `double`, `nonPositiveInteger`, `negativeInteger`, `long`, `int`, `short`, `byte`, `nonNegativeInteger`, `unsignedLong`, `unsignedInt`, `unsignedShort`, `unsignedByte`, `positiveInteger` | Exact decimal/integer values and checked target-width floating identities, with separate lexical provenance. |
| Boolean | `boolean` | Boolean value and original lexical spelling. |
| String | `string`, `normalizedString`, `token`, `language`, `Name`, `NCName`, `NMTOKEN` | Unchanged characters with the selected lexical restrictions. |
| Binary | `hexBinary`, `base64Binary` | Octets, distinct primitive domains, original encoded spelling. |
| URI characters | `anyURI` | Unchanged XML 1.1 characters; URI syntax is a separate concern. |
| Calendar | `dateTime`, `dateTimeStamp`, `date`, `time`, `gYear`, `gYearMonth`, `gMonth`, `gDay`, `gMonthDay` | Exact local calendar properties and optional timezone. |
| Duration | `duration`, `yearMonthDuration`, `dayTimeDuration` | Exact integer months and decimal seconds. |

Owning values revalidate their lexical input during Serde decoding. The
string-family common value does not retain its narrower admitting selector;
callers preserving that selector must carry it and check membership.
`XsdStringRef` retains both the checked selector and a borrowed lexical slice.
Its JSON and binary decoding requires a decoder that lends the decoded bytes;
escaped JSON that requires allocation is refused by this borrow-only API.

The raw lexical mappings perform no XML Schema pre-lexical whitespace
processing. String/name character productions use XML 1.1. Calendar identity
is local-field identity, not timeline equality. Duration equality compares
months and seconds without inventing a fixed conversion between them.

Order is separate from identity. `compare` of `XsdNumericValue`, `XsdCalendarValue` and
`XsdDurationValue` says which value is less, or that there is no certain answer:

- Numbers are promoted as in SPARQL 1.1 and XPath 3.1. `NaN` has no order.
- Calendar values are compared as instants. If only one has a time zone, there is an
  answer only if every time zone of the other gives the same one.
- Durations have one if their months and their seconds do not disagree.
The defining duration productions admit `PT.5S` and `PT1.S`; the known
production/regex discrepancy is described in the
[donor decision](https://github.com/legra-ai/rdf-reasoning/blob/4f6bf65b811621aeda3e5f9183826c9372204aa3/docs/decisions/0032-xsd-duration-values.md).

## Canonical forms

The canonical form of XSD 1.1 is made only when it is asked for, and never replaces the
original text of a value.

| Family | Operation | Rules |
| --- | --- | --- |
| `decimal` and the thirteen integer types | `XsdNumericDatatype::decimal_canonical_form` of a text and `XsdNumericInterpretation::decimal_canonical_form` give an `XsdDecimalCanonicalForm`, with `canonical_lexical`, `write_canonical` and `Display`. | `decimalCanonicalMap`: no `+`, no zeros in front, no point for a whole number (`1.0` is `1`), otherwise no zeros at the end and a digit before the point (`.50` is `0.5`); zero is `0`. |
| Calendar | `XsdCalendarValue::canonical_lexical` and `write_canonical`. | Appendix E.3.6: the offset stays and zero is `Z`; no zeros at the end of the fraction of a second; `24:00:00` is `00:00:00` of the next day, and of the same `time`; the year zero is `0000`. |
| Duration | `XsdDurationValue::canonical_lexical` and `write_canonical`. | Appendix E.2: `P14M` is `P1Y2M`, `PT36H` is `P1DT12H`, `PT.5S` is `PT0.5S`; days and months are never carried into each other; zero has no sign and is `PT0S`, or `P0M` for `yearMonthDuration`. |

The numeric form is made from the text. It builds no number, allocates nothing when it is
written, and has no limit to the length of the text. Its text is borrowed from the input
where the form is a part of it. The calendar form is written from the original text in the
same way; the duration form is written from the months and seconds, and allocates those
numbers. `canonical_lexical` of a calendar or duration value borrows the original text if
that is the form already.

A canonical form is not a key for equality. It does not say which datatype a value has, and
equal instants with different offsets keep different forms.

Not implemented:

- The canonical forms of `float` and `double`. `decimal_canonical_form` returns
  `UnsupportedDatatype` and `None` for them.
- A canonical form of an `XsdNumericValue` without its text. Such a value can be made with
  a power of ten whose digits have no bound, so that form needs a digit limit set by the
  caller. There is no form of all sixteen numeric datatypes under one name either.
- The canonical forms of the string, binary, boolean and URI families.

A canonical form can be a little longer than its text: `.5` becomes `0.5`, the year after
`9999` has five digits, and the parts of a duration can have a few more digits together than
its text. So the form of a text at a limit of `parse_lexical` or of a numeric interpretation
can be above that limit. It is still a valid text for `check_lexical`.

## Memory and error contracts

Each family-owned lexical input and numeric interpretation is capped at
1,048,576 UTF-8 bytes, checked before
copying; duration input also has a 4,096-digit cap. `InputTooLarge`, numeric
limits and representation refusals are distinct from invalid lexical forms.
Generic Serde does not bound decoder allocations before callbacks or enforce
outer framing. Consumers own those limits and aggregate retained memory.

`check_lexical` of the numeric, calendar and duration selectors, and of the two binary
values, says whether a text is valid without its value. It builds no number and allocates
nothing, and its time is in proportion to the length of the text. None of the limits above
apply to it, so a text that is valid here can still be too large for `parse_lexical` or an
interpretation. The ranges of the integer types are decided from the sign and the digits,
before any number is built.

`XsdStringRef` checks borrowed or static text without allocating or copying its
bytes. `Xml11Characters` validates independently decoded UTF-8 fragments without
allocation, reporting a fragment-relative offset. Callers decode partial UTF-8
and accumulate offsets. `XsdNumericInterpretation` borrows or owns original lexical text while numeric
conversion may allocate. Its checked constructor retains the exact selector and
recomputes its value during Serde decoding. A lending decoder borrows decoded
text; escaped JSON may own the decoded lexical string. It does not promise
universal borrow-only deserialization. `into_owned` moves numeric payloads and
only copies lexical bytes when their storage is borrowed.

Other owning family interpreters require one complete,
bounded lexical string and may allocate values and retained spelling; they do
not claim incremental or zero-copy conversion.

`ExactNumber` supplies shared exact mathematical keys for calendars, durations
and consumers. Its mathematical equality is separate from datatype identity.
`numerator`, `denominator`, `power_two` and `power_five` give its four parts, and `compare`
its exact order, also of fractions without a finite decimal expansion. `compare` has no
answer for two numbers of about the same size whose powers of two, or of five, differ by more
than 2^24; just below that limit it multiplies powers of that size out.
The numerator is a `BigInt` and the denominator a `BigUint` of `num-bigint`, and the sign of
an integer is its `Sign`. Those types are public interface of this crate, so the version of
`num-bigint` is part of it: a consumer uses the same one.
Arbitrary-precision construction is caller-budgeted; the low-level constructors
do not impose a universal digit limit. Compact exponents are not expanded.
Reading a decimal text takes less than quadratic time, but more than linear time. The slowest
are numbers that consist largely of factors of five without zeros at the end: the number of
divisions of the whole number is logarithmic, but each division costs more than linear time.
With 1,000,000 digits such a number takes about seven times as long as ordinary digits, and
doubling its length takes nearly three times as long. `check_lexical` pays for none of this.
A fraction of two long numbers is reduced in less than quadratic time too, also when it is
decoded. Its time has no limit of its own; callers budget the length.
The public bounded integer reconstruction is for fixed XSD range checks and
may refuse an integer even when a general `i128` conversion could represent it.

Datatype metadata and character membership support const use. Borrowing a static
string does not validate it at compile time; checked values use runtime constructors.

## Evidence and source mapping

The nonnumeric source is extracted from `rdf-reasoning` 2.20.0 at
`4f6bf65b811621aeda3e5f9183826c9372204aa3`; numeric mappings and tests use the
shared implementation at `4ed4a611ab70f902f807630023a67087dc3a524f` (2.21.0).
See [NOTICE](../NOTICE).
The original requirement markers in these tests identify the same contracts:

| Source tests | Extracted tests |
| --- | --- |
| `src/xsd_boolean_tests.rs` | Same path. |
| `src/xsd_string_tests.rs`, `src/xsd_string_transport_tests.rs` | Same paths. |
| `src/xsd_binary_tests.rs`, `src/xsd_binary_transport_tests.rs` | Same paths. |
| `src/xsd_any_uri_tests.rs` | Same path; the RDF recognition-map assertion belongs to the RDF consumer. |
| `src/xsd_calendar_tests.rs`, `src/xsd_calendar_transport_tests.rs` | Same paths. |
| `src/xsd_partial_calendar_tests.rs`, `src/xsd_partial_calendar_transport_tests.rs` | Same paths. |
| `src/xsd_duration_tests.rs` | Same path. |
| `tests/exact_numbers.rs` | Same path, importing the extracted crate. |

Numeric requirement markers from `src/numeric_requirement_tests.rs` retain their
paths and semantic cases. The policy-independent portions of
`tests/numeric_lexical.rs`, `tests/floating_lexical.rs` and
`tests/owl_numeric_domain.rs` are extracted to the corresponding numeric lexical,
floating and `tests/numeric_identity.rs` suites. OWL real/rational membership
and inference-clause fixtures stay in the RDF consumer.

`tests/numeric_interpretation.rs` checks all sixteen numeric selectors, exact
lexical provenance, borrowed/static/owned storage, nested text/binary transport,
forged payloads and byte boundaries.

`tests/exact_number_parts.rs` checks the parts of exact numbers and their exact order.

`tests/long_numbers.rs` counts the allocations of the checks, and compares the checks with
the values for many short texts.

`tests/canonical_numbers.rs`, `tests/canonical_calendar.rs` and
`tests/canonical_durations.rs` check each canonical form against a separate simple version
of the mappings of XSD 1.1, for all short texts and for the carries between parts, and that
a form reads back to the same value and is its own form. `tests/canonical_allocations.rs`
counts what the forms allocate and write.

`tests/extraction_contract.rs` checks cross-family use and shared primitives.
`tests/borrowed_strings.rs` checks pointer identity, static input, checked nested
Serde and non-borrowable input refusal. A compile-fail doctest checks that a
borrowed value cannot outlive its source. Package validation executes these
shipped Rust tests from an extracted archive with the pinned compiler.

## Remaining work

The crate does not provide a complete XSD datatype catalog, arbitrary facets,
an order of durations such as `P1M` and `P40D`, the canonical forms that the section
above lists as not implemented, or a schema whitespace-preprocessing API. Numeric value identity is separate
from arithmetic equality and order: primitive spaces and floating signed
zeros are distinct, while each floating space has one canonical NaN identity.
The 39-selector RDF dispatcher and OWL real/rational policy belong to the RDF
consumer. Low-level numeric `parse_lexical` is caller-budgeted and preserves the
donor’s input contract; the 1 MiB cap belongs to checked numeric interpretation.
See [the numeric decision](decisions/0003-standard-numeric-values.md).

`rdflib-compat` is a requirement, not an implemented Cargo feature. No empty
feature claims compatibility. Complete incremental interpreters, borrowed views
for the other families and const lexical constructors are also pending.
RDF-only language/direction, JSON, XMLLiteral and HTML semantics, RDF recognition
maps and inference rules belong to their RDF owners.
