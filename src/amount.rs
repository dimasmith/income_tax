//! Non-zero monetary amount.
//!
//! Minimal amount value is 0.01.

use std::cmp::Ordering;

use thiserror::Error;

/// Smallest possible amount value.
pub const SMALLEST_AMOUNT: f64 = 0.01;

/// Monetary amount.
///
/// Represents some amount of money that can be processed.
/// A smallest supported amount is 0.01.
/// The type does not support negative values, so you'll need to work your way around it
/// should it be necessary.
#[derive(Debug, Clone, Copy)]
pub struct Amount {
    value: f64,
}

/// Indicates that an error happened during the amount creation or processing.
#[derive(Debug, Clone, Copy, Error)]
pub enum AmountError {
    /// The amount value is too small to process.
    #[error(
        "the supplied amount {amount} is too small. the smallest supported amount is {SMALLEST_AMOUNT}"
    )]
    TooSmall { amount: f64 },
    /// The amount value is not a valid number.
    /// Infinite amounts are nice, but impossible.
    #[error("amound must be a valid number")]
    NotNumber,
}

impl Amount {
    /// Create new amount from a number.
    /// Fails when the number is smaller than 0.01 or when it's not a number.
    pub fn new(val: impl Into<f64>) -> Result<Self, AmountError> {
        let val = val.into();
        if val < SMALLEST_AMOUNT {
            Err(AmountError::TooSmall { amount: val })
        } else if !val.is_normal() {
            Err(AmountError::NotNumber)
        } else {
            Ok(Self { value: val })
        }
    }

    /// Raw amount representation
    pub fn value(&self) -> f64 {
        self.value
    }

    /// Add two amounts.
    ///
    /// Produces an error if operation results in an invalid amount.
    pub fn checked_add(&self, rhs: &Amount) -> Option<Self> {
        self.try_add(rhs).ok()
    }

    /// Add two amounts.
    ///
    /// Produces an error if operation results in an invalid amount.
    pub fn try_add(&self, rhs: &Amount) -> Result<Self, AmountError> {
        Amount::new(self.value + rhs.value)
    }

    /// Subtract two amounts.
    ///
    /// Produces an error if operation results in an invalid amount.
    pub fn checked_sub(&self, rhs: &Amount) -> Option<Self> {
        self.try_sub(rhs).ok()
    }

    /// Subtract two amounts.
    ///
    /// Produces an error if operation results in an invalid amount.
    pub fn try_sub(&self, rhs: &Amount) -> Result<Self, AmountError> {
        Amount::new(self.value - rhs.value)
    }

    /// Multiplies amount with a number.
    ///
    /// Produces an error if operation results in an invalid amount.
    pub fn checked_mul(&self, rhs: impl Into<f64>) -> Option<Self> {
        self.try_mul(rhs).ok()
    }

    /// Multiplies amount with a number.
    ///
    /// Produces an error if operation results in an invalid amount.
    pub fn try_mul(&self, rhs: impl Into<f64>) -> Result<Self, AmountError> {
        let rhs = rhs.into();
        Amount::new(self.value * rhs)
    }

    /// Divides amount by a number.
    ///
    /// Produces an error if operation results in an invalid amount.
    pub fn checked_div(&self, rhs: impl Into<f64>) -> Option<Self> {
        self.try_div(rhs).ok()
    }

    /// Divides amount by a number.
    ///
    /// Produces an error if operation results in an invalid amount.
    pub fn try_div(&self, rhs: impl Into<f64>) -> Result<Self, AmountError> {
        let rhs = rhs.into();
        Amount::new(self.value / rhs)
    }
}

impl Eq for Amount {}

impl PartialEq for Amount {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Ord for Amount {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.value.partial_cmp(&other.value) {
            Some(ordering) => ordering,
            None => unreachable!(),
        }
    }
}

impl PartialOrd for Amount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl TryFrom<f64> for Amount {
    type Error = AmountError;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        Amount::new(value)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn accept_valid_amounts() {
        let smallest_amount = Amount::new(0.01);
        assert!(smallest_amount.is_ok());

        let typical_amount = Amount::new(872.12);
        assert!(typical_amount.is_ok());
    }

    #[test]
    fn keep_amount_values() {
        let amount_0 = Amount::new(42.0).unwrap();
        assert_eq!(amount_0.value(), 42.0);

        let amount_1 = Amount::new(99.99).unwrap();
        assert_eq!(amount_1.value(), 99.99);
    }

    #[test]
    fn reject_small_amounts() {
        let small_amount = Amount::new(0.001);
        assert!(matches!(
            small_amount,
            Err(AmountError::TooSmall { amount: 0.001 })
        ));

        let zero_amount = Amount::new(0.0);
        assert!(matches!(
            zero_amount,
            Err(AmountError::TooSmall { amount: 0.0 })
        ));

        let negative_amount = Amount::new(-1.0);
        assert!(matches!(
            negative_amount,
            Err(AmountError::TooSmall { amount: -1.0 })
        ));
    }

    #[test]
    fn reject_invalid_amounts() {
        let invalid_amount = Amount::new(f64::NAN);
        assert!(matches!(invalid_amount, Err(AmountError::NotNumber)));

        let infinite_amount = Amount::new(f64::INFINITY);
        assert!(matches!(infinite_amount, Err(AmountError::NotNumber)));
    }

    #[test]
    fn compare_amounts() {
        let base_amount = Amount::new(32.0).unwrap();
        let same_amount = Amount::new(32.0).unwrap();
        let different_amount = Amount::new(42.0).unwrap();

        assert_eq!(base_amount, same_amount);
        assert_eq!(same_amount, base_amount);

        assert_ne!(base_amount, different_amount);
        assert_ne!(different_amount, same_amount);
    }

    #[test]
    fn order_amounts() {
        let base_amount = Amount::new(24.0).unwrap();
        let same_amount = Amount::new(24.0).unwrap();
        let smaller_amount = Amount::new(22.0).unwrap();
        let larger_amount = Amount::new(27.0).unwrap();

        assert!(base_amount == same_amount);
        assert!(smaller_amount < base_amount);
        assert!(base_amount < larger_amount);
    }

    #[test]
    fn add_amounts() {
        let amount_0 = Amount::new(12.0).unwrap();
        let amount_1 = Amount::new(8.5).unwrap();

        assert_eq!(
            (amount_0.checked_add(&amount_1)).unwrap(),
            Amount::new(20.5).unwrap()
        );
        assert_eq!(
            (amount_0.checked_sub(&amount_1)).unwrap(),
            Amount::new(3.5).unwrap()
        );

        assert!((amount_1.checked_sub(&amount_0)).is_none());
        assert!(matches!(
            amount_1.try_sub(&amount_0),
            Err(AmountError::TooSmall { amount: -3.5 })
        ));
    }

    #[test]
    fn multiply_by_numbers() {
        assert_eq!(
            Amount::new(12.0).unwrap().try_mul(2.0).unwrap(),
            Amount::new(24.0).unwrap()
        );

        assert_eq!(
            Amount::new(12.0).unwrap().try_div(2.0).unwrap(),
            Amount::new(6.0).unwrap()
        );
    }
}
