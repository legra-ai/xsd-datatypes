//! The canonical form of a value that keeps its original text.
use std::{borrow::Cow, fmt};

/// Compares what is written with a text, without a copy of either.
struct Comparison<'a> {
    rest: &'a str,
    same: bool,
}
impl fmt::Write for Comparison<'_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        match self.rest.strip_prefix(text) {
            Some(rest) if self.same => self.rest = rest,
            _ => self.same = false,
        }
        Ok(())
    }
}

/// A value with its original text, which can write its canonical form.
pub(crate) trait CanonicalForm {
    /// The text that the value was read from.
    fn original(&self) -> &str;

    /// Write the canonical form. The only error is that of the writer.
    fn write_form<W: fmt::Write>(&self, out: &mut W) -> fmt::Result;

    /// The original text if it is the canonical form, and else a new text.
    fn borrowed_or_written(&self) -> Cow<'_, str> {
        let original = self.original();
        let mut comparison = Comparison {
            rest: original,
            same: true,
        };
        if self.write_form(&mut comparison).is_ok() && comparison.same && comparison.rest.is_empty()
        {
            return Cow::Borrowed(original);
        }
        // bounded: the canonical form of one value with a capped original text.
        let mut text = String::with_capacity(original.len());
        self.write_form(&mut text)
            .expect("a String takes every text");
        Cow::Owned(text)
    }
}

/// The same character many times, without a text of that length.
pub(crate) struct Repeated(pub(crate) char, pub(crate) usize);
impl Repeated {
    pub(crate) fn write<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        (0..self.1).try_for_each(|_| out.write_char(self.0))
    }
}
