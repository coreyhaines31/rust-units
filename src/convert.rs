//! Finding units by name, parsing numbers, and converting values.

use num_bigint::BigInt;
use num_traits::{One, Signed, Zero};

use crate::table::{all, ambiguous_choices};
use crate::unit::{trim_ascii, Error, Unit};
use crate::Rational;

/// Finds the unit `input` names.
///
/// Spaces, tabs, underscores and runs of hyphens count as one hyphen and dots are ignored,
/// so `"fl oz"`, `"fl_oz"` and `"fl. oz."` are the same spelling. A symbol listed in
/// [`Unit::symbols`] matches with its exact case (`MB` is a megabyte, `Mb` a megabit, `mm` a
/// millimetre); every name in [`Unit::names`] matches ignoring ASCII case (`Kilometres`).
///
/// Fails with [`Error::AmbiguousUnit`] for a bare `gal`, `qt`, `pt`, `cup` or `fl oz`, which
/// differ between US customary and imperial, and for a case-sensitive symbol written with the
/// wrong case; fails with [`Error::UnknownUnit`] otherwise.
pub fn lookup(input: &str) -> Result<&'static Unit, Error> {
    let unknown = || Error::UnknownUnit {
        input: input.to_string(),
    };
    let spelled = normalize_spelling(input);
    if spelled.is_empty() {
        return Err(unknown());
    }
    let folded = spelled.to_ascii_lowercase();
    let table = all();
    let exact = table
        .iter()
        .find(|u| u.id == spelled || u.symbols.contains(&spelled.as_str()));
    let named = || table.iter().find(|u| u.names.contains(&folded.as_str()));
    if let Some(u) = exact.or_else(named) {
        return Ok(u);
    }
    let mut choices: Vec<String> = ambiguous_choices(&folded)
        .iter()
        .map(|s| s.to_string())
        .collect();
    if choices.is_empty() {
        for s in table.iter().flat_map(|u| u.symbols) {
            if s.to_ascii_lowercase() == folded && !choices.iter().any(|c| c == s) {
                choices.push(s.to_string());
            }
        }
    }
    if choices.is_empty() {
        return Err(unknown());
    }
    Err(Error::AmbiguousUnit {
        input: input.to_string(),
        choices,
    })
}

/// Trims `s`, drops dots, and turns each run of spaces, tabs, underscores and hyphens into one
/// hyphen (dropping it at either end).
fn normalize_spelling(s: &str) -> String {
    let mut out = String::new();
    let mut pending = false;
    for c in trim_ascii(s).chars() {
        match c {
            '.' => {}
            ' ' | '_' | '-' | '\t' => pending = !out.is_empty(),
            _ => {
                if pending {
                    out.push('-');
                }
                pending = false;
                out.push(c);
            }
        }
    }
    out
}

/// The longest number text [`parse_value`] accepts, in bytes.
pub const MAX_NUMBER_LEN: usize = 64;
/// The largest decimal exponent magnitude [`parse_value`] accepts, as in `1e30`.
pub const MAX_EXPONENT: u64 = 30;

/// Parses a number exactly: an integer (`-40`), a decimal (`98.6`, `.5`, `5.`), scientific
/// notation (`1.5e3`, with an exponent of at most [`MAX_EXPONENT`]), or a fraction (`1/3`).
/// A leading `+` or `-` is allowed; spaces, digit separators, `nan` and `inf` are not.
pub fn parse_value(s: &str) -> Result<Rational, Error> {
    let invalid = || Error::InvalidNumber {
        input: s.to_string(),
    };
    if s.is_empty() || s.len() > MAX_NUMBER_LEN || !number_shape_ok(s) {
        return Err(invalid());
    }
    parse_exact(s.as_bytes()).ok_or_else(invalid)
}

/// Checks the characters and the exponent size before handing `s` to the exact parser.
/// Every digit after the first `e` counts toward the exponent: at most 3 digits, value at
/// most [`MAX_EXPONENT`].
fn number_shape_ok(s: &str) -> bool {
    let mut exp_digits = 0;
    let mut exp_value: u64 = 0;
    let mut in_exp = false;
    for c in s.bytes() {
        match c {
            b'e' | b'E' => in_exp = true,
            b'0'..=b'9' => {
                if in_exp {
                    exp_digits += 1;
                    if exp_digits > 3 {
                        return false;
                    }
                    exp_value = exp_value * 10 + u64::from(c - b'0');
                }
            }
            b'.' | b'+' | b'-' | b'/' => {}
            _ => return false,
        }
    }
    exp_value <= MAX_EXPONENT
}

/// Parses `[+-]?` followed by `digits`, `digits/digits` (non-zero denominator), or
/// `(digits(.digits*)? | .digits)([eE][+-]?digits)?`. Returns `None` for anything else.
fn parse_exact(b: &[u8]) -> Option<Rational> {
    let (neg, rest) = match b.first()? {
        b'-' => (true, &b[1..]),
        b'+' => (false, &b[1..]),
        _ => (false, b),
    };
    let digits_end = |s: &[u8]| {
        s.iter()
            .position(|c| !c.is_ascii_digit())
            .unwrap_or(s.len())
    };
    let to_int = |s: &[u8]| -> BigInt {
        if s.is_empty() {
            BigInt::zero()
        } else {
            BigInt::parse_bytes(s, 10).expect("ASCII digits")
        }
    };

    let int_end = digits_end(rest);
    let int_part = &rest[..int_end];
    let mut tail = &rest[int_end..];

    let magnitude = if tail.first() == Some(&b'/') {
        let den = &tail[1..];
        if int_part.is_empty() || den.is_empty() || digits_end(den) != den.len() {
            return None;
        }
        let den = to_int(den);
        if den.is_zero() {
            return None;
        }
        Rational::new(to_int(int_part), den)
    } else {
        let mut frac_part: &[u8] = &[];
        if tail.first() == Some(&b'.') {
            let f = &tail[1..];
            let end = digits_end(f);
            frac_part = &f[..end];
            tail = &f[end..];
        }
        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }
        let mut exp: i64 = 0;
        if let Some((&e, after)) = tail.split_first() {
            if e != b'e' && e != b'E' {
                return None;
            }
            let (exp_neg, digits) = match after.first() {
                Some(b'-') => (true, &after[1..]),
                Some(b'+') => (false, &after[1..]),
                _ => (false, after),
            };
            if digits.is_empty() || digits_end(digits) != digits.len() {
                return None;
            }
            // The shape check already bounds the exponent to at most 3 digits.
            let v: i64 = std::str::from_utf8(digits).ok()?.parse().ok()?;
            exp = if exp_neg { -v } else { v };
        }
        let mut mantissa = int_part.to_vec();
        mantissa.extend_from_slice(frac_part);
        let shift = exp - frac_part.len() as i64;
        let ten = BigInt::from(10u32);
        let scale = num_traits::pow(ten, shift.unsigned_abs() as usize);
        if shift >= 0 {
            Rational::from_integer(to_int(&mantissa) * scale)
        } else {
            Rational::new(to_int(&mantissa), scale)
        }
    };
    Some(if neg { -magnitude } else { magnitude })
}

/// Converts `value` from unit `from` to unit `to`, exactly.
///
/// Fails with [`Error::DimensionMismatch`] when the units measure different dimensions.
pub fn convert_units(value: &Rational, from: &Unit, to: &Unit) -> Result<Rational, Error> {
    if from.dimension != to.dimension {
        return Err(Error::DimensionMismatch {
            from: from.id.to_string(),
            to: to.id.to_string(),
            from_dimension: from.dimension,
            to_dimension: to.dimension,
        });
    }
    let base = value * from.factor() + from.offset();
    Ok((base - to.offset()) / to.factor())
}

/// Converts `value` between two unit spellings, such as `convert(&v, "km", "mi")`.
pub fn convert(value: &Rational, from: &str, to: &str) -> Result<Rational, Error> {
    let a = lookup(from)?;
    let b = lookup(to)?;
    convert_units(value, a, b)
}

/// Parses `value` and converts it, as in `convert_text("98.6", "F", "C")`.
pub fn convert_text(value: &str, from: &str, to: &str) -> Result<Rational, Error> {
    let v = parse_value(value)?;
    convert(&v, from, to)
}

/// The units [`best_unit`] chooses between for `u`, from small to large. A byte joins the
/// binary ladder (B, KiB, MiB, ...); write `kB` or larger to stay with powers of 1000.
pub fn ladder(u: &Unit) -> Vec<&'static Unit> {
    let family = if u.family == "bytes" {
        "bytes-iec"
    } else {
        u.family
    };
    if family.is_empty() {
        return Vec::new();
    }
    all()
        .iter()
        .filter(|c| {
            c.family == family
                || (c.family == "bytes" && (family == "bytes-iec" || family == "bytes-si"))
        })
        .collect()
}

/// Picks the unit that shows `value` (measured in `u`) most readably: the largest unit on
/// `u`'s ladder in which the value is at least 1, or the smallest when none is. Returns `u`
/// itself for zero and for units without a ladder, such as temperatures.
/// `best_unit(1536, MiB)` is `GiB`; `best_unit(1500, m)` is `km`.
pub fn best_unit<'a>(value: &Rational, u: &'a Unit) -> &'a Unit {
    let steps = ladder(u);
    if steps.is_empty() || value.is_zero() {
        return u;
    }
    let size = value.abs();
    let one = Rational::one();
    let mut pick = 0;
    for (i, step) in steps.iter().enumerate() {
        if convert_units(&size, u, step).is_ok_and(|there| there >= one) {
            pick = i;
        }
    }
    steps[pick]
}
