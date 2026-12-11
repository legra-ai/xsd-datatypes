# Implemented coverage

The first alpha contains lexical-to-value mappings for the following 23 XSD
1.1 datatypes. These are reusable operations for RDF 1.1 and RDF 1.2 callers;
the crate does not select an RDF datatype recognition map or prove graph entailment.

| Family | Datatypes | Implemented values |
| --- | --- | --- |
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
The defining duration productions admit `PT.5S` and `PT1.S`; the known
production/regex discrepancy is described in the
[donor decision](https://github.com/legra-ai/rdf-reasoning/blob/4f6bf65b811621aeda3e5f9183826c9372204aa3/docs/decisions/0032-xsd-duration-values.md).

## Memory and error contracts

Each owning lexical input is capped at 1,048,576 UTF-8 bytes, checked before
copying; duration input also has a 4,096-digit cap. `InputTooLarge`, numeric
limits and representation refusals are distinct from invalid lexical forms.
Generic Serde does not bound decoder allocations before callbacks or enforce
outer framing. Consumers own those limits and aggregate retained memory.

`XsdStringRef` checks borrowed or static text without allocating or copying its
bytes. `Xml11Characters` validates independently decoded UTF-8 fragments without
allocation, reporting a fragment-relative offset. Callers decode partial UTF-8
and accumulate offsets. Other owning family interpreters require one complete,
bounded lexical string and may allocate values and retained spelling; they do
not claim incremental or zero-copy conversion.

`ExactNumber` supplies shared exact mathematical keys for calendars, durations
and consumers. Its mathematical equality is separate from datatype identity.
Arbitrary-precision construction is caller-budgeted; the low-level constructors
do not impose a universal digit limit. Compact exponents are not expanded.
The public bounded integer reconstruction is for fixed XSD range checks and
may refuse an integer even when a general `i128` conversion could represent it.

Datatype metadata and character membership support const use. Borrowing a static
string does not validate it at compile time; checked values use runtime constructors.

## Evidence and source mapping

The source is extracted from `rdf-reasoning` 2.20.0 at
`4f6bf65b811621aeda3e5f9183826c9372204aa3`; see [NOTICE](../NOTICE).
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

`tests/extraction_contract.rs` checks cross-family use and shared primitives.
`tests/borrowed_strings.rs` checks pointer identity, static input, checked nested
Serde and non-borrowable input refusal. A compile-fail doctest checks that a
borrowed value cannot outlive its source. Package validation executes these
shipped Rust tests from an extracted archive with the pinned compiler.

## Remaining work

The crate does not provide XSD numeric datatype parsing or selectors, a complete
XSD datatype catalog, arbitrary facets, calendar timeline comparison, general
duration ordering, canonical formatting or a schema whitespace-preprocessing API.
`ExactNumber` alone is not an XSD numeric datatype interpreter. The 39-selector
RDF dispatcher and OWL numeric policy are outside this first extraction.

`rdflib-compat` is a requirement, not an implemented Cargo feature. No empty
feature claims compatibility. Complete incremental interpreters, borrowed views
for the other families and const lexical constructors are also pending.
RDF-only language/direction, JSON, XMLLiteral and HTML semantics, RDF recognition
maps and inference rules belong to their RDF owners.
