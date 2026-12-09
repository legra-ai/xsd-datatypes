# Shared datatype requirements

These are implementation requirements for `xsd-datatypes` and its integrations.
They do not assert that the crate implements a datatype, an RDF entailment
regime, a compatibility profile or an allocation guarantee. Implemented coverage
must be recorded separately with executable evidence.

## Scope and standards

**XSD-01 — Shared standard semantics.** The crate owns reusable datatype
identities, lexical grammars, lexical-to-value mappings, value representations,
derivation relationships and explicitly supported facet, identity, equality,
comparison and canonicalization operations. The normative baseline is
[XSD 1.1 Part 2: Datatypes](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/).
Initial extraction covers the applicable machinery already present in the shared
libraries; missing operations remain explicit coverage gaps.

**XSD-02 — RDF 1.1 and RDF 1.2.** The same datatype foundation serves both
[RDF 1.1 Concepts](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/)
and [RDF 1.2 Concepts, pinned draft](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/).
RDF callers explicitly select the semantic edition and recognized datatype map.
The default RDF 1.1 map recognizes `xsd:string` and `rdf:langString`; RDF 1.2
also requires `rdf:dirLangString`. Additional recognition is explicitly selected,
not inferred from encountering an IRI or a graph declaration. Directional
language metadata and triple terms have RDF-version contracts outside the XSD
core. A process can serve both RDF versions without global mutable policy.

The corresponding semantic references are
[RDF 1.1 Semantics](https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/)
and [RDF 1.2 Semantics, pinned draft](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/).
RDF-specific character restrictions and recognition conditions must be applied
by the selected RDF contract; agreement between editions is tested rather than
assumed. Requirements target each edition independently.

**XSD-03 — Reuse and dependency direction.** Extract tested implementations,
regressions and applicable license notices from the shared public libraries.
Reuse existing IRI/URI crates such as
[`iri-rfc3987`](https://github.com/legra-ai/iri-rfc3987), Serde, exact-number
machinery and suitable maintained dependencies. Do not implement another IRI
parser, arbitrary-precision number implementation or parallel datatype engine.
Keep the core independent of RDF graph models, Datalog, storage, Python, Node,
network access and private Legra code. Dependency selection must remain acyclic.

Reuse must preserve meaning. An `xsd:anyURI` lexical value is not necessarily
an absolute IRI. An IRI parser must not impose extra constraints on that datatype.
OWL-specific real/rational policies and reference-engine behavior must not be
relabelled as universal XSD semantics.

## Lexical form and interpreted values

**VALUE-01 — Coupled checked interpretation.** A successful interpretation
retains the exact selected datatype, original lexical form and a consistent
typed Rust value or explicitly lazy value view. Private fields and checked
constructors prevent contradictory selectors, text and cached payloads. The
core operations must distinguish validation, interpretation and requested
canonicalization.

A lazy view records which checks have completed. Pending conversion or resource
checks cannot be presented as a completed interpreted value.

For example, interpreting `001` as `xsd:integer` retains `001` and yields exact
integer value 1. Interpreting `1` yields that same integer value with different
lexical provenance. These examples describe intended behavior, not a shipped API.

**VALUE-02 — Preserve the RDF lexical form.** Original lexical text means the
decoded RDF lexical character sequence. It is distinct from source-document
quotes, escapes and byte spans, which belong to a parser's source provenance.
Do not trim, normalize Unicode, replace spelling with a canonical representation
or apply XML Schema pre-lexical whitespace processing implicitly. XML validation
preprocessing is an explicit operation with its own contract.

**VALUE-03 — Distinct equality relations.** Exact lexical identity, RDF term
identity, datatype value identity, mathematical equality and ordering are named
separate operations. RDF term identity remains an RDF-model responsibility.
Do not provide a blanket union `Eq`/`Hash` contract that silently substitutes
one relation for another. Signed zero, NaN, primitive numeric spaces, timezone
information and partially ordered duration/calendar values retain all information
required by the selected relation. Canonical output is an explicitly requested
operation and does not overwrite lexical provenance.

**VALUE-04 — Checked transport.** Semantic data supports format-neutral Serde
with JSON and binary regressions. Decoding recomputes or validates the
interpretation through the same invariant-enforcing constructor. Untrusted
cached values cannot bypass validation. Outer decoders own allocation limits
before callbacks and exact frame/EOF consumption; generic `Deserialize` success
alone does not prove that a binary frame had no trailing bytes.

**VALUE-05 — Exact values and typed refusals.** Use exact representations where
the datatype requires them. Host `i64`/`f64` convenience conversions cannot silently
truncate, round at a different precision or erase timezone/signed-zero state.
Lexical invalidity, out-of-range values, unsupported operations, representation
limits and resource exhaustion remain distinguishable. A resource refusal is not
evidence that an RDF literal is ill-typed or its graph inconsistent.

## Borrowed, static, owned and streaming access

**MEM-01 — Borrowed lexical text.** APIs support caller-owned `&str` with a
lifetime tied to its input and borrow without cloning lexical bytes. Ownership
is not fixed to `String`. Public views must work with bounded borrowed or shared
text, and owning conversion is explicit. `Cow<'a, str>` or an equivalent checked
borrowed/owned interface is a candidate, not a mandated final API.

**MEM-02 — Static and constant data.** `&'static str` is supported without
ownership conversion. Datatype identifiers and finite metadata support `const`
declarations where Rust permits them. Known literals may use validated static
construction where implemented. Static storage duration alone is not proof of
lexical validity. Compile-time lexical validation is specified and tested per
supported constructor; arbitrary-precision runtime conversion is not advertised
as a general `const` operation.

**MEM-03 — Precise zero-copy guarantees.** Zero-copy lexical access means that
the operation does not clone the original lexical bytes. It does not promise
allocation-free arbitrary-precision numbers, binary decoding or every transformed
value. Each public operation states which bytes it borrows and which buffers or
values it may allocate. String-valued identity mappings should expose borrowed
value views when their contracts permit them.

An explicit borrow-only API fails when decoding or transformation requires
ownership. An owning or caller-buffer API permits that allocation deliberately.
A borrowed Serde path is used only when the decoder lends a valid input slice;
escaped JSON strings and non-borrowing binary decoders must not receive an
impossible universal zero-copy promise.

**MEM-04 — Parser integration.**
[`rdf-winnow`](https://github.com/legra-ai/rdf-winnow) and other parsers can use
the shared catalog, value types and explicitly selected validators. Generic
parser infrastructure such as `winnow` and `winnow-tokio` stays independent of
XSD semantics. A stable, contiguous, decoded input slice can be borrowed;
escape decoding or fragmented input uses an explicit caller-buffer/owned path.
An event parser must not return references into a buffer it will invalidate.

RDF syntax validity and datatype validity remain separate results. A syntactically
valid RDF literal can have an invalid lexical form for its datatype. Parsing
must preserve that literal when the selected syntax permits it; validation and
reasoning subsequently apply the selected datatype semantics.

**MEM-05 — Bounded on-demand execution.** Graph and dictionary cardinality never
determine the core's retained memory. Consumers can supply lexical data on demand
through borrowed views or bounded incremental processing. The core does not
hydrate graph relations or require every literal to be converted eagerly.
Incremental validators specify state limits, chunk-boundary handling, UTF-8
ownership and the completion/EOF condition. Operations needing a complete
bounded lexical value or materialized result state that requirement explicitly;
they do not claim unrestricted streaming conversion.

Input bytes, numeric digits, nesting, temporary storage and retained converted
values have explicit applicable budgets. Consumers meter aggregate work and
memory across values; a per-literal cap alone is not a process-memory bound.
Cancellation, I/O errors and incomplete reads invalidate completion. Pure datatype
code performs no filesystem or network I/O; adapters own asynchronous access.

## Compatibility and integration

**COMPAT-01 — Additive Cargo feature.** An optional `rdflib-compat` feature may
compile explicit RDFLib-compatible interpretation APIs. Standard constructors
retain identical semantics with default features, this feature and
`--all-features`. Cargo feature unification must not silently change another
consumer's standard behavior.

**COMPAT-02 — Explicit versioned selection.** Callers select a supported
compatibility profile per operation or interpreter instance. The profile records
the applicable reference version and conversion semantics. Multiple profiles can
coexist without global state. Unsupported profiles fail explicitly.

**COMPAT-03 — Honest compatibility values.** Compatibility interpretation retains
its policy and original lexical form. It cannot use a permissive conversion to
construct a value falsely certified as valid standard XSD lexical input. Reuse
shared low-level number/text machinery while keeping differing admission and
comparison policies explicit. Compatibility fixtures are tested separately from
standard conformance fixtures. No feature is advertised as implemented until
its actual behavior and reference scope are qualified.

**INT-01 — Shared ownership.** The dependency boundary is:

| Component | Responsibility |
| --- | --- |
| `xsd-datatypes` | Shared XSD datatype identities, mappings, checked values and declared operations. |
| `rdf-structural-model` | RDF literal representation, language/direction metadata and exact term identity. |
| `rdf-reasoning` | RDF 1.1/1.2 recognition maps, RDF-specific datatypes, semantic rules and RDF/OWL policy. |
| `inference-engine` | Bounded storage access, joins, recursion, orchestration and rule execution. |
| Parser crates | Syntax, escapes, tokenization, source provenance and explicit validation entry points. |
| Legra and turbo consumers | Backend adapters, application integration and selected semantic profiles. |

Language strings, RDF XML/HTML/JSON datatype rules and graph consistency do not
become XSD types merely because they share helpers. Private storage identities,
wire formats and evaluation implementations stay in their owning consumers.

**INT-02 — Single implementation.** Consumers delegate standard datatype
operations to the shared crate and remove displaced duplicate implementations
within the authorized extraction scope. Generic dependencies and borrowed
representations remain reusable across RDF 1.1, RDF 1.2, OWL and parsers.
Adding a helper does not automatically expand an engine's recognition map or
establish complete entailment, consistency or SHACL support.

## Required evidence

Every implemented requirement has meaningful executable regressions and a named
coverage record. Required evidence includes:

- Applicable extracted source tests and licensed fixtures, exact lexical
  preservation, checked construction and text/binary nested round trips.
- Boundary lexical forms, derived integer ranges, rounding, NaN/signed zeros,
  calendar/timezone cases and explicit partial-comparison behavior where supported.
- Invalid cached-payload/selector rejection and decoder framing/allocation limits.
- Borrowed/static views retaining pointer identity; allocation assertions for
  APIs that promise no copying; owning views surviving the original input scope.
- Compile-fail lifetime tests and static/const constructor acceptance/refusal.
- Chunk-boundary and late EOF/cancellation/resource failures; large-value tests
  measured against stated memory bounds without collecting a graph of values.
- Independent RDF 1.1 and RDF 1.2 profile tests, recognition-map tests and
  explicit preservation of opaque encountered datatypes.
- Default, compatibility-only where meaningful, no-default and all-feature
  tests proving invariant standard API behavior and explicit compatibility scope.
- Consumer tests through actual parser and storage adapters; private consumers
  are integrated without moving private implementation into this repository.
- Checkout and extracted-package tests, licenses, exact source identity and the
  existing shared tested-main release pipeline before a publication claim.

Published conformance statements list supported datatypes, operations, profiles,
resource qualifications and remaining gaps. A datatype selector, requirement
document or successful round trip does not certify complete XSD/RDF semantics.
