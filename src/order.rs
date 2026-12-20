use std::sync::atomic::AtomicU64;
use crate::money::{Quantity, QuantityError};
use crate::product::{Product, ProductError};
use crate::number::Number;
use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderId(u64);

impl crate::id::SeqId for OrderId {
    fn counter() -> &'static AtomicU64 {
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        &COUNTER
    }

    fn from_raw(val: u64) -> Self {
        OrderId(val)
    }
}


#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum OrderError {
    #[error(transparent)]
    Product(#[from] ProductError),
    #[error(transparent)]
    Quantity(#[from] QuantityError),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderLine {
    product: Product,
    quantity: Quantity,
}

impl OrderLine {
    pub fn new(product_name: String, price: u64, quantity: u64) -> Result<OrderLine, OrderError> {
        let product = Product::new(product_name, price)?;
        let quantity = Quantity::new(quantity)?;
        Ok(OrderLine {product, quantity} )
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_orderline_new_success() {
        let result = OrderLine::new(
            String::from("new product"), 100, 10
        );
        assert!(result.is_ok());
        let orderline = result.unwrap();
        assert_eq!(&orderline.product.name(), "new product");
        assert_eq!(orderline.product.price().number(), 100);
        assert_eq!(orderline.quantity.number(), 10);
    }
}
