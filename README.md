# rust-units

Rust library and CLI that converts and formats length, mass, volume, temperature, and data sizes.

This is the Rust version of [blood-units](https://github.com/coreyhaines31/blood-units), with the same units, spellings, commands and output. The Go version is [go-units](https://github.com/coreyhaines31/go-units).

`rust-units` converts a value between units of the same dimension using exact fractions, so 1 mi is exactly 1.609344 km and 98.6 °F is exactly 37 °C. It accepts common names and aliases, refuses to mix dimensions, and formats a value with a chosen number of decimals, optionally picking a readable unit (1536 MiB shows as 1.5 GiB). It is an embeddable library for other Rust code plus a small `units` command. It makes no network calls, needs no account, and collects nothing.

## Supported units

| Dimension | Units (ids) |
|---|---|
| length | `mm`, `cm`, `m`, `km`, `in`, `ft`, `yd`, `mi`, `nmi` |
| mass | `mg`, `g`, `kg`, `t`, `oz`, `lb`, `st` |
| volume | `ml`, `l`, `m3`, `us-tsp`, `us-tbsp`, `us-fl-oz`, `us-cup`, `us-pt`, `us-qt`, `us-gal`, `imp-fl-oz`, `imp-cup`, `imp-pt`, `imp-qt`, `imp-gal` |
| temperature | `C`, `F`, `K` |
| data | `bit`, `kbit`, `Mbit`, `Gbit`, `Tbit`, `B`, `kB`, `MB`, `GB`, `TB` (powers of 1000), `KiB`, `MiB`, `GiB`, `TiB` (powers of 1024) |

`units list` prints every unit with its symbol, name and exact definition, and `units info <unit>` prints every spelling one unit accepts.

### How spellings match

- Names and aliases ignore case: `km`, `KM`, `kilometers`, `Kilometres` all mean the kilometre. Spaces, underscores and hyphens are interchangeable and dots are ignored, so `us fl oz`, `us_fl_oz` and `US fl. oz.` are the same.
- Data-size symbols keep their case, so bits and bytes stay distinct: `MB` is a megabyte, `Mb` a megabit, `b` a bit and `B` a byte. `mb` is refused as ambiguous. Names such as `megabytes` and `megabits` still ignore case.
- Bare `gal`, `qt`, `pt`, `cup` and `fl oz` are refused because US customary and imperial units differ. Write `us-gal` or `imp-gal`, and so on. `tsp` and `tbsp` mean the US units.
- Converting between dimensions, such as `kg` to `m`, fails with `Error::DimensionMismatch`.

### Numbers

Values are exact rational numbers (big-integer numerator and denominator, from the `num-rational` crate), never floating point. Every factor is stored as an exact fraction of its dimension's base unit (m, kg, m³, K, bit), and temperatures add an exact offset. A conversion multiplies and divides fractions, so results carry no rounding error until you format them, and a round trip returns the starting value exactly.

Input numbers may be integers (`-40`), decimals (`98.6`, `.5`), scientific notation (`1.5e3`, exponent at most 30) or fractions (`1/3`), up to 64 characters. Spaces, digit separators, `nan` and `inf` are refused with `Error::InvalidNumber`. Formatting rounds halves away from zero.

## Build

Install Rust 1.85 or newer (for example with [rustup](https://rustup.rs)), then build from the repository root:

```sh
cargo build --release      # the CLI is target/release/units
cargo test
tools/smoke.sh             # CLI smoke test against target/release/units
```

To install the command on your `PATH`, run `cargo install --path .`.

## CLI

```text
$ units convert 10 km mi
6.213712 mi
$ units convert 98.6 F C
37 °C
$ units convert 1 imp-gal l
4.54609 L
$ units convert 1 us-gal l
3.785411784 L
$ units convert 1536 MiB GiB
1.5 GiB
$ units convert 1536 MiB          # no target: pick a readable unit
1.5 GiB
$ units convert 1 m ft --decimals 3
3.281 ft
$ units convert 10 km mi --json
{"value":"10","from":"km","to":"mi","dimension":"length","result":6.213712,"text":"6.213712 mi","exact":"78125/12573"}
$ units convert 1 kg m
units: cannot convert kg (mass) to m (length)
$ units list length
length (base unit: m)
  mm        mm         millimetre            1 mm = 0.001 m
  ...
```

- `units convert <value> <from> [<to> | auto]` converts. Without `--decimals`, results round to at most 6 digits after the point with trailing zeros removed; `--decimals N` (0 to 30) prints exactly N digits. With `--json`, `exact` holds the exact result as a decimal, or as a fraction when the decimal repeats.
- `units list [dimension]` and `units info <unit>` describe units; both take `--json`.
- `--help` prints usage and `--version` the version.
- The exit status is 0 on success, 1 for bad input (an invalid number, an unknown or ambiguous unit, or mismatched dimensions) and 2 for a usage error. With `--json`, errors are printed on standard output as `{"error":{"code":"...","message":"..."}}`.

## Library

Add the crate to another Rust project from Git:

```toml
[dependencies]
units = { git = "https://github.com/coreyhaines31/rust-units" }
```

```rust
use units::{convert, convert_text, format, format_best, format_trimmed, lookup, parse_value, Error};

fn main() -> Result<(), Error> {
    // Convert text input and format the result.
    let c = convert_text("98.6", "F", "C")?;                         // exactly 37
    assert_eq!(format_trimmed(&c, lookup("C")?, 2), "37 °C");

    // Convert an exact value between two spellings.
    let km = parse_value("10")?;
    let mi = convert(&km, "kilometres", "mi")?;                       // exactly 78125/12573
    assert_eq!(format(&mi, lookup("mi")?, 3), "6.214 mi");

    // Pick a readable unit for display.
    let mib = lookup("MiB")?;
    assert_eq!(format_best(&parse_value("1536")?, mib, 2), "1.5 GiB");

    // Handle errors.
    match convert_text("1", "kg", "m") {
        Err(Error::DimensionMismatch { .. }) => {}                    // kg is mass, m is length
        other => panic!("expected a dimension mismatch, got {other:?}"),
    }
    Ok(())
}
```

Main items (all at the crate root):

| Item | What it does |
|---|---|
| `lookup(s) -> Result<&Unit, Error>` | finds a unit by id, symbol, name or alias; fails `UnknownUnit` or `AmbiguousUnit` |
| `parse_value(s) -> Result<Rational, Error>` | parses a number exactly; fails `InvalidNumber` |
| `convert_units(&v, from, to)`, `convert(&v, "from", "to")`, `convert_text("v", "from", "to")` | convert exactly; fail `DimensionMismatch` (and the lookup and number errors) |
| `format(&v, unit, decimals)`, `format_trimmed(&v, unit, max_decimals)`, `format_number(&v, decimals)`, `format_number_trimmed(&v, max_decimals)` | format with a fixed or maximum number of decimals (at most `MAX_DECIMALS`, 30) |
| `format_exact(&v)`, `format_exact_decimal(&v)`, `format_fraction(&v)` | print an exact value as a terminating decimal or a fraction such as `5/9` |
| `best_unit(&v, unit)`, `format_best(&v, unit, max_decimals)`, `ladder(unit)` | pick the largest unit on the same ladder in which the value is at least 1 |
| `all()`, `list(dimension)`, `dimensions()`, `"length".parse::<Dimension>()` | enumerate units and dimensions |

`Rational` is `num_rational::BigRational`. `Error` is one enum with a variant per failure; its `Display` (and `.message()`) gives a one-line English description and `.code()` the snake_case code the CLI prints in JSON. `Unit::factor()` and `Unit::offset()` return the exact definition: a value `v` in a unit equals `v × factor + offset` in the base unit.

### Dependencies

The crate uses `num-bigint`, `num-rational`, `num-integer` and `num-traits` (MIT or Apache-2.0) for exact big-integer fractions. Everything else, including JSON output, uses only the standard library. `Cargo.lock` is committed.

## Limits of v1

- Only the five dimensions and the units above. No speed, area, pressure, energy, time or compound units (such as km/h), and no unit arithmetic.
- No US survey foot or mile, US dry measures, troy or apothecary weights, US short or long tons (a bare `ton` is refused; `t` is the metric tonne), or Rankine.
- `best_unit` walks one ladder: metric, imperial length, avoirdupois, US volume, imperial volume, decimal bytes, binary bytes or bits. It never switches systems, and a plain `B` uses the binary ladder.
- English names only, and numbers use `.` as the decimal point. Formatting does not add digit grouping or localize symbols.

## Data source and license

No third-party dataset is bundled. The conversion factors are encoded from standard definitions: SI and its prefixes, the international yard and pound agreement of 1959 (1 yd = 0.9144 m, 1 lb = 0.45359237 kg), US customary volume (1 US gal = 231 in³), imperial volume (1 imp gal = 4.54609 L, UK Weights and Measures Act 1985), the Fahrenheit scale, and the binary prefixes named in IEC 80000-13. No standards text is copied. [NOTICE](NOTICE) lists each definition. The unit table holds the same records as blood-units; a test compares `units list --json` with the Blood CLI's output.

rust-units is MIT licensed ([LICENSE](LICENSE), Copyright (c) 2026 Corey Haines). Its dependencies are the `num` crates listed above (MIT or Apache-2.0), which Cargo downloads at build time.

## Related

[Calculators for Life](https://calculatorsforlife.com) is a collection of free online calculators and cost estimators.

## Other Rust base libraries

- [rust-currency](https://github.com/coreyhaines31/rust-currency): looks up ISO 4217 currencies and their minor units, and rounds and formats an amount for a locale
- [rust-countries](https://github.com/coreyhaines31/rust-countries): normalizes country names and codes to ISO 3166 codes and lists states and provinces
- [rust-language-tags](https://github.com/coreyhaines31/rust-language-tags): parses and canonicalizes BCP 47 language tags and reports the language and script
- [rust-holidays](https://github.com/coreyhaines31/rust-holidays): checks public holidays and business days for a country and adds a number of business days
- [rust-recurrence](https://github.com/coreyhaines31/rust-recurrence): parses an iCalendar RRULE and lists the dates it produces
- [rust-file-types](https://github.com/coreyhaines31/rust-file-types): identifies a file from its leading bytes and extension and returns the MIME type
- [rust-slugs](https://github.com/coreyhaines31/rust-slugs): turns a title into a URL slug, including accents and non-Latin scripts
- [rust-cron](https://github.com/coreyhaines31/rust-cron): parses a cron expression and returns the next run times
- [rust-test-data](https://github.com/coreyhaines31/rust-test-data): generates fake names, emails, addresses, and dates from a seed
