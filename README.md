# xsd-datatypes

[![CI](https://github.com/legra-ai/xsd-datatypes/actions/workflows/ci.yml/badge.svg)](https://github.com/legra-ai/xsd-datatypes/actions/workflows/ci.yml)
[![Documentation](https://img.shields.io/badge/docs-GraphArch-blue)](https://legra-ai.github.io/xsd-datatypes/)

Shared XML Schema datatype definitions, lexical mappings and checked values for
Rust, designed for reuse by RDF parsers, semantic libraries and execution engines.

## Project status

This repository currently records the requirements and architecture. It does not
contain a Rust implementation or a published crate. A documented requirement is
not a claim of implemented support.

- [Requirements](docs/requirements.md): semantics, lexical/value representation,
  borrowed/static/owned text, streaming, compatibility and acceptance criteria.
- [Architecture](docs/decisions/0001-shared-datatype-boundary.md): ownership and
  dependency direction.

The implementation is to extract and reuse the tested shared datatype machinery
in [rdf-reasoning](https://github.com/legra-ai/rdf-reasoning), preserving its
applicable tests and standard-specific distinctions. Consumers adopt the shared
implementation through their own explicit semantic and storage contracts.

See [Contributing](CONTRIBUTING.md) for documentation builds and maintenance.

## License

Licensed under either [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your
option. Copyright DataRoad Inc, Delaware, USA, trading as Legra.
