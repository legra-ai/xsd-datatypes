//! Shared XML character and name productions used by XSD lexical mappings.
use std::fmt;

/// XML 1.1 character membership, reusable on independently decoded UTF-8 fragments.
/// This performs no XML line normalization or RDF datatype-map selection.
pub struct Xml11Characters;
impl Xml11Characters {
    /// Whether this Unicode scalar belongs to XML 1.1 Char.
    pub const fn contains(character: char) -> bool {
        matches!(character, '\u{1}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
    }
    /// Validate a borrowed decoded UTF-8 fragment with no allocation or copying.
    /// The caller owns UTF-8 chunk decoding and accumulation of global offsets.
    /// # Errors
    /// Returns the first invalid character and its fragment-relative byte offset.
    pub fn validate(lexical: &str) -> Result<(), Xml11CharacterError> {
        for (byte_offset, character) in lexical.char_indices() {
            if !Self::contains(character) {
                return Err(Xml11CharacterError {
                    byte_offset: u64::try_from(byte_offset).expect("UTF-8 offsets fit in u64"),
                    character,
                });
            }
        }
        Ok(())
    }
}

/// XML 1.1 name productions shared by XSD string types and XML callers.
pub struct Xml11Name;
impl Xml11Name {
    /// Whether a character starts a non-colonized XML 1.1 name.
    pub fn name_start(c: char) -> bool {
        c == '_'
            || c.is_ascii_alphabetic()
            || matches!(u32::from(c),
            0xc0..=0xd6 | 0xd8..=0xf6 | 0xf8..=0x2ff | 0x370..=0x37d | 0x37f..=0x1fff |
            0x200c..=0x200d | 0x2070..=0x218f | 0x2c00..=0x2fef | 0x3001..=0xd7ff |
            0xf900..=0xfdcf | 0xfdf0..=0xfffd | 0x10000..=0xeffff)
    }
    /// Whether a character continues a non-colonized XML 1.1 name.
    pub fn name_char(c: char) -> bool {
        Self::name_start(c)
            || c.is_ascii_digit()
            || matches!(c, '-' | '.' | '\u{b7}')
            || matches!(u32::from(c), 0x300..=0x36f | 0x203f..=0x2040)
    }
    /// Check a complete nonempty XML 1.1 NCName without allocating.
    pub fn ncname(text: &str) -> bool {
        let mut chars = text.chars();
        chars.next().is_some_and(Self::name_start) && chars.all(Self::name_char)
    }
}

/// One invalid XML 1.1 character in an XSD lexical fragment.
///
/// The source literal identity and fragment's global offset remain caller-owned.
/// Checked deserialization rejects reports whose character is valid XML 1.1.
/// An offset alone cannot certify an external literal or graph assertion.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "LexicalErrorInput")]
pub struct Xml11CharacterError {
    byte_offset: u64,
    character: char,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct LexicalErrorInput {
    byte_offset: u64,
    character: char,
}

impl Xml11CharacterError {
    /// Byte offset of the first invalid character in the supplied UTF-8 fragment.
    #[must_use]
    pub const fn byte_offset(&self) -> u64 {
        self.byte_offset
    }

    /// The invalid Unicode scalar; UTF-8 decoding validity is checked by the caller.
    #[must_use]
    pub const fn character(&self) -> char {
        self.character
    }
}

impl TryFrom<LexicalErrorInput> for Xml11CharacterError {
    type Error = &'static str;

    fn try_from(input: LexicalErrorInput) -> Result<Self, Self::Error> {
        if Xml11Characters::contains(input.character) {
            return Err("XML 1.1 character error requires an invalid XML 1.1 character");
        }
        Ok(Self {
            byte_offset: input.byte_offset,
            character: input.character,
        })
    }
}

impl fmt::Display for Xml11CharacterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "invalid XML 1.1 character U+{:04X} at lexical byte {}",
            self.character as u32, self.byte_offset
        )
    }
}

impl std::error::Error for Xml11CharacterError {}
