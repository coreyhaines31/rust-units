//! The unit table. Every factor below is encoded from a published definition and is exact:
//!
//! - SI and metric prefixes: powers of ten of the metre, kilogram, litre (1 L = 1/1000 m³)
//!   and kelvin (0 °C = 273.15 K).
//! - The 1959 international yard and pound agreement: 1 yd = 0.9144 m and
//!   1 lb = 0.45359237 kg; so 1 in = 25.4 mm, 1 ft = 0.3048 m and 1 mi = 1760 yd = 1609.344 m.
//! - The international nautical mile: 1852 m.
//! - US customary volume: 1 US gal = 231 in³ = 3.785411784 L; qt = gal/4, pt = gal/8,
//!   cup = gal/16, fl oz = gal/128, tbsp = fl oz/2, tsp = tbsp/3.
//! - Imperial volume (UK Weights and Measures Act 1985): 1 imp gal = 4.54609 L; qt = gal/4,
//!   pt = gal/8, fl oz = gal/160; the imperial cup is half a pint (10 imp fl oz).
//! - Avoirdupois: 1 oz = lb/16, 1 st = 14 lb.
//! - Fahrenheit: °F = °C × 9/5 + 32, so K = (°F + 459.67) × 5/9.
//! - Data: 1 B = 8 bit; SI prefixes are powers of 1000 and IEC 80000-13 binary prefixes are
//!   powers of 1024.

use crate::unit::{Dimension, Unit};

use Dimension::{Data, Length, Mass, Temperature, Volume};

#[allow(clippy::too_many_arguments)]
const fn unit(
    id: &'static str,
    symbol: &'static str,
    name: &'static str,
    dimension: Dimension,
    system: &'static str,
    family: &'static str,
    num: u64,
    den: u64,
    symbols: &'static [&'static str],
    names: &'static [&'static str],
) -> Unit {
    Unit {
        id,
        symbol,
        name,
        dimension,
        system,
        symbols,
        names,
        family,
        num,
        den,
        off_num: 0,
        off_den: 1,
    }
}

// US gallon in m³: 231 in³ = 231 × 0.0254³ m³ = 3785411784 / 10^12.
const US_GAL_NUM: u64 = 3_785_411_784;
const US_GAL_DEN: u64 = 1_000_000_000_000;

// Imperial gallon in m³: 4.54609 L = 454609 / 10^8.
const IMP_GAL_NUM: u64 = 454_609;
const IMP_GAL_DEN: u64 = 100_000_000;

/// Every supported unit, grouped by dimension and, within a family, from small to large.
#[rustfmt::skip]
static UNITS: [Unit; 48] = [
    // Length
    unit("mm", "mm", "millimetre", Length, "SI", "metric", 1, 1000, &["mm"], &["millimetre", "millimetres", "millimeter", "millimeters"]),
    unit("cm", "cm", "centimetre", Length, "SI", "metric", 1, 100, &["cm"], &["cm", "centimetre", "centimetres", "centimeter", "centimeters"]),
    unit("m", "m", "metre", Length, "SI", "metric", 1, 1, &["m"], &["metre", "metres", "meter", "meters"]),
    unit("km", "km", "kilometre", Length, "SI", "metric", 1000, 1, &["km"], &["km", "kilometre", "kilometres", "kilometer", "kilometers"]),
    unit("in", "in", "inch", Length, "international", "imperial-length", 254, 10000, &["in", "\""], &["in", "inch", "inches"]),
    unit("ft", "ft", "foot", Length, "international", "imperial-length", 3048, 10000, &["ft", "'"], &["ft", "foot", "feet"]),
    unit("yd", "yd", "yard", Length, "international", "imperial-length", 9144, 10000, &["yd"], &["yd", "yds", "yard", "yards"]),
    unit("mi", "mi", "mile", Length, "international", "imperial-length", 1_609_344, 1000, &["mi"], &["mi", "mile", "miles", "statute-mile", "statute-miles"]),
    unit("nmi", "nmi", "nautical mile", Length, "international", "", 1852, 1, &["nmi", "NM"], &["nmi", "nautical-mile", "nautical-miles"]),
    // Mass
    unit("mg", "mg", "milligram", Mass, "SI", "metric", 1, 1_000_000, &["mg"], &["milligram", "milligrams", "milligramme", "milligrammes"]),
    unit("g", "g", "gram", Mass, "SI", "metric", 1, 1000, &["g"], &["g", "gram", "grams", "gramme", "grammes"]),
    unit("kg", "kg", "kilogram", Mass, "SI", "metric", 1, 1, &["kg"], &["kg", "kgs", "kilogram", "kilograms", "kilogramme", "kilogrammes", "kilo", "kilos"]),
    unit("t", "t", "tonne", Mass, "metric", "metric", 1000, 1, &["t"], &["t", "tonne", "tonnes", "metric-ton", "metric-tons"]),
    unit("oz", "oz", "ounce", Mass, "international", "avoirdupois", 45_359_237, 1_600_000_000, &["oz"], &["oz", "ounce", "ounces"]),
    unit("lb", "lb", "pound", Mass, "international", "avoirdupois", 45_359_237, 100_000_000, &["lb"], &["lb", "lbs", "pound", "pounds"]),
    unit("st", "st", "stone", Mass, "imperial", "", 635_029_318, 100_000_000, &["st"], &["st", "stone", "stones"]),
    // Volume
    unit("ml", "mL", "millilitre", Volume, "metric", "metric", 1, 1_000_000, &["ml", "mL"], &["millilitre", "millilitres", "milliliter", "milliliters"]),
    unit("l", "L", "litre", Volume, "metric", "metric", 1, 1000, &["l", "L"], &["l", "litre", "litres", "liter", "liters"]),
    unit("m3", "m³", "cubic metre", Volume, "SI", "metric", 1, 1, &["m3", "m³", "m^3"], &["cubic-metre", "cubic-metres", "cubic-meter", "cubic-meters"]),
    unit("us-tsp", "US tsp", "US teaspoon", Volume, "US customary", "us-volume", US_GAL_NUM, US_GAL_DEN * 768, &[], &["us-tsp", "tsp", "tsps", "teaspoon", "teaspoons", "us-teaspoon", "us-teaspoons"]),
    unit("us-tbsp", "US tbsp", "US tablespoon", Volume, "US customary", "us-volume", US_GAL_NUM, US_GAL_DEN * 256, &[], &["us-tbsp", "tbsp", "tbsps", "tablespoon", "tablespoons", "us-tablespoon", "us-tablespoons"]),
    unit("us-fl-oz", "US fl oz", "US fluid ounce", Volume, "US customary", "us-volume", US_GAL_NUM, US_GAL_DEN * 128, &[], &["us-fl-oz", "us-floz", "us-fluid-ounce", "us-fluid-ounces", "fl-oz-us"]),
    unit("us-cup", "US cup", "US cup", Volume, "US customary", "us-volume", US_GAL_NUM, US_GAL_DEN * 16, &[], &["us-cup", "us-cups", "cup-us"]),
    unit("us-pt", "US pt", "US pint", Volume, "US customary", "us-volume", US_GAL_NUM, US_GAL_DEN * 8, &[], &["us-pt", "us-pint", "us-pints", "pt-us"]),
    unit("us-qt", "US qt", "US quart", Volume, "US customary", "us-volume", US_GAL_NUM, US_GAL_DEN * 4, &[], &["us-qt", "us-quart", "us-quarts", "qt-us"]),
    unit("us-gal", "US gal", "US gallon", Volume, "US customary", "us-volume", US_GAL_NUM, US_GAL_DEN, &[], &["us-gal", "us-gallon", "us-gallons", "gal-us"]),
    unit("imp-fl-oz", "imp fl oz", "imperial fluid ounce", Volume, "imperial", "imperial-volume", IMP_GAL_NUM, IMP_GAL_DEN * 160, &[], &["imp-fl-oz", "imp-floz", "imperial-fl-oz", "imperial-fluid-ounce", "imperial-fluid-ounces", "uk-fl-oz"]),
    unit("imp-cup", "imp cup", "imperial cup", Volume, "imperial", "imperial-volume", IMP_GAL_NUM, IMP_GAL_DEN * 16, &[], &["imp-cup", "imp-cups", "imperial-cup", "imperial-cups", "uk-cup"]),
    unit("imp-pt", "imp pt", "imperial pint", Volume, "imperial", "imperial-volume", IMP_GAL_NUM, IMP_GAL_DEN * 8, &[], &["imp-pt", "imperial-pint", "imperial-pints", "uk-pint", "uk-pt"]),
    unit("imp-qt", "imp qt", "imperial quart", Volume, "imperial", "imperial-volume", IMP_GAL_NUM, IMP_GAL_DEN * 4, &[], &["imp-qt", "imperial-quart", "imperial-quarts", "uk-quart", "uk-qt"]),
    unit("imp-gal", "imp gal", "imperial gallon", Volume, "imperial", "imperial-volume", IMP_GAL_NUM, IMP_GAL_DEN, &[], &["imp-gal", "imperial-gallon", "imperial-gallons", "uk-gal", "uk-gallon", "uk-gallons"]),
    // Temperature
    Unit {
        off_num: 27315,
        off_den: 100,
        ..unit("C", "°C", "degree Celsius", Temperature, "SI", "", 1, 1, &["C", "°C", "℃"], &["c", "°c", "degc", "deg-c", "celsius", "degree-celsius", "degrees-celsius", "centigrade"])
    },
    Unit {
        off_num: 45967,
        off_den: 180,
        ..unit("F", "°F", "degree Fahrenheit", Temperature, "US customary", "", 5, 9, &["F", "°F", "℉"], &["f", "°f", "degf", "deg-f", "fahrenheit", "degree-fahrenheit", "degrees-fahrenheit"])
    },
    unit("K", "K", "kelvin", Temperature, "SI", "", 1, 1, &["K"], &["k", "kelvin", "kelvins"]),
    // Data sizes are case-sensitive symbols (`MB` is a megabyte, `Mb` a megabit); their names
    // ignore case.
    unit("bit", "bit", "bit", Data, "IEC", "bits", 1, 1, &["b"], &["bit", "bits"]),
    unit("kbit", "kbit", "kilobit", Data, "SI", "bits", 1000, 1, &["kb", "Kb"], &["kbit", "kbits", "kilobit", "kilobits"]),
    unit("Mbit", "Mbit", "megabit", Data, "SI", "bits", 1_000_000, 1, &["Mb"], &["mbit", "mbits", "megabit", "megabits"]),
    unit("Gbit", "Gbit", "gigabit", Data, "SI", "bits", 1_000_000_000, 1, &["Gb"], &["gbit", "gbits", "gigabit", "gigabits"]),
    unit("Tbit", "Tbit", "terabit", Data, "SI", "bits", 1_000_000_000_000, 1, &["Tb"], &["tbit", "tbits", "terabit", "terabits"]),
    unit("B", "B", "byte", Data, "IEC", "bytes", 8, 1, &["B"], &["byte", "bytes", "octet", "octets"]),
    unit("kB", "kB", "kilobyte", Data, "SI", "bytes-si", 8000, 1, &["kB", "KB"], &["kilobyte", "kilobytes"]),
    unit("MB", "MB", "megabyte", Data, "SI", "bytes-si", 8_000_000, 1, &["MB"], &["megabyte", "megabytes"]),
    unit("GB", "GB", "gigabyte", Data, "SI", "bytes-si", 8_000_000_000, 1, &["GB"], &["gigabyte", "gigabytes"]),
    unit("TB", "TB", "terabyte", Data, "SI", "bytes-si", 8_000_000_000_000, 1, &["TB"], &["terabyte", "terabytes"]),
    unit("KiB", "KiB", "kibibyte", Data, "IEC", "bytes-iec", 8192, 1, &["KiB"], &["kibibyte", "kibibytes"]),
    unit("MiB", "MiB", "mebibyte", Data, "IEC", "bytes-iec", 8_388_608, 1, &["MiB"], &["mebibyte", "mebibytes"]),
    unit("GiB", "GiB", "gibibyte", Data, "IEC", "bytes-iec", 8_589_934_592, 1, &["GiB"], &["gibibyte", "gibibytes"]),
    unit("TiB", "TiB", "tebibyte", Data, "IEC", "bytes-iec", 8_796_093_022_208, 1, &["TiB"], &["tebibyte", "tebibytes"]),
];

/// Every supported unit, grouped by dimension and, within a family, from small to large.
pub fn all() -> &'static [Unit] {
    &UNITS
}

/// The units of one dimension, in table order.
pub fn list(d: Dimension) -> Vec<&'static Unit> {
    UNITS.iter().filter(|u| u.dimension == d).collect()
}

/// Spellings that name a quantity measured differently in US customary and imperial units,
/// with the ids to write instead. `folded` is already lowercased.
pub(crate) fn ambiguous_choices(folded: &str) -> &'static [&'static str] {
    match folded {
        "gal" | "gals" | "gallon" | "gallons" => &["us-gal", "imp-gal"],
        "qt" | "qts" | "quart" | "quarts" => &["us-qt", "imp-qt"],
        "pt" | "pts" | "pint" | "pints" => &["us-pt", "imp-pt"],
        "cup" | "cups" => &["us-cup", "imp-cup"],
        "fl-oz" | "floz" | "fluid-ounce" | "fluid-ounces" => &["us-fl-oz", "imp-fl-oz"],
        "ton" | "tons" => &["t"],
        _ => &[],
    }
}
