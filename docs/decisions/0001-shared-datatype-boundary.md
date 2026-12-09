# ADR 0001: Shared XSD datatype semantics and lexical ownership

Status: Accepted architecture requirements; implementation coverage is separate.

## Decision

`xsd-datatypes` owns reusable [XML Schema datatype semantics](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/):
datatype identities, lexical mappings, checked values and explicitly defined
value operations. The crate is independent of RDF graph models, Datalog,
execution backends and private Legra code. Shared IRI, serialization and numeric
dependencies supply their own checked capabilities.

An interpretation binds its selected datatype, unchanged lexical provenance and
validated value together. Checked constructors and checked deserialization own
the invariant. Canonical spelling is an explicit result, not a replacement for
the original lexical form. Lexical identity, RDF term identity, datatype value
identity, mathematical equality and ordering have separate contracts.

Lexical access supports borrowed, static and owned text. A zero-copy guarantee
identifies the bytes that are borrowed; it does not imply that every converted
value requires no allocation. Borrow-only operations refuse required ownership;
owning and caller-buffer operations permit allocation explicitly. Static text
does not imply compile-time lexical validation. Streaming consumers retain
bounded state and require successful completion of every necessary read.

The optional `rdflib-compat` Cargo feature includes explicit compatibility APIs.
Features do not change standard constructor semantics. Callers select the
supported versioned compatibility policy per operation or instance; checked
standard values cannot be forged through permissive compatibility parsing.

RDF callers select [RDF 1.1](https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/)
or [RDF 1.2](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/)
semantics and their recognized datatype map explicitly. `rdf-reasoning` owns
those maps, RDF-only datatype semantics and inference rules.
`rdf-structural-model` owns RDF literal structure and exact term identity.
Parsers own syntax and source provenance; `inference-engine` and application
adapters own execution, storage and publication. Language/direction metadata
and graph consistency do not become XSD-core responsibilities.

## Rationale and consequences

One shared implementation gives parsers and engines the same standard lexical
and value operations without importing graph storage or a reasoning runtime.
Preserved lexical provenance supports exact RDF identity and faithful output
while typed values support declared semantic operations. Explicit comparison
and profile contracts prevent host-language equality or feature unification from
silently changing RDF meaning.

Input, conversion and aggregate retention limits are explicit. Resource and
unsupported-operation refusals are distinct from lexical invalidity. Consumers
do not convert incomplete reads or resource errors into consistency or negative
entailment claims. Implemented requirements and consumer integration are proved
by the [requirements acceptance criteria](../requirements.md#required-evidence);
the architecture itself is not a capability or conformance claim.
