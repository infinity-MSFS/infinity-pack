#![no_std]

mod codec;
mod error;
mod field;
mod layout;
mod macros;

pub use error::{Error, LayoutError, ValueError};
pub use field::Field;
pub use layout::Layout;

pub const MAX_BITS: u32 = f64::MANTISSA_DIGITS;

pub(crate) const MIN_STEP_IN_EPS: f64 = 8.0;
