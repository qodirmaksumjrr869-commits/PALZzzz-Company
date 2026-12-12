//! Mata uang: GALACTIC CREDITS (CR).
pub use crate::common::fmt_cr;

pub const START_CREDITS: i64 = 1200;

pub fn can_afford(credits: i64, cost: i64) -> bool {
    cost >= 0 && credits >= cost
}
