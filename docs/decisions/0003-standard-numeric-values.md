# ADR 0003: Standard numeric values and lexical provenance

`xsd-datatypes` owns the sixteen standard numeric lexical mappings: decimal,
integer, float, double and the twelve integer-derived datatypes. Selectors carry
exact full XSD IRIs; OWL real/rational are outside this catalog. The grammar,
range and target-width conversion contracts follow
[XSD 1.1 Datatypes](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/).

The value-only parser consumes the exact supplied lexical characters without
schema whitespace preprocessing. Decimal/integer conversion is exact and uses
compact exponents. Floating conversion checks the ASCII lexical grammar and
rounds directly to the selected binary32 or binary64 width, nearest with ties
to even. Target-width conversion prevents binary64-to-binary32 double rounding.
Its errors distinguish malformed lexical text, range violations, unsupported
selection and representation overflow. Callers budget input and conversion work
for this low-level parser; it does not impose a new universal byte cap.

`XsdNumericValue` owns checked decimal, float or double primitive identity.
Identity retains the primitive space and floating signed zeros, and uses one
canonical NaN per floating space. It is separate from mathematical equality,
ordering and RDF term identity. Checked JSON and binary transport rejects
non-decimal rational payloads, noncanonical NaN encodings and unknown variants.
The shared membership operation owns standard integer ranges and sign restrictions.

`XsdNumericValue::to_exact` gives the mathematical value, an `XsdExactValue`, for callers
that compare numbers of different value spaces. A binary floating value keeps the value
that it was rounded to. Both zeros are one value, and float and double share their
infinities and NaN. It changes no identity: callers choose which of the two they compare.

`XsdNumericValue::compare` is `<` and `=` of SPARQL: two decimals are compared exactly, and
numbers of different value spaces after promotion to float or double. It never multiplies
out powers that make the answer clear, so enormous exponents cost nothing.

`XsdNumericInterpretation` couples the selected datatype, unchanged lexical text
and computed value. Its lexical storage is a borrowed slice or an owned string;
private construction and checked Serde recompute the value from the selector and
text. Value-only construction does not certify original lexical provenance.
The interpretation applies a 1,048,576-byte limit before conversion or a
crate-owned lexical copy. Resource refusal is distinct from lexical invalidity.
Numeric conversion may allocate even when the original lexical bytes are borrowed.
An owning conversion moves an owned buffer or copies a checked borrow without
reinterpreting or rounding the numeric payload.

Serde carries only datatype and lexical text for an interpretation, and refuses
cached semantic payloads and unknown fields. A lending decoder borrows decoded
text; a decoder requiring owned text allocates it explicitly through the storage
contract. This is not an unconditional borrow-only decoder. Outer framing and
pre-callback allocation limits belong to the caller. The canonical form of a decimal
or integer text is a separate, requested result that leaves the interpretation as it is.
No RDF recognition map, compatibility profile or inference rule is selected.

`rdf-reasoning` owns OWL real/rational membership, finite-only OWL policy,
numeric clauses and diagnostics. Those policies delegate standard numeric
operations to the shared value foundation. Public source regressions and their
requirement markers must follow the extracted implementation; reasoning-specific
regressions exercise the policy boundary in the RDF consumer.
