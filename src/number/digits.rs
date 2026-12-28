//! Checked decimal digits.
use num_bigint::BigInt;

/// Checked, nonempty ASCII decimal digits with an optional sign.
pub(crate) struct Digits<'a>(&'a str);

impl<'a> Digits<'a> {
    /// `None` unless the text is an optional sign and at least one ASCII digit.
    pub(crate) fn try_new(text: &'a str) -> Option<Self> {
        let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
        let valid = !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit());
        valid.then_some(Self(text))
    }

    /// The number that the digits stand for.
    pub(crate) fn to_integer(&self) -> BigInt {
        BigInt::parse_bytes(self.0.as_bytes(), 10).expect("checked ASCII digits")
    }
}
