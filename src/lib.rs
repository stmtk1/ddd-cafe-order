mod id;
mod order;

use std::ops::Add;
use std::ops::Mul;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoneyError {
    Overflow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Money(u64);

impl Money {
    pub fn new(val: u64) -> Self {
        Self(val)
    }
}

impl Add for Money {
    type Output = Result<Self, MoneyError>;
    fn add(self, rhs: Self) -> Result<Self, MoneyError> {
        self.0
            .checked_add(rhs.0)
            .map(Money)
            .ok_or(MoneyError::Overflow)
    }
}

impl Mul<Quantity> for Money {
    type Output = Result<Self, MoneyError>;
    fn mul(self, rhs: Quantity) -> Result<Self, MoneyError> {
        self.0
            .checked_mul(rhs.0)
            .map(Money)
            .ok_or(MoneyError::Overflow)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuantityError {
    OutOfRange,
}

const QUANTITY_MIN: u64 = 1;
const QUANTITY_MAX: u64 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quantity(u64);

impl Quantity {
    pub fn new(val: u64) -> Result<Self, QuantityError> {
        if !(QUANTITY_MIN..=QUANTITY_MAX).contains(&val) {
            return Err(QuantityError::OutOfRange);
        }

        Ok(Self(val))
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_money_add_success() {
        let money1 = Money::new(100);
        let money2 = Money::new(200);
        let result = money1 + money2;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Money::new(300));
    }

    #[test]
    fn test_money_add_fail() {
        let money1 = Money::new(u64::MAX - 199);
        let money2 = Money::new(200);
        let result = money1 + money2;
        assert!(result.is_err());
        assert_eq!(result, Err(MoneyError::Overflow));
    }

    #[test]
    fn test_quantity_new_success() {
        let quantity1 = Quantity::new(1);
        let quantity2 = Quantity::new(10);

        assert!(quantity1.is_ok());
        assert_eq!(quantity1.unwrap().0, 1);
        assert!(quantity2.is_ok());
        assert_eq!(quantity2.unwrap().0, 10);
    }

    #[test]
    fn test_quantity_new_fail() {
        let quantity1 = Quantity::new(0);
        let quantity2 = Quantity::new(11);

        assert!(quantity1.is_err());
        assert_eq!(quantity1, Err(QuantityError::OutOfRange));
        assert!(quantity2.is_err());
        assert_eq!(quantity2, Err(QuantityError::OutOfRange));
    }

    #[test]
    fn test_money_multiply_success() {
        let money = Money::new(100);
        let quantity = Quantity::new(2);
        assert!(quantity.is_ok());
        let result = money * quantity.unwrap();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Money::new(200));
    }

    #[test]
    fn test_money_multiply_fail() {
        let money = Money::new(u64::MAX / 2);
        let quantity = Quantity::new(4);
        assert!(quantity.is_ok());
        let result = money * quantity.unwrap();
        assert!(result.is_err());
        assert_eq!(result, Err(MoneyError::Overflow));
    }
}
