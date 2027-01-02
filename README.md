# xsd-datatypes

[![CI](https://github.com/legra-ai/xsd-datatypes/actions/workflows/ci.yml/badge.svg)](https://github.com/legra-ai/xsd-datatypes/actions/workflows/ci.yml)
[![Documentation](https://img.shields.io/badge/docs-GraphArch-blue)](https://legra-ai.github.io/xsd-datatypes/)

Shared XML Schema datatype definitions, lexical mappings and checked values for
Rust, designed for reuse by RDF parsers, semantic libraries and execution engines.

## Project status

This source implements 39 XSD datatypes with checked lexical mappings,
original spelling, typed values and checked JSON/binary serialization.
The canonical forms of XSD 1.1 of the decimal, integer, calendar and duration
datatypes are made on request, and leave the original spelling as it is.
The [published releases](https://crates.io/crates/xsd-datatypes) have version-specific coverage; consult the coverage file at the installed version’s Git tag.
See [implemented coverage and limits](docs/coverage.md) for the precise scope.

```rust
use xsd_datatypes::{XsdBooleanValue, XsdStringDatatype, XsdNumericDatatype};

let flag = XsdBooleanValue::parse_lexical("1")?;
assert!(flag.value());
assert_eq!(flag.lexical(), "1");

let input = String::from("item");
let name = XsdStringDatatype::NcName.borrow_lexical(&input)?;
assert_eq!(name.value().as_ptr(), input.as_ptr()); // borrows the original bytes

let number = XsdNumericDatatype::Integer.borrow_lexical("001")?;
assert_eq!(number.lexical(), "001"); // original spelling, with an exact value
# Ok::<(), Box<dyn std::error::Error>>(())
```

The implementation reuses tested public machinery from
[`rdf-reasoning` 2.20.0](https://github.com/legra-ai/rdf-reasoning/tree/4f6bf65b811621aeda3e5f9183826c9372204aa3).
The crate has no RDF graph, Datalog, storage or runtime dependency.
RDF callers select their RDF 1.1 or RDF 1.2 recognition map separately.

- [Coverage](docs/coverage.md): supported operations, tests and remaining gaps.
- [Requirements](docs/requirements.md): the complete project target.
- [Architecture](docs/decisions/0001-shared-datatype-boundary.md): ownership and dependency direction.

See [Contributing](CONTRIBUTING.md) for documentation builds and maintenance.

## License

Licensed under either [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your
option. Copyright DataRoad Inc, Delaware, USA, trading as Legra.
