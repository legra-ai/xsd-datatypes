//! Checked borrowed string interpretation, with no source-byte copy.
use crate::{XsdStringDatatype, XsdStringError};
use serde::{Deserialize, Deserializer, Serialize};

/// A checked string-family interpretation borrowing the original lexical text.
///
/// The selected datatype is retained; value access borrows those same bytes.
/// Construction performs no allocation. Serde borrows only when the decoder
/// lends a decoded string: escaped JSON requiring a new buffer is refused.
/// Use the owning family APIs when the input cannot be borrowed.
/// This type supplies no blanket equality across lexical and value relations.
///
/// ```
/// use xsd_datatypes::XsdStringDatatype;
/// let text = String::from("item");
/// let value = XsdStringDatatype::NcName.borrow_lexical(&text).unwrap();
/// assert_eq!(value.value().as_ptr(), text.as_ptr());
/// ```
///
/// ```compile_fail
/// use xsd_datatypes::XsdStringDatatype;
/// let value;
/// {
///     let text = String::from("item");
///     value = XsdStringDatatype::NcName.borrow_lexical(&text).unwrap();
/// }
/// assert_eq!(value.value(), "item");
/// ```
#[derive(Clone, Copy, Debug, Serialize)]
pub struct XsdStringRef<'a> {
    datatype: XsdStringDatatype,
    lexical: &'a str,
}

impl<'a> XsdStringRef<'a> {
    /// Check the selected lexical space and retain a borrow of the original input.
    /// # Errors
    /// Returns the same lexical or size refusal as the owning string mapper.
    pub fn parse_lexical(
        datatype: XsdStringDatatype,
        lexical: &'a str,
    ) -> Result<Self, XsdStringError> {
        datatype.validate_lexical(lexical)?;
        Ok(Self { datatype, lexical })
    }
    /// The exact datatype that admitted this lexical form.
    pub const fn datatype(self) -> XsdStringDatatype {
        self.datatype
    }
    /// Original decoded lexical bytes, without copying or preprocessing.
    pub const fn lexical(self) -> &'a str {
        self.lexical
    }
    /// Interpreted character sequence, borrowing the same original bytes.
    pub const fn value(self) -> &'a str {
        self.lexical
    }
}
impl XsdStringDatatype {
    /// Interpret borrowed string-family text without allocating or copying it.
    /// # Errors
    /// Returns the same lexical or size refusal as [`Self::parse_lexical`].
    pub fn borrow_lexical(self, lexical: &str) -> Result<XsdStringRef<'_>, XsdStringError> {
        XsdStringRef::parse_lexical(self, lexical)
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BorrowedWire<'a> {
    datatype: XsdStringDatatype,
    #[serde(borrow)]
    lexical: &'a str,
}
impl<'de: 'a, 'a> Deserialize<'de> for XsdStringRef<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = BorrowedWire::deserialize(deserializer)?;
        Self::parse_lexical(wire.datatype, wire.lexical).map_err(serde::de::Error::custom)
    }
}
