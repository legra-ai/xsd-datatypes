//! Checked XSD binary interpretation with distinct primitive datatype domains.
mod lexical;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::hash::{Hash, Hasher};

/// Maximum original UTF-8 lexical bytes in one interpreted XSD binary literal.
pub const XSD_BINARY_MAX_BYTES: usize = 1_048_576;

/// A binary lexical or resource refusal; resource errors do not prove ill-typedness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum XsdBinaryError {
    /// The raw input does not match the selected XSD binary lexical grammar.
    InvalidLexical,
    /// Original input exceeds [`XSD_BINARY_MAX_BYTES`].
    InputTooLarge,
}

impl fmt::Display for XsdBinaryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidLexical => "invalid XSD binary lexical form",
            Self::InputTooLarge => "XSD binary input byte limit exceeded",
        })
    }
}
impl std::error::Error for XsdBinaryError {}

enum Encoding {
    Hex,
    Base64,
}

#[derive(Debug, Clone)]
struct BinaryValue {
    // bounded: the original UTF-8 lexical input has the public per-literal cap.
    lexical: String,
    // bounded: decoded octets never exceed the capped encoded input's byte count.
    octets: Vec<u8>,
}
impl BinaryValue {
    fn parse(lexical: &str, encoding: Encoding) -> Result<Self, XsdBinaryError> {
        if lexical.len() > XSD_BINARY_MAX_BYTES {
            return Err(XsdBinaryError::InputTooLarge);
        }
        // bounded: capped input; two hex digits give one octet, and four base64 ones three.
        let mut octets = Vec::with_capacity(match encoding {
            Encoding::Hex => lexical.len() / 2,
            Encoding::Base64 => lexical.len() / 4 * 3,
        });
        let append = |read: &[u8]| octets.extend_from_slice(read);
        match encoding {
            Encoding::Hex => lexical::Lexical::hex(lexical, append)?,
            Encoding::Base64 => lexical::Lexical::base64(lexical, append)?,
        }
        Ok(Self {
            lexical: lexical.to_owned(),
            octets,
        })
    }
}
impl PartialEq for BinaryValue {
    fn eq(&self, other: &Self) -> bool {
        self.octets == other.octets
    }
}
impl Eq for BinaryValue {}
impl Hash for BinaryValue {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.octets.hash(state);
    }
}

/// A checked `xsd:hexBinary` value with original lexical spelling retained.
///
/// Pairs of ASCII hexadecimal digits map to octets. The empty string is valid;
/// raw whitespace and odd digit counts are invalid. Equality and hashing use
/// octets, so hexadecimal letter case does not change value identity.
/// This is a distinct primitive domain from [`XsdBase64BinaryValue`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct XsdHexBinaryValue(BinaryValue);
impl XsdHexBinaryValue {
    /// Interpret the exact XSD hexadecimal grammar without schema preprocessing.
    ///
    /// # Errors
    /// Returns [`XsdBinaryError::InvalidLexical`] or the distinct
    /// [`XsdBinaryError::InputTooLarge`] resource refusal. No partial value returns.
    pub fn parse_lexical(lexical: &str) -> Result<Self, XsdBinaryError> {
        BinaryValue::parse(lexical, Encoding::Hex).map(Self)
    }
    /// Whether [`Self::parse_lexical`] accepts a text, without its value.
    ///
    /// This reads the text once and allocates nothing. Use it where only validity matters.
    /// There is no byte limit: a text that is valid here can still exceed
    /// [`XSD_BINARY_MAX_BYTES`].
    ///
    /// # Errors
    /// Returns [`XsdBinaryError::InvalidLexical`], and never
    /// [`XsdBinaryError::InputTooLarge`].
    pub fn check_lexical(lexical: &str) -> Result<(), XsdBinaryError> {
        lexical::Lexical::hex(lexical, |_| {})
    }
    /// Original lexical spelling, independent of semantic equality.
    pub fn lexical(&self) -> &str {
        &self.0.lexical
    }
    /// Decoded octets, without changing the primitive datatype's identity.
    pub fn value(&self) -> &[u8] {
        &self.0.octets
    }
}
impl Serialize for XsdHexBinaryValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.lexical())
    }
}
impl<'de> Deserialize<'de> for XsdHexBinaryValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let lexical = String::deserialize(deserializer)?;
        Self::parse_lexical(&lexical).map_err(serde::de::Error::custom)
    }
}

/// A checked `xsd:base64Binary` value with original lexical spelling retained.
///
/// The raw XSD grammar permits single internal ASCII spaces, including between
/// two terminal padding signs. It rejects edge/repeated spaces, other whitespace,
/// nonalphabet characters, missing or nonterminal padding and nonzero pad bits.
/// Equality and hashing use octets, independent of permitted spacing.
/// Primitive-domain identity is distinct from [`XsdHexBinaryValue`]:
///
/// ```compile_fail
/// use xsd_datatypes::{XsdBase64BinaryValue, XsdHexBinaryValue};
/// let hex = XsdHexBinaryValue::parse_lexical("66").unwrap();
/// let base64 = XsdBase64BinaryValue::parse_lexical("Zg==").unwrap();
/// assert_eq!(hex, base64);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct XsdBase64BinaryValue(BinaryValue);
impl XsdBase64BinaryValue {
    /// Interpret the exact XSD base64 grammar without schema preprocessing.
    ///
    /// # Errors
    /// Returns [`XsdBinaryError::InvalidLexical`] or the distinct
    /// [`XsdBinaryError::InputTooLarge`] resource refusal. No partial value returns.
    pub fn parse_lexical(lexical: &str) -> Result<Self, XsdBinaryError> {
        BinaryValue::parse(lexical, Encoding::Base64).map(Self)
    }
    /// Whether [`Self::parse_lexical`] accepts a text, without its value.
    ///
    /// This reads the text once and allocates nothing. Use it where only validity matters.
    /// There is no byte limit: a text that is valid here can still exceed
    /// [`XSD_BINARY_MAX_BYTES`].
    ///
    /// # Errors
    /// Returns [`XsdBinaryError::InvalidLexical`], and never
    /// [`XsdBinaryError::InputTooLarge`].
    pub fn check_lexical(lexical: &str) -> Result<(), XsdBinaryError> {
        lexical::Lexical::base64(lexical, |_| {})
    }
    /// Original lexical spelling, independent of semantic equality.
    pub fn lexical(&self) -> &str {
        &self.0.lexical
    }
    /// Decoded octets, without changing the primitive datatype's identity.
    pub fn value(&self) -> &[u8] {
        &self.0.octets
    }
}
impl Serialize for XsdBase64BinaryValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.lexical())
    }
}
impl<'de> Deserialize<'de> for XsdBase64BinaryValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let lexical = String::deserialize(deserializer)?;
        Self::parse_lexical(&lexical).map_err(serde::de::Error::custom)
    }
}
