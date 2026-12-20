use std::ops::Add;
use std::ops::Mul;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Money(u64);

impl Money {
    fn new(val: u64) -> Self {
        Self(val)
    }
}


impl Add for Money {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl Mul<Quantity> for Money {
    type Output = Self;
    fn mul(self, rhs: Quantity) -> Self {
        Self(self.0 * rhs.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum QuantityError {
    OutOfRange
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Quantity(u64);

impl Quantity {
    fn new(val: u64) -> Result<Self, QuantityError> {
        if val > 10 || val == 0 {
            return Err(QuantityError::OutOfRange);
        }

        Ok(Self(val))
    }
}


fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_money_add() {
        let money1 = Money::new(100);
        let money2 = Money::new(200);
        assert_eq!(money1 + money2, Money::new(300));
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
        assert!(quantity2.is_err());
    }

    #[test]
    fn test_money_multiply() {
        let money = Money::new(100);
        let quantity = Quantity::new(2);
	assert!(quantity.is_ok());
	assert_eq!(money * quantity.unwrap(), Money::new(200));
    }
}
