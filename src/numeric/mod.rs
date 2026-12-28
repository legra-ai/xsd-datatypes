//! Standard numeric lexical/value mappings extracted from the shared RDF library.
mod exact;
mod floating;
mod interpretation;
mod lexical;
mod order;
mod selector;
mod text;
mod value;
pub use exact::XsdExactValue;
pub use interpretation::{
    NumericInterpretationError, XSD_NUMERIC_INTERPRETATION_MAX_BYTES, XsdNumericInterpretation,
};
pub use lexical::NumericLexicalError;
pub use selector::XsdNumericDatatype;
pub use value::XsdNumericValue;
