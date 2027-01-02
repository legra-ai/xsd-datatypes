//! The canonical form of a decimal or an integer, made from its text.
use crate::{NumericLexicalError, XsdNumericDatatype, XsdNumericInterpretation};
use std::{borrow::Cow, fmt};

/// A checked text of `xsd:decimal` or of an integer datatype, ready to be written in its
/// canonical form, as `decimalCanonicalMap` of XSD 1.1 has it.
///
/// The form has no `+` and no zeros before the number. A number without a fraction has no
/// point: `1.0` is written `1`. Otherwise there is at least one digit before the point and
/// there are no zeros at the end: `.50` is written `0.5`. Zero is `0`, whatever its sign.
///
/// The form is made from the text and not from the value. No number is built, so the text
/// may have any length, and the original spelling stays with the caller. There is no
/// canonical form of an [`crate::XsdNumericValue`] without its text: a value can be made
/// with a power of ten whose digits have no bound, so that needs a limit set by the caller.
///
/// The form is not a key for equality. It does not say which datatype the text has:
/// `1.0` of `xsd:decimal` and `01` of `xsd:integer` both give `1`.
///
/// ```
/// use xsd_datatypes::XsdNumericDatatype;
/// let form = XsdNumericDatatype::Decimal.decimal_canonical_form("+010.50")?;
/// assert_eq!(form.to_string(), "10.5");
/// let zero = XsdNumericDatatype::Integer.decimal_canonical_form("-0")?;
/// assert_eq!(zero.canonical_lexical(), "0");
/// # Ok::<(), xsd_datatypes::NumericLexicalError>(())
/// ```
#[derive(Clone, Copy, Debug)]
pub struct XsdDecimalCanonicalForm<'a> {
    negative: bool,
    whole: &'a str,
    fraction: &'a str,
    /// The part of the text that is the canonical form, if there is such a part.
    part: Option<&'a str>,
}

impl<'a> XsdDecimalCanonicalForm<'a> {
    /// The form of a text that is a sign, digits and at most one point.
    fn of_checked(lexical: &'a str) -> Self {
        let sign = usize::from(lexical.starts_with(['+', '-']));
        let point = lexical.find('.').unwrap_or(lexical.len());
        let fraction = lexical.get(point + 1..).unwrap_or("");
        let fraction = fraction.trim_end_matches('0');
        let end = if fraction.is_empty() {
            point
        } else {
            point + 1 + fraction.len()
        };
        let digits = &lexical[sign..point];
        let significant = digits.trim_start_matches('0');
        let negative = lexical.starts_with('-') && !(significant.is_empty() && fraction.is_empty());
        // One zero stays if there is no other digit before the point.
        let start = point - significant.len().max(usize::from(!digits.is_empty()));
        let whole = if digits.is_empty() {
            "0"
        } else {
            &lexical[start..point]
        };
        let part = if digits.is_empty() {
            fraction.is_empty().then_some(whole)
        } else if !negative {
            Some(&lexical[start..end])
        } else {
            (start == sign).then(|| &lexical[..end])
        };
        Self {
            negative,
            whole,
            fraction,
            part,
        }
    }

    /// The canonical form as a text.
    ///
    /// This borrows from the checked text if the form is a part of it, as `1.5` is of
    /// `+1.50`. It allocates only if a digit or a sign has to move: for `.5` and `-01`.
    #[must_use]
    pub fn canonical_lexical(&self) -> Cow<'a, str> {
        match self.part {
            Some(part) => Cow::Borrowed(part),
            None => {
                // bounded: the canonical form of one caller-supplied text, at most one
                // digit longer than that text.
                let mut text = String::with_capacity(self.whole.len() + self.fraction.len() + 2);
                self.write_canonical(&mut text)
                    .expect("a String takes every text");
                Cow::Owned(text)
            }
        }
    }

    /// Write the canonical form. This allocates nothing.
    ///
    /// # Errors
    /// Only the error of the writer.
    pub fn write_canonical(&self, out: &mut impl fmt::Write) -> fmt::Result {
        if self.negative {
            out.write_char('-')?;
        }
        out.write_str(self.whole)?;
        if self.fraction.is_empty() {
            return Ok(());
        }
        out.write_char('.')?;
        out.write_str(self.fraction)
    }
}
impl fmt::Display for XsdDecimalCanonicalForm<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_canonical(formatter)
    }
}

impl XsdNumericDatatype {
    /// Check a text of `xsd:decimal` or of an integer datatype, and give its canonical form.
    ///
    /// Like [`Self::check_lexical`], this builds no number and allocates nothing, and there
    /// is no limit to the length of the text. Nothing is trimmed: a text with whitespace is
    /// invalid.
    ///
    /// # Errors
    /// The errors of [`Self::check_lexical`]. `xsd:float` and `xsd:double` return
    /// [`NumericLexicalError::UnsupportedDatatype`]: they are not decimal datatypes, and
    /// their canonical form is not a decimal numeral.
    pub fn decimal_canonical_form(
        self,
        lexical: &str,
    ) -> Result<XsdDecimalCanonicalForm<'_>, NumericLexicalError> {
        if matches!(self, Self::Float | Self::Double) {
            return Err(NumericLexicalError::UnsupportedDatatype);
        }
        self.number_text(lexical)?;
        Ok(XsdDecimalCanonicalForm::of_checked(lexical))
    }
}

impl XsdNumericInterpretation<'_> {
    /// The canonical form of the checked text, which stays as it is.
    ///
    /// `None` for `xsd:float` and `xsd:double`, whose canonical form is not a decimal
    /// numeral.
    #[must_use]
    pub fn decimal_canonical_form(&self) -> Option<XsdDecimalCanonicalForm<'_>> {
        let floating = matches!(
            self.datatype(),
            XsdNumericDatatype::Float | XsdNumericDatatype::Double
        );
        (!floating).then(|| XsdDecimalCanonicalForm::of_checked(self.lexical()))
    }
}
