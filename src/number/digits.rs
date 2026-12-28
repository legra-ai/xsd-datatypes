//! Decimal digits to an integer, in less than quadratic time.
use num_bigint::{BigInt, BigUint, Sign};

/// Checked, nonempty ASCII decimal digits with an optional sign.
pub(crate) struct Digits<'a>(&'a str);

impl<'a> Digits<'a> {
    /// The number crate reads this many digits at once. Its time is quadratic, so longer
    /// texts are read in pieces, which are then joined in pairs.
    const PIECE: usize = 512;

    /// Every number with this many digits fits in a `u64`.
    const WORD: usize = 19;

    /// `None` unless the text is an optional sign and at least one ASCII digit.
    pub(crate) fn try_new(text: &'a str) -> Option<Self> {
        let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
        let valid = !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit());
        valid.then_some(Self(text))
    }

    /// The number that the digits stand for.
    pub(crate) fn to_integer(&self) -> BigInt {
        let (sign, digits) = match self.0.strip_prefix('-') {
            Some(digits) => (Sign::Minus, digits),
            None => (Sign::Plus, self.0.strip_prefix('+').unwrap_or(self.0)),
        };
        BigInt::from_biguint(sign, Self::magnitude(digits.as_bytes()))
    }

    /// The text without the zeros at its end, and how many there were. Each is a factor of
    /// ten, which costs nothing to find here. A text without other digits stays as it is.
    pub(crate) fn split_zeros(self) -> (Self, usize) {
        let text = self.0.trim_end_matches('0');
        if text.ends_with(|last: char| last.is_ascii_digit()) {
            (Self(text), self.0.len() - text.len())
        } else {
            (self, 0)
        }
    }

    fn magnitude(digits: &[u8]) -> BigUint {
        if digits.len() <= Self::WORD {
            let digits = digits.iter().map(|digit| u64::from(digit - b'0'));
            return digits.fold(0, |number, digit| number * 10 + digit).into();
        }
        if digits.len() <= Self::PIECE {
            return Self::piece(digits);
        }
        // bounded: the pieces of one number, the least significant piece first.
        let mut pieces: Vec<BigUint> = digits.rchunks(Self::PIECE).map(Self::piece).collect();
        let mut scale = BigUint::from(10u8).pow(Self::PIECE as u32);
        loop {
            pieces = pieces
                .chunks(2)
                .map(|pair| match pair {
                    [low, high] => high * &scale + low,
                    rest => rest[0].clone(),
                })
                .collect();
            if pieces.len() == 1 {
                return pieces.remove(0);
            }
            scale = &scale * &scale;
        }
    }

    fn piece(digits: &[u8]) -> BigUint {
        BigUint::parse_bytes(digits, 10).expect("checked ASCII digits")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joined_pieces_are_the_same_number_at_every_boundary() {
        let text: String = (0..9_001)
            .map(|i| char::from(b'0' + (i * i % 11 % 10) as u8))
            .collect();
        for length in [
            1, 19, 20, 511, 512, 513, 1_023, 1_024, 1_025, 1_536, 1_537, 9_001,
        ] {
            for text in [&text[..length], &"0".repeat(length), &"9".repeat(length)] {
                for sign in ["", "+", "-"] {
                    let text = format!("{sign}{text}");
                    let expected = BigInt::parse_bytes(text.as_bytes(), 10).unwrap();
                    assert_eq!(Digits::try_new(&text).unwrap().to_integer(), expected);
                }
            }
        }
        for text in ["", "+", "-", "+-1", "1_0", " 1", "\u{0661}"] {
            assert!(Digits::try_new(text).is_none(), "{text:?}");
        }
    }
}
