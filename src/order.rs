use std::sync::atomic::AtomicU64;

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
