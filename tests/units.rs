//! Library tests, ported from the Blood version's units/units_tests.blood.

use units::{
    all, convert, convert_text, dimensions, format, format_best, format_number,
    format_number_trimmed, format_trimmed, list, lookup, parse_value, Dimension, Error, Rational,
};

/// The exact result of a conversion as a decimal with up to 12 digits after the point.
fn conv(value: &str, from: &str, to: &str) -> String {
    format_number_trimmed(&convert_text(value, from, to).unwrap(), 12)
}

/// The exact result as a canonical fraction, such as `"5/9"`.
fn ratio(value: &str, from: &str, to: &str) -> String {
    units::format_fraction(&convert_text(value, from, to).unwrap())
}

/// What `lookup(s)` did: `ok:<id>`, `unknown:<input>` or `ambiguous:<choices>`.
fn found(s: &str) -> String {
    match lookup(s) {
        Ok(u) => format!("ok:{}", u.id),
        Err(Error::UnknownUnit { input }) => format!("unknown:{input}"),
        Err(Error::AmbiguousUnit { choices, .. }) => format!("ambiguous:{}", choices.join(",")),
        Err(e) => panic!("unexpected error {e:?}"),
    }
}

/// What `convert_text` did, naming the failure when it failed.
fn outcome(value: &str, from: &str, to: &str) -> String {
    match convert_text(value, from, to) {
        Ok(v) => format!("ok:{}", format_number_trimmed(&v, 12)),
        Err(Error::InvalidNumber { input }) => format!("invalid:{input}"),
        Err(Error::UnknownUnit { input }) => format!("unknown:{input}"),
        Err(Error::AmbiguousUnit { input, .. }) => format!("ambiguous:{input}"),
        Err(Error::DimensionMismatch {
            from,
            to,
            from_dimension,
            to_dimension,
        }) => format!("mismatch:{from} {to} {from_dimension} {to_dimension}"),
        Err(e) => panic!("unexpected error {e:?}"),
    }
}

fn num(s: &str) -> Rational {
    parse_value(s).unwrap()
}

#[test]
fn length_conversions_use_the_1959_international_yard() {
    assert_eq!(conv("1", "mi", "km"), "1.609344");
    assert_eq!(conv("1", "in", "mm"), "25.4");
    assert_eq!(conv("1", "ft", "m"), "0.3048");
    assert_eq!(conv("1", "yd", "m"), "0.9144");
    assert_eq!(conv("1", "mi", "ft"), "5280");
    assert_eq!(conv("1", "nmi", "m"), "1852");
    assert_eq!(conv("1", "km", "cm"), "100000");
    assert_eq!(conv("10", "km", "mi"), "6.213711922373");
    assert_eq!(ratio("10", "km", "mi"), "78125/12573");
}

#[test]
fn temperature_conversions_are_exact() {
    assert_eq!(conv("100", "C", "F"), "212");
    assert_eq!(conv("100", "C", "K"), "373.15");
    assert_eq!(conv("212", "F", "K"), "373.15");
    assert_eq!(conv("-40", "C", "F"), "-40");
    assert_eq!(conv("-40", "F", "C"), "-40");
    assert_eq!(conv("98.6", "F", "C"), "37");
    assert_eq!(conv("0", "K", "C"), "-273.15");
    assert_eq!(conv("0", "K", "F"), "-459.67");
    assert_eq!(ratio("1", "F", "C"), "-155/9");
}

#[test]
fn mass_conversions_use_the_international_pound() {
    assert_eq!(conv("1", "lb", "kg"), "0.45359237");
    assert_eq!(conv("16", "oz", "lb"), "1");
    assert_eq!(conv("1", "st", "lb"), "14");
    assert_eq!(conv("1", "t", "kg"), "1000");
    assert_eq!(conv("1", "kg", "mg"), "1000000");
    assert_eq!(conv("1", "oz", "g"), "28.349523125");
}

#[test]
fn us_and_imperial_gallons_differ() {
    assert_eq!(conv("1", "us-gal", "l"), "3.785411784");
    assert_eq!(conv("1", "imp-gal", "l"), "4.54609");
    assert_eq!(conv("1", "imp-gal", "ml"), "4546.09");
    assert_eq!(ratio("1", "imp-gal", "us-gal"), "568261250/473176473");
    assert_eq!(conv("1", "imp-gal", "us-gal"), "1.200949925505");
    assert_eq!(conv("1", "us-gal", "us-fl-oz"), "128");
    assert_eq!(conv("1", "imp-gal", "imp-fl-oz"), "160");
    assert_eq!(conv("1", "us-tbsp", "us-tsp"), "3");
    assert_eq!(conv("1", "us-cup", "ml"), "236.5882365");
    assert_eq!(conv("1", "imp-pt", "ml"), "568.26125");
    assert_eq!(conv("1", "us-pt", "ml"), "473.176473");
    assert_eq!(conv("1", "us-tsp", "ml"), "4.92892159375");
    assert_eq!(conv("1", "m3", "l"), "1000");
}

#[test]
fn data_sizes_keep_decimal_binary_bits_and_bytes_apart() {
    assert_eq!(conv("1", "KiB", "B"), "1024");
    assert_eq!(conv("1", "kB", "B"), "1000");
    assert_eq!(conv("1536", "MiB", "GiB"), "1.5");
    assert_eq!(conv("1", "GB", "MB"), "1000");
    assert_eq!(conv("1", "TiB", "GiB"), "1024");
    assert_eq!(conv("1", "B", "bit"), "8");
    assert_eq!(conv("1", "MB", "Mb"), "8");
    assert_eq!(conv("1", "GiB", "GB"), "1.073741824");
}

#[test]
fn round_trips_return_the_starting_value_exactly() {
    let pairs = [
        ("km", "mi"),
        ("F", "C"),
        ("C", "K"),
        ("lb", "kg"),
        ("us-gal", "imp-gal"),
        ("us-tsp", "imp-fl-oz"),
        ("MiB", "kB"),
        ("oz", "st"),
        ("nmi", "yd"),
    ];
    let values = ["0", "1", "-17.5", "98.6", "1/3", "123456789.123456789"];
    for (a, b) in pairs {
        for v in values {
            let start = num(v);
            let there = convert(&start, a, b).unwrap();
            let back = convert(&there, b, a).unwrap();
            assert_eq!(back, start, "{v} {a} -> {b} -> {a}");
        }
    }
}

#[test]
fn different_dimensions_are_refused() {
    assert_eq!(outcome("1", "kg", "m"), "mismatch:kg m mass length");
    assert_eq!(outcome("1", "C", "B"), "mismatch:C B temperature data");
    let e = Error::DimensionMismatch {
        from: "C".into(),
        to: "MB".into(),
        from_dimension: Dimension::Temperature,
        to_dimension: Dimension::Data,
    };
    assert_eq!(e.to_string(), "cannot convert C (temperature) to MB (data)");
    assert_eq!(outcome("1", "l", "kg"), "mismatch:l kg volume mass");
}

#[test]
fn unknown_units_are_refused() {
    assert_eq!(found("furlong"), "unknown:furlong");
    assert_eq!(found(""), "unknown:");
    assert_eq!(found("  "), "unknown:  ");
    assert_eq!(outcome("1", "km", "parsec"), "unknown:parsec");
    assert_eq!(outcome("1", "parsec", "km"), "unknown:parsec");
    assert_eq!(
        Error::UnknownUnit { input: "x".into() }.to_string(),
        "unknown unit \"x\" (run `units list` to see supported units)"
    );
}

#[test]
fn aliases_and_case() {
    let cases = [
        ("kilometers", "km"),
        ("kilometres", "km"),
        ("KM", "km"),
        ("Kilometre", "km"),
        ("feet", "ft"),
        ("lbs", "lb"),
        ("Pounds", "lb"),
        ("°C", "C"),
        ("celsius", "C"),
        ("Fahrenheit", "F"),
        ("k", "K"),
        ("us gallon", "us-gal"),
        ("Imperial_Gallons", "imp-gal"),
        ("US fl. oz.", "us-fl-oz"),
        ("tsp", "us-tsp"),
        ("mL", "ml"),
        ("L", "l"),
        ("m³", "m3"),
        ("Megabytes", "MB"),
        ("gibibytes", "GiB"),
    ];
    for (spelling, id) in cases {
        assert_eq!(lookup(spelling).unwrap().id, id, "{spelling}");
    }
}

#[test]
fn bits_and_bytes_stay_distinct() {
    assert_eq!(lookup("MB").unwrap().id, "MB");
    assert_eq!(lookup("Mb").unwrap().id, "Mbit");
    assert_eq!(lookup("b").unwrap().id, "bit");
    assert_eq!(lookup("B").unwrap().id, "B");
    assert_eq!(lookup("megabits").unwrap().id, "Mbit");
    assert_eq!(found("mb"), "ambiguous:Mb,MB");
    assert_eq!(found("MM"), "ambiguous:mm");
    assert_eq!(found("kib"), "ambiguous:KiB");
}

#[test]
fn bare_volume_names_that_differ_between_us_and_imperial_are_ambiguous() {
    assert_eq!(found("gal"), "ambiguous:us-gal,imp-gal");
    assert_eq!(found("Pints"), "ambiguous:us-pt,imp-pt");
    assert_eq!(found("fl oz"), "ambiguous:us-fl-oz,imp-fl-oz");
    assert_eq!(found("cup"), "ambiguous:us-cup,imp-cup");
    assert_eq!(found("tons"), "ambiguous:t");
    assert_eq!(outcome("1", "gal", "l"), "ambiguous:gal");
    let e = Error::AmbiguousUnit {
        input: "gal".into(),
        choices: vec!["us-gal".into(), "imp-gal".into()],
    };
    assert_eq!(
        e.to_string(),
        "ambiguous unit \"gal\": write us-gal or imp-gal"
    );
}

#[test]
fn every_id_looks_up_its_own_unit() {
    for u in all() {
        assert_eq!(lookup(u.id).unwrap().id, u.id);
        for s in u.symbols {
            assert_eq!(lookup(s).unwrap().id, u.id, "symbol {s}");
        }
        for n in u.names {
            assert_eq!(lookup(n).unwrap().id, u.id, "name {n}");
        }
    }
}

#[test]
fn list_groups_units_by_dimension() {
    assert_eq!(list(Dimension::Length).len(), 9);
    assert_eq!(list(Dimension::Mass).len(), 7);
    assert_eq!(list(Dimension::Volume).len(), 15);
    assert_eq!(list(Dimension::Temperature).len(), 3);
    assert_eq!(list(Dimension::Data).len(), 14);
    let total: usize = dimensions().into_iter().map(|d| list(d).len()).sum();
    assert_eq!(total, all().len());
    assert_eq!("Length".parse::<Dimension>(), Ok(Dimension::Length));
    assert_eq!("data".parse::<Dimension>(), Ok(Dimension::Data));
    assert_eq!(
        "speed".parse::<Dimension>(),
        Err(Error::UnknownDimension {
            input: "speed".into()
        })
    );
}

#[test]
fn formatting_with_decimals_and_symbols() {
    let gib = lookup("GiB").unwrap();
    assert_eq!(format(&num("1.5"), gib, 2), "1.50 GiB");
    assert_eq!(format(&num("2.5"), gib, 0), "3 GiB");
    assert_eq!(format(&num("-2.5"), gib, 0), "-3 GiB");
    assert_eq!(format(&num("-0.001"), gib, 2), "0.00 GiB");
    assert_eq!(format_number(&num("1/3"), 4), "0.3333");
    assert_eq!(format_number(&num("2/3"), 4), "0.6667");
    assert_eq!(format_number_trimmed(&num("1.5000"), 6), "1.5");
    assert_eq!(format_number_trimmed(&num("2"), 6), "2");
    assert_eq!(format_number_trimmed(&num("-0.0000001"), 6), "0");
    assert_eq!(format_number_trimmed(&num("100"), 0), "100");
    assert_eq!(format_trimmed(&num("37"), lookup("C").unwrap(), 2), "37 °C");
    assert_eq!(
        format(&num("1"), lookup("us-gal").unwrap(), 1),
        "1.0 US gal"
    );
}

#[test]
fn exact_values_print_as_decimals_or_fractions() {
    assert_eq!(units::format_exact(&num("373.15")), "373.15");
    assert_eq!(units::format_exact(&num("-40")), "-40");
    assert_eq!(units::format_exact(&num("1/8")), "0.125");
    assert_eq!(units::format_exact(&num("-5/9")), "-5/9");
    assert_eq!(units::format_exact_decimal(&num("1/3")), None);
}

#[test]
fn best_unit_picks_a_readable_size() {
    let mib = lookup("MiB").unwrap();
    let cases = [
        ("1536", "MiB", 2, "1.5 GiB"),
        ("0.5", "MiB", 2, "512 KiB"),
        ("1500", "m", 2, "1.5 km"),
        ("0.25", "m", 2, "25 cm"),
        ("1500", "kB", 2, "1.5 MB"),
        ("2048", "B", 2, "2 KiB"),
        ("0.001", "mm", 3, "0.001 mm"),
        ("-2000", "g", 2, "-2 kg"),
        ("48", "us-tsp", 2, "1 US cup"),
        ("98.6", "F", 1, "98.6 °F"),
    ];
    for (v, u, d, want) in cases {
        assert_eq!(format_best(&num(v), lookup(u).unwrap(), d), want, "{v} {u}");
    }
    assert_eq!(format_best(&num("0"), mib, 2), "0 MiB");
}

#[test]
fn invalid_numbers_are_refused() {
    let bad = [
        "", "abc", "1.2.3", "nan", "inf", "1e", "1,000", "1_000", " 5", "--5", "0x10", "1/0",
        "1e999", "1e31",
    ];
    for s in bad {
        assert_eq!(outcome(s, "m", "km"), format!("invalid:{s}"));
    }
    assert!(num("1e30").is_integer());
    assert_eq!(num("-40"), Rational::from_integer((-40).into()));
    assert_eq!(num("+5"), Rational::from_integer(5.into()));
    assert_eq!(units::format_fraction(&num(".5")), "1/2");
    assert_eq!(units::format_fraction(&num("1.5e-3")), "3/2000");
    assert_eq!(
        Error::InvalidNumber { input: "x".into() }.to_string(),
        "invalid number \"x\""
    );
}
