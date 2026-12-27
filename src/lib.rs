//! Converts and formats length, mass, volume, temperature, and data sizes using exact
//! fractions, so 1 mi is exactly 1.609344 km and 98.6 °F is exactly 37 °C.
//!
//! ```
//! use units::{convert_text, format_trimmed, lookup};
//!
//! let c = convert_text("98.6", "F", "C")?;
//! assert_eq!(format_trimmed(&c, lookup("C")?, 2), "37 °C");
//! # Ok::<(), units::Error>(())
//! ```
//!
//! The library makes no network calls and keeps no state.

mod convert;
mod format;
mod table;
mod unit;

pub use convert::{
    best_unit, convert, convert_text, convert_units, ladder, lookup, parse_value, MAX_EXPONENT,
    MAX_NUMBER_LEN,
};
pub use format::{
    format, format_best, format_exact, format_exact_decimal, format_fraction, format_number,
    format_number_trimmed, format_trimmed, MAX_DECIMALS,
};
pub use table::{all, list};
pub use unit::{dimensions, Dimension, Error, Unit};

/// An exact rational number with big-integer numerator and denominator.
pub type Rational = num_rational::BigRational;

/// The version of this crate and its `units` command.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Compiles and runs the Rust example in README.md as a doctest.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
