//! Units of measure, their dimensions, and the errors this library reports.

use std::fmt;
use std::str::FromStr;

use num_bigint::BigInt;

use crate::Rational;

/// A physical dimension. Conversion only works between units of one dimension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dimension {
    Length,
    Mass,
    Volume,
    Temperature,
    Data,
}

impl Dimension {
    /// Every dimension, in a fixed order.
    pub const ALL: [Dimension; 5] = [
        Dimension::Length,
        Dimension::Mass,
        Dimension::Volume,
        Dimension::Temperature,
        Dimension::Data,
    ];

    /// The lowercase name, such as `"length"`.
    pub fn name(self) -> &'static str {
        match self {
            Dimension::Length => "length",
            Dimension::Mass => "mass",
            Dimension::Volume => "volume",
            Dimension::Temperature => "temperature",
            Dimension::Data => "data",
        }
    }

    /// The id of the unit every value of this dimension is converted through:
    /// `m`, `kg`, `m3`, `K` or `bit`.
    pub fn base_id(self) -> &'static str {
        match self {
            Dimension::Length => "m",
            Dimension::Mass => "kg",
            Dimension::Volume => "m3",
            Dimension::Temperature => "K",
            Dimension::Data => "bit",
        }
    }
}

/// Every dimension, in a fixed order.
pub fn dimensions() -> Vec<Dimension> {
    Dimension::ALL.to_vec()
}

impl fmt::Display for Dimension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Dimension {
    type Err = Error;

    /// Parses a dimension name, ignoring ASCII case (`"length"`, `"Mass"`, `"data"`).
    /// `"distance"`, `"weight"`, `"temp"`, `"size"`, `"data-size"` and `"data-sizes"` are
    /// accepted too.
    fn from_str(s: &str) -> Result<Self, Error> {
        let n = trim_ascii(s).to_ascii_lowercase();
        match n.as_str() {
            "length" | "distance" => Ok(Dimension::Length),
            "mass" | "weight" => Ok(Dimension::Mass),
            "volume" => Ok(Dimension::Volume),
            "temperature" | "temp" => Ok(Dimension::Temperature),
            "data" | "size" | "data-size" | "data-sizes" => Ok(Dimension::Data),
            _ => Err(Error::UnknownDimension {
                input: s.to_string(),
            }),
        }
    }
}

/// `s` without leading and trailing ASCII whitespace (space, tab, LF, FF, CR).
pub(crate) fn trim_ascii(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_ascii_whitespace())
}

/// A unit of measure.
///
/// A value `v` in this unit equals `v * factor + offset` in the dimension's base unit
/// (see [`Dimension::base_id`]). `factor` and `offset` are exact fractions; only
/// temperatures have a non-zero offset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    /// The canonical id, such as `km`, `us-gal` or `KiB`. `lookup(id)` always finds the unit.
    pub id: &'static str,
    /// The symbol printed after a formatted value, such as `km`, `US gal` or `°C`.
    pub symbol: &'static str,
    /// The singular English name, such as `kilometre`.
    pub name: &'static str,
    pub dimension: Dimension,
    /// Where the definition comes from: `SI`, `metric`, `international`, `US customary`,
    /// `imperial` or `IEC`.
    pub system: &'static str,
    /// Spellings matched exactly, case included (`km`, `MB`, `Mb`).
    pub symbols: &'static [&'static str],
    /// Lowercase spellings matched ignoring ASCII case (`kilometre`, `kilometers`).
    pub names: &'static [&'static str],
    /// Units sharing a family form the ladder `best_unit` picks from; empty for none.
    pub family: &'static str,
    pub(crate) num: u64,
    pub(crate) den: u64,
    pub(crate) off_num: u64,
    pub(crate) off_den: u64,
}

impl Unit {
    /// The exact multiplier from this unit to its dimension's base unit.
    pub fn factor(&self) -> Rational {
        Rational::new(BigInt::from(self.num), BigInt::from(self.den))
    }

    /// The exact offset added after `factor` when converting to the base unit (zero except
    /// for Celsius and Fahrenheit).
    pub fn offset(&self) -> Rational {
        Rational::new(BigInt::from(self.off_num), BigInt::from(self.off_den))
    }
}

/// Everything this library can fail with. `Display` gives a one-line English description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// No unit has this spelling.
    UnknownUnit { input: String },
    /// The spelling could mean more than one unit, or names a unit only with different case.
    /// `choices` holds ids or symbols to write instead.
    AmbiguousUnit { input: String, choices: Vec<String> },
    /// The two units measure different dimensions, such as `kg` and `m`.
    DimensionMismatch {
        from: String,
        to: String,
        from_dimension: Dimension,
        to_dimension: Dimension,
    },
    /// The text is not a number this library accepts.
    InvalidNumber { input: String },
    /// No dimension has this name.
    UnknownDimension { input: String },
}

impl Error {
    /// A stable snake_case code, as printed in the CLI's JSON errors, such as
    /// `"dimension_mismatch"`.
    pub fn code(&self) -> &'static str {
        match self {
            Error::UnknownUnit { .. } => "unknown_unit",
            Error::AmbiguousUnit { .. } => "ambiguous_unit",
            Error::DimensionMismatch { .. } => "dimension_mismatch",
            Error::InvalidNumber { .. } => "invalid_number",
            Error::UnknownDimension { .. } => "unknown_dimension",
        }
    }

    /// The one-line English description, the same text `Display` prints.
    pub fn message(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnknownUnit { input } => write!(
                f,
                "unknown unit \"{input}\" (run `units list` to see supported units)"
            ),
            Error::AmbiguousUnit { input, choices } => {
                write!(
                    f,
                    "ambiguous unit \"{input}\": write {}",
                    choices.join(" or ")
                )
            }
            Error::DimensionMismatch {
                from,
                to,
                from_dimension,
                to_dimension,
            } => write!(
                f,
                "cannot convert {from} ({from_dimension}) to {to} ({to_dimension})"
            ),
            Error::InvalidNumber { input } => write!(f, "invalid number \"{input}\""),
            Error::UnknownDimension { input } => write!(
                f,
                "unknown dimension \"{input}\" (use length, mass, volume, temperature or data)"
            ),
        }
    }
}

impl std::error::Error for Error {}
