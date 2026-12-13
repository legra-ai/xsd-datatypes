//! Checked lexical provenance bound to a selected numeric mapping.
use crate::{NumericLexicalError, XsdNumericDatatype, XsdNumericValue};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{borrow::Cow, fmt};

/// Maximum original UTF-8 bytes retained by one checked numeric interpretation.
/// Low-level value-only parsing is caller-budgeted and has no fixed byte cap.
pub const XSD_NUMERIC_INTERPRETATION_MAX_BYTES: usize = 1_048_576;

/// Interpretation refusal, distinguishing resource limits from lexical mapping errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum NumericInterpretationError {
    /// Original UTF-8 input exceeds the interpretation's byte cap.
    InputTooLarge,
    /// Selected lexical grammar, range or compact representation refused the input.
    Lexical(NumericLexicalError),
}
impl fmt::Display for NumericInterpretationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputTooLarge => {
                f.write_str("XSD numeric interpretation input byte limit exceeded")
            }
            Self::Lexical(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for NumericInterpretationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InputTooLarge => None,
            Self::Lexical(error) => Some(error),
        }
    }
}

/// Selected datatype, original lexical spelling and a consistent interpreted value.
///
/// The lexical storage is borrowed or explicitly owned. Borrowing does not copy
/// its bytes; exact numeric conversion may allocate. Checked Serde recomputes the
/// value from datatype and lexical text and refuses cached payloads/unknown fields.
/// A lending decoder can borrow text; escaped JSON or non-lending decoders may
/// allocate lexical storage. Outer decoders own allocation limits and framing.
/// This type defines no blanket equality across provenance and value relations.
///
/// ```compile_fail
/// use xsd_datatypes::XsdNumericDatatype;
/// let result;
/// {
///     let input=String::from("01");
///     result=XsdNumericDatatype::Integer.borrow_lexical(&input).unwrap();
/// }
/// assert_eq!(result.lexical(),"01");
/// ```
#[derive(Clone, Debug)]
pub struct XsdNumericInterpretation<'a> {
    datatype: XsdNumericDatatype,
    // bounded: one checked original lexical string, at most the interpretation cap.
    lexical: Cow<'a, str>,
    value: XsdNumericValue,
}
impl<'a> XsdNumericInterpretation<'a> {
    /// Interpret borrowed or caller-owned lexical text without changing its spelling.
    /// # Errors
    /// Returns resource refusal before parsing oversized input, or a mapping error.
    pub fn try_new(
        datatype: XsdNumericDatatype,
        lexical: Cow<'a, str>,
    ) -> Result<Self, NumericInterpretationError> {
        if lexical.len() > XSD_NUMERIC_INTERPRETATION_MAX_BYTES {
            return Err(NumericInterpretationError::InputTooLarge);
        }
        let value = datatype
            .parse_lexical(&lexical)
            .map_err(NumericInterpretationError::Lexical)?;
        Ok(Self {
            datatype,
            lexical,
            value,
        })
    }
    /// The exact selected datatype, including derived integer selectors.
    pub const fn datatype(&self) -> XsdNumericDatatype {
        self.datatype
    }
    /// Original decoded lexical spelling.
    pub fn lexical(&self) -> &str {
        &self.lexical
    }
    /// The checked primitive numeric identity, distinct from lexical identity.
    pub const fn value(&self) -> &XsdNumericValue {
        &self.value
    }
    /// Own lexical storage, moving an owned buffer or copying the checked borrow.
    /// Numeric payloads move without conversion or rounding.
    pub fn into_owned(self) -> XsdNumericInterpretation<'static> {
        XsdNumericInterpretation {
            datatype: self.datatype,
            lexical: Cow::Owned(self.lexical.into_owned()),
            value: self.value,
        }
    }
}
impl XsdNumericDatatype {
    /// Check borrowed lexical text and retain its original bytes without copying.
    /// Numeric conversion may allocate. Static strings use the same runtime checks.
    /// # Errors
    /// Returns the interpretation byte refusal or the selected mapping error.
    pub fn borrow_lexical(
        self,
        lexical: &str,
    ) -> Result<XsdNumericInterpretation<'_>, NumericInterpretationError> {
        XsdNumericInterpretation::try_new(self, Cow::Borrowed(lexical))
    }
    /// Check input and retain an owned copy of its original lexical spelling.
    /// # Errors
    /// Checks the input cap and mapping before making the lexical copy.
    pub fn interpret(
        self,
        lexical: &str,
    ) -> Result<XsdNumericInterpretation<'static>, NumericInterpretationError> {
        self.borrow_lexical(lexical)
            .map(XsdNumericInterpretation::into_owned)
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire<'a> {
    datatype: XsdNumericDatatype,
    #[serde(borrow)]
    lexical: Cow<'a, str>,
}
impl Serialize for XsdNumericInterpretation<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Wire {
            datatype: self.datatype,
            lexical: Cow::Borrowed(self.lexical()),
        }
        .serialize(serializer)
    }
}
impl<'de: 'a, 'a> Deserialize<'de> for XsdNumericInterpretation<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = Wire::deserialize(deserializer)?;
        Self::try_new(wire.datatype, wire.lexical).map_err(serde::de::Error::custom)
    }
}
