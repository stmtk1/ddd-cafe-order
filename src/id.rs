use std::sync::atomic::{AtomicU64, Ordering};

pub trait SeqId: Sized {
    fn counter() -> &'static AtomicU64;
    fn from_raw(val: u64) -> Self;
    fn generate() -> Self {
        Self::from_raw(
            Self::counter()
                .fetch_add(1, Ordering::Relaxed)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct ExId(u64);

    impl crate::id::SeqId for ExId {
        fn counter() -> &'static AtomicU64 {
            static COUNTER: AtomicU64 = AtomicU64::new(1);
            &COUNTER
        }

        fn from_raw(val: u64) -> Self {
            ExId(val)
        }
    }

    #[test]
    fn test_id_is_sequential() {
        let id1 = ExId::generate();
        let id2 = ExId::generate();
        let id3 = ExId::generate();
        assert_eq!(id1.0, 1);
        assert_eq!(id2.0, 2);
        assert_eq!(id3.0, 3);
    }
}
