//! Shared XML Schema numeric lexical mapping, independent of RDF storage.
use super::text::NumberText;
use crate::{XsdNumericDatatype, XsdNumericValue};
use std::fmt;

/// Failure to interpret a literal under a selected numeric datatype.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NumericLexicalError {
    /// The spelling violates the selected XML Schema lexical grammar.
    InvalidLexicalForm,
    /// A grammatically valid integer is outside its declared datatype's range.
    OutOfRange,
    /// Lexical interpretation is not supported for the selected datatype.
    UnsupportedDatatype,
    /// The normalized value exceeds the compact signed-exponent representation.
    RepresentationOverflow,
}

impl fmt::Display for NumericLexicalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidLexicalForm => "invalid XML Schema numeric lexical form",
            Self::OutOfRange => "integer value outside declared datatype range",
            Self::UnsupportedDatatype => "lexical interpretation unsupported for selected datatype",
            Self::RepresentationOverflow => "numeric exponent exceeds supported representation",
        })
    }
}
impl std::error::Error for NumericLexicalError {}

impl XsdNumericDatatype {
    /// Interpret an XML Schema numeric lexical form at its declared precision.
    ///
    /// Consumes the exact lexical form without XML Schema whitespace preprocessing.
    /// Surrounding/internal whitespace and Unicode digits are invalid grammar.
    /// Integer/decimal parsing is exact and forbids
    /// exponent notation. Float/double accept decimal/scientific notation plus
    /// INF, +INF, -INF and NaN. They round directly to binary32/binary64 using
    /// nearest, ties-to-even, including signed zeros, subnormals and infinities.
    /// Source literal identity/spelling remains caller-owned.
    ///
    /// Allocation scales with one lexical value, never a graph; callers own
    /// input size/decoder budgets. Fixed-range integers are never truncated.
    ///
    /// # Errors
    /// Rejects unsupported selectors, invalid grammar, derived range violations
    /// and compact representation overflow as distinct typed errors.
    pub fn parse_lexical(self, lexical: &str) -> Result<XsdNumericValue, NumericLexicalError> {
        if matches!(self, Self::Float | Self::Double) {
            return self.parse_floating(lexical);
        }
        // The range is decided from the text, before any number is built.
        let text = self.number_text(lexical)?;
        text.to_value(lexical)
    }

    /// Whether [`Self::parse_lexical`] accepts a text, without its value.
    ///
    /// This reads the text once, builds no number and allocates nothing, so a number may
    /// have any length. Use it where only validity matters. There is no byte limit either:
    /// a text that is valid here can still exceed
    /// [`crate::XSD_NUMERIC_INTERPRETATION_MAX_BYTES`].
    ///
    /// # Errors
    /// The error of [`Self::parse_lexical`]: invalid grammar, or a derived range violation.
    pub fn check_lexical(self, lexical: &str) -> Result<(), NumericLexicalError> {
        if matches!(self, Self::Float | Self::Double) {
            return Self::floating_grammar(lexical)
                .then_some(())
                .ok_or(NumericLexicalError::InvalidLexicalForm);
        }
        self.number_text(lexical).map(|_| ())
    }

    pub(super) fn number_text(self, lexical: &str) -> Result<NumberText, NumericLexicalError> {
        let text = NumberText::scan(lexical.bytes(), self == Self::Decimal)
            .ok_or(NumericLexicalError::InvalidLexicalForm)?;
        if !self.admits(&text) {
            return Err(NumericLexicalError::OutOfRange);
        }
        Ok(text)
    }
}
