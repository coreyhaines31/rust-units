//! Formatting values with a number of decimals and a unit symbol.

use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, Zero};

use crate::convert::{best_unit, convert_units};
use crate::unit::Unit;
use crate::Rational;

/// The most digits after the decimal point the formatters print.
pub const MAX_DECIMALS: usize = 30;

/// `|x|` scaled by `10^decimals` and rounded to an integer, halves away from zero, written
/// with a decimal point `decimals` digits from the right and `-` in front when `neg`.
fn fixed_point(neg: bool, magnitude: &Rational, decimals: usize) -> String {
    let scaled = magnitude.numer() * num_traits::pow(BigInt::from(10u32), decimals);
    let (mut q, r) = scaled.div_rem(magnitude.denom());
    if !r.is_zero() && r.clone() * 2u32 >= *magnitude.denom() {
        q += 1u32;
    }
    let digits = q.to_string();
    let mut out = String::with_capacity(digits.len() + decimals + 3);
    if neg {
        out.push('-');
    }
    if decimals == 0 {
        out.push_str(&digits);
    } else if digits.len() <= decimals {
        out.push_str("0.");
        out.extend(std::iter::repeat_n('0', decimals - digits.len()));
        out.push_str(&digits);
    } else {
        let (int, frac) = digits.split_at(digits.len() - decimals);
        out.push_str(int);
        out.push('.');
        out.push_str(frac);
    }
    out
}

/// `x` with exactly `decimals` digits after the point, rounding halves away from zero
/// (`2.5` to `3`, `-2.5` to `-3`). A value that rounds to zero prints without a sign.
///
/// # Panics
///
/// When `decimals` is more than [`MAX_DECIMALS`].
pub fn format_number(x: &Rational, decimals: usize) -> String {
    assert!(
        decimals <= MAX_DECIMALS,
        "decimals must be at most {MAX_DECIMALS}"
    );
    let s = fixed_point(x.is_negative(), &x.abs(), decimals);
    match s.strip_prefix('-') {
        Some(rest) if rest.bytes().all(|c| c == b'0' || c == b'.') => rest.to_string(),
        _ => s,
    }
}

/// `x` rounded to at most `max_decimals` digits after the point, without trailing zeros:
/// `format_number_trimmed(1.5, 6)` is `"1.5"` and `format_number_trimmed(2, 6)` is `"2"`.
///
/// # Panics
///
/// When `max_decimals` is more than [`MAX_DECIMALS`].
pub fn format_number_trimmed(x: &Rational, max_decimals: usize) -> String {
    let s = format_number(x, max_decimals);
    if !s.contains('.') {
        return s;
    }
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// `x` with exactly `decimals` digits and `u`'s symbol: `format(1.5, GiB, 2)` is
/// `"1.50 GiB"`.
///
/// # Panics
///
/// When `decimals` is more than [`MAX_DECIMALS`].
pub fn format(x: &Rational, u: &Unit, decimals: usize) -> String {
    format!("{} {}", format_number(x, decimals), u.symbol)
}

/// `x` with at most `max_decimals` digits and `u`'s symbol: `format_trimmed(37, C, 2)` is
/// `"37 °C"`.
///
/// # Panics
///
/// When `max_decimals` is more than [`MAX_DECIMALS`].
pub fn format_trimmed(x: &Rational, u: &Unit, max_decimals: usize) -> String {
    format!("{} {}", format_number_trimmed(x, max_decimals), u.symbol)
}

/// `x` (measured in `u`) converted to [`best_unit`] and formatted with at most
/// `max_decimals` digits: `format_best(1536, MiB, 2)` is `"1.5 GiB"`.
///
/// # Panics
///
/// When `max_decimals` is more than [`MAX_DECIMALS`].
pub fn format_best(x: &Rational, u: &Unit, max_decimals: usize) -> String {
    let target = best_unit(x, u);
    let shown = convert_units(x, u, target).unwrap_or_else(|_| x.clone());
    format_trimmed(&shown, target, max_decimals)
}

/// `x` as an exact fraction in lowest terms: `"5/9"`, `"-155/9"`, or `"40"` for an integer.
pub fn format_fraction(x: &Rational) -> String {
    if x.denom().is_one() {
        x.numer().to_string()
    } else {
        format!("{}/{}", x.numer(), x.denom())
    }
}

/// `x` as an exact decimal (`"373.15"`, `"-40"`) when it terminates, or `None` when it
/// repeats, as `1/3` does.
pub fn format_exact_decimal(x: &Rational) -> Option<String> {
    let mut d = x.denom().clone();
    let mut twos = 0usize;
    while d.is_even() {
        d >>= 1;
        twos += 1;
    }
    let five = BigInt::from(5u32);
    let mut fives = 0usize;
    while (&d % &five).is_zero() {
        d /= &five;
        fives += 1;
    }
    if !d.is_one() {
        return None;
    }
    // Every digit is exact at this scale, so rounding never happens.
    Some(fixed_point(x.is_negative(), &x.abs(), twos.max(fives)))
}

/// `x` as an exact decimal when it terminates, else as a fraction such as `"78125/12573"`.
pub fn format_exact(x: &Rational) -> String {
    format_exact_decimal(x).unwrap_or_else(|| format_fraction(x))
}
