use crate::money::Money;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProductError {
    NameEmpty,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Product {
    name: String,
    price: Money,
}

impl Product {
    pub fn new(name: String, price: u64) -> Result<Self, ProductError> {
       if name.len() == 0 {
            return Err(ProductError::NameEmpty);
        }
        
        Ok(Self {
            name, price: Money::new(price),
        })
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
                price: Money::new(100),
            }
        );
    }


    #[test]
    fn test_product_new_fail() {
        let product = Product::new(String::from(""), 100);
        assert_eq!(product, Err(ProductError::NameEmpty));
        
    }
}

