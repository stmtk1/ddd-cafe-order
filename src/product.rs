use crate::money::Price;
use thiserror::Error;

#[derive(Error, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProductError {
    #[error("product name is empty")]
    NameEmpty,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Product {
    name: String,
    price: Price,
}

impl Product {
    pub fn new(name: String, price: u64) -> Result<Self, ProductError> {
       if name.len() == 0 {
            return Err(ProductError::NameEmpty);
        }
        
        Ok(Self {
            name, price: Price::new(price),
        })
    }
    
    pub fn price(&self) -> Price {
        self.price
    }

    pub fn name(&self) -> String {
        self.name.clone()
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_product_new_sucess() {
        let product = Product::new(String::from("new product"), 100);
        assert!(product.is_ok());
        assert_eq!(
            product.unwrap(), Product {
                name: String::from("new product"),
                price: Price::new(100),
            }
        );
    }


    #[test]
    fn test_product_new_fail() {
        let product = Product::new(String::from(""), 100);
        assert_eq!(product, Err(ProductError::NameEmpty));
        
    }
}

