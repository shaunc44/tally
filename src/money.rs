//! Money as a whole number of cents.
//!
//! Floating point cannot represent 0.10 exactly, so a ledger built on `f64`
//! drifts by fractions of a cent. Storing cents in an `i64` makes every sum
//! exact. Wrapping that `i64` in its own type (the "newtype" pattern) stops
//! us from accidentally mixing money with any other integer.

use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Neg};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Money(i64);

impl Money {
    pub const ZERO: Money = Money(0);

    pub fn from_cents(cents: i64) -> Self {
        Money(cents)
    }

    pub fn cents(self) -> i64 {
        self.0
    }

    pub fn is_zero(self) -> bool {
        self.0 == 0
    }

    pub fn abs(self) -> Self {
        Money(self.0.abs())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum MoneyError {
    Empty,
    InvalidDigit(char),
    TooManyDecimals,
    TooLarge,
}

impl fmt::Display for MoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MoneyError::Empty => write!(f, "amount is empty"),
            MoneyError::InvalidDigit(c) => write!(f, "unexpected character '{c}' in amount"),
            MoneyError::TooManyDecimals => write!(f, "amounts can have at most 2 decimal places"),
            MoneyError::TooLarge => write!(f, "amount is too large"),
        }
    }
}

impl FromStr for Money {
    type Err = MoneyError;

    /// Accepts `12`, `12.5`, `-1,234.56`, `+3.00`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        let (negative, digits) = match s.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, s.strip_prefix('+').unwrap_or(s)),
        };
        if digits.is_empty() {
            return Err(MoneyError::Empty);
        }

        let (whole, frac) = digits.split_once('.').unwrap_or((digits, ""));
        if frac.len() > 2 {
            return Err(MoneyError::TooManyDecimals);
        }
        if whole.is_empty() && frac.is_empty() {
            return Err(MoneyError::Empty);
        }

        let mut cents: i64 = 0;
        let mut push = |c: char| -> Result<(), MoneyError> {
            let d = c.to_digit(10).ok_or(MoneyError::InvalidDigit(c))?;
            cents = cents
                .checked_mul(10)
                .and_then(|v| v.checked_add(i64::from(d)))
                .ok_or(MoneyError::TooLarge)?;
            Ok(())
        };

        for c in whole.chars().filter(|&c| c != ',') {
            push(c)?;
        }
        // Pad the fraction to exactly two digits: "5" means 50 cents.
        for c in frac.chars().chain(std::iter::repeat('0')).take(2) {
            push(c)?;
        }

        Ok(Money(if negative { -cents } else { cents }))
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let abs = self.0.unsigned_abs();
        let whole = (abs / 100).to_string();
        let frac = abs % 100;

        // Insert thousands separators: 1234567 -> 1,234,567
        let mut grouped = String::new();
        for (i, c) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i).is_multiple_of(3) {
                grouped.push(',');
            }
            grouped.push(c);
        }

        let sign = if self.0 < 0 { "-" } else { "" };
        // `f.pad` makes width/alignment work: format!("{:>12}", money)
        f.pad(&format!("{sign}{grouped}.{frac:02}"))
    }
}

impl Add for Money {
    type Output = Money;
    fn add(self, rhs: Money) -> Money {
        Money(self.0 + rhs.0)
    }
}

impl AddAssign for Money {
    fn add_assign(&mut self, rhs: Money) {
        self.0 += rhs.0;
    }
}

impl Neg for Money {
    type Output = Money;
    fn neg(self) -> Money {
        Money(-self.0)
    }
}

impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money::ZERO, Add::add)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_shapes() {
        assert_eq!("12".parse(), Ok(Money(1200)));
        assert_eq!("12.5".parse(), Ok(Money(1250)));
        assert_eq!("-1,234.56".parse(), Ok(Money(-123456)));
        assert_eq!("+0.07".parse(), Ok(Money(7)));
        assert_eq!(".5".parse(), Ok(Money(50)));
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!("".parse::<Money>(), Err(MoneyError::Empty));
        assert_eq!("-".parse::<Money>(), Err(MoneyError::Empty));
        assert_eq!("1.234".parse::<Money>(), Err(MoneyError::TooManyDecimals));
        assert_eq!("12x".parse::<Money>(), Err(MoneyError::InvalidDigit('x')));
    }

    #[test]
    fn displays_with_separators_and_sign() {
        assert_eq!(Money(123456789).to_string(), "1,234,567.89");
        assert_eq!(Money(-5).to_string(), "-0.05");
        assert_eq!(Money(100000).to_string(), "1,000.00");
        assert_eq!(format!("{:>8}", Money(150)), "    1.50");
    }

    #[test]
    fn ten_cents_three_times_is_exactly_thirty() {
        // The classic float failure: 0.1 + 0.1 + 0.1 != 0.3
        let total: Money = ["0.10", "0.10", "0.10"]
            .iter()
            .map(|s| s.parse::<Money>().unwrap())
            .sum();
        assert_eq!(total, Money(30));
    }
}
