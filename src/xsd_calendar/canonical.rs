//! The canonical form of a calendar value.
use super::{XsdCalendarValue, lexical::Lexical};
use crate::canonical::CanonicalForm;
use std::{borrow::Cow, fmt};

impl CanonicalForm for XsdCalendarValue {
    fn original(&self) -> &str {
        &self.lexical
    }
    fn write_form<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        Lexical::parse(&self.lexical, self.datatype)
            .expect("the text was checked when the value was made")
            .write_canonical(out)
    }
}

impl XsdCalendarValue {
    /// The canonical form, as the canonical mappings of XSD 1.1 (appendix E.3.6) have it.
    ///
    /// The value is written with the date and time that it has, in the time zone that it
    /// has: nothing is moved to UTC.
    ///
    /// - A time zone offset of zero is `Z`, also if it was written `+00:00` or `-00:00`.
    ///   Every other offset stays, as `+05:30` or `-14:00`. A value without a time zone
    ///   gets none.
    /// - The fraction of the second has no zeros at its end, and no point if nothing is
    ///   left: `10:20:30.500` is `10:20:30.5`, and `10:20:30.0` is `10:20:30`.
    /// - `24:00:00` of `xsd:dateTime` and `xsd:dateTimeStamp` is `00:00:00` of the next
    ///   day, which can be in the next month or year. `24:00:00` of `xsd:time` is
    ///   `00:00:00`: a time has no day.
    /// - The year has at least four digits. The year zero is `0000`, also if it was written
    ///   `-0000`.
    ///
    /// The canonical form is not a key for equality. `12:00:00Z` and `13:00:00+01:00` are
    /// equal times in XML Schema, and [`Self::compare`] says so, but each keeps its own
    /// canonical form, because the offset stays. The form does not say which datatype the
    /// value has either.
    ///
    /// This borrows the original text if that is the canonical form already, and allocates
    /// one text otherwise. The original text of the value does not change. The form is one
    /// character longer than the text if the next year has one more digit, so the form of
    /// a text at [`crate::XSD_CALENDAR_MAX_BYTES`] can be above that limit.
    #[must_use]
    pub fn canonical_lexical(&self) -> Cow<'_, str> {
        self.borrowed_or_written()
    }

    /// Write the canonical form of [`Self::canonical_lexical`].
    ///
    /// This builds no number and allocates nothing, and its time is in proportion to the
    /// length of the original text.
    ///
    /// # Errors
    /// Only the error of the writer.
    pub fn write_canonical(&self, out: &mut impl fmt::Write) -> fmt::Result {
        self.write_form(out)
    }
}
