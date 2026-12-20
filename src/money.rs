use std::ops::Add;
use std::ops::Mul;
use thiserror::Error;
use crate::number::Number;

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriceError {
    #[error("u64 overflow")]
    Overflow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Price(u64);

impl Price {
    pub fn new(val: u64) -> Self {
        Self(val)
    }
}

impl Add for Price {
    type Output = Result<Self, PriceError>;
    fn add(self, rhs: Self) -> Result<Self, PriceError> {
        self.0
            .checked_add(rhs.0)
            .map(Price)
            .ok_or(PriceError::Overflow)
    }
}

impl Mul<Quantity> for Price {
    type Output = Result<Self, PriceError>;
    fn mul(self, rhs: Quantity) -> Result<Self, PriceError> {
        self.0
            .checked_mul(rhs.0)
            .map(Price)
            .ok_or(PriceError::Overflow)
    }
}

impl Number for Price {
    fn number(&self) -> u64 {
        self.0
    }
}

impl Number for Quantity {
    fn number(&self) -> u64 {
        self.0
    }
}

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuantityError {
    #[error("between 1 to 10")]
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
    fn test_price_add_success() {
        let price1 = Price::new(100);
        let price2 = Price::new(200);
        let result = price1 + price2;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Price::new(300));
    }

    #[test]
    fn test_price_add_fail() {
        let price1 = Price::new(u64::MAX - 199);
        let price2 = Price::new(200);
        let result = price1 + price2;
        assert!(result.is_err());
        assert_eq!(result, Err(PriceError::Overflow));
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
    fn test_price_multiply_success() {
        let price = Price::new(100);
        let quantity = Quantity::new(2);
        assert!(quantity.is_ok());
        let result = price * quantity.unwrap();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Price::new(200));
    }

    #[test]
    fn test_price_multiply_fail() {
        let price = Price::new(u64::MAX / 2);
        let quantity = Quantity::new(4);
        assert!(quantity.is_ok());
        let result = price * quantity.unwrap();
        assert!(result.is_err());
        assert_eq!(result, Err(PriceError::Overflow));
    }
}
