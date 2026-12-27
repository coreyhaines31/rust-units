//! The `units` command: converts values, lists units and describes one unit.

use num_traits::{One, Zero};
use units::{Dimension, Error, Unit, MAX_DECIMALS, VERSION};

/// Printed for `--help` and `help`. Like the Blood version, it ends without a newline.
pub const USAGE: &str = r#"units: convert and format length, mass, volume, temperature and data sizes

Usage:
  units convert <value> <from> [<to> | auto] [--decimals N] [--json]
  units list [length | mass | volume | temperature | data] [--json]
  units info <unit> [--json]
  units --help | --version

Commands:
  convert   Convert a value. With no <to>, or with "auto", pick a readable unit
            from the same family (1536 MiB shows as 1.5 GiB).
  list      List supported units with their ids, symbols, names and factors.
  info      Show one unit and every spelling it accepts.

Options:
  -d, --decimals N   Print exactly N digits after the point (0 to 30). Without it,
                     results are rounded to 6 digits and trailing zeros removed.
  --json             Print JSON on standard output, errors included.
  -h, --help         Print this help.
  -V, --version      Print the version.

Examples:
  units convert 10 km mi
  units convert 98.6 F C
  units convert 1 imp-gal l
  units convert 1536 MiB GiB
  units convert 1536 MiB
  units convert 2 "us fl oz" ml --decimals 2
  units list length --json

Volume units that differ between US customary and imperial need a prefix:
us-gal or imp-gal, us-pt or imp-pt, and so on. Quote spellings with spaces.

Exit status: 0 on success, 1 for bad input (an invalid number, an unknown or
ambiguous unit, or units of different dimensions), 2 for a usage error."#;

/// Digits after the point when `--decimals` is not given.
const DEFAULT_DECIMALS: usize = 6;

/// What one run printed and its exit status.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub code: u8,
    pub out: String,
    pub err: String,
}

impl Outcome {
    fn ok(out: impl Into<String>) -> Self {
        Outcome {
            code: 0,
            out: out.into(),
            err: String::new(),
        }
    }
}

/// The parsed command line.
#[derive(Default)]
struct Args {
    positionals: Vec<String>,
    json: bool,
    help: bool,
    version: bool,
    decimals: Option<usize>,
    /// The first usage problem found, if any.
    problem: Option<String>,
}

fn parse_args(args: &[String]) -> Args {
    let mut a = Args::default();
    let mut it = args.iter();
    while let Some(t) = it.next() {
        match t.as_str() {
            "--json" => a.json = true,
            "-h" | "--help" => a.help = true,
            "-V" | "--version" => a.version = true,
            "-d" | "--decimals" => {
                let value = it.next().map(String::as_str).unwrap_or("");
                set_decimals(&mut a, value);
            }
            _ if t.starts_with("--decimals=") => set_decimals(&mut a, &t["--decimals=".len()..]),
            _ if t.starts_with('-') && t.len() > 1 && !looks_numeric(t) => {
                a.problem
                    .get_or_insert_with(|| format!("unknown option \"{t}\""));
            }
            _ => a.positionals.push(t.clone()),
        }
    }
    a
}

fn set_decimals(a: &mut Args, value: &str) {
    match value.parse::<usize>() {
        Ok(n) if n <= MAX_DECIMALS => a.decimals = Some(n),
        _ => {
            a.problem.get_or_insert_with(|| {
                format!("--decimals takes a whole number from 0 to {MAX_DECIMALS}")
            });
        }
    }
}

/// A leading `-` followed by a digit or a dot is a negative number, not an option.
fn looks_numeric(t: &str) -> bool {
    matches!(t.as_bytes().get(1), Some(c) if c.is_ascii_digit() || *c == b'.')
}

/// Runs the command line `args` (without the program name) and returns what to print.
pub fn run(args: &[String]) -> Outcome {
    let a = parse_args(args);
    if a.help {
        return Outcome::ok(USAGE);
    }
    if a.version {
        return Outcome::ok(format!("units {VERSION}\n"));
    }
    if let Some(problem) = &a.problem {
        return usage_error(problem, a.json);
    }
    let Some((cmd, rest)) = a.positionals.split_first() else {
        return usage_error("missing command", a.json);
    };
    match cmd.as_str() {
        "help" => Outcome::ok(USAGE),
        "convert" => convert_cmd(rest, a.decimals, a.json),
        "list" => list_cmd(rest, a.json),
        "info" => info_cmd(rest, a.json),
        _ => usage_error(&format!("unknown command \"{cmd}\""), a.json),
    }
}

fn usage_error(msg: &str, json: bool) -> Outcome {
    if json {
        return Outcome {
            code: 2,
            out: error_json("usage", msg),
            err: String::new(),
        };
    }
    Outcome {
        code: 2,
        out: String::new(),
        err: format!("units: {msg}\nRun `units --help` for usage.\n"),
    }
}

fn input_error(e: &Error, json: bool) -> Outcome {
    if json {
        return Outcome {
            code: 1,
            out: error_json(e.code(), &e.to_string()),
            err: String::new(),
        };
    }
    Outcome {
        code: 1,
        out: String::new(),
        err: format!("units: {e}\n"),
    }
}

fn error_json(code: &str, msg: &str) -> String {
    format!(
        "{{\"error\":{{\"code\":{},\"message\":{}}}}}\n",
        q(code),
        q(msg)
    )
}

/// `s` as a quoted JSON string. Escapes `"`, `\` and control characters; leaves other
/// characters, including non-ASCII, as they are.
fn q(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn q_list(xs: &[&str]) -> String {
    let parts: Vec<String> = xs.iter().map(|x| q(x)).collect();
    format!("[{}]", parts.join(","))
}

fn convert_cmd(rest: &[String], decimals: Option<usize>, json: bool) -> Outcome {
    if rest.len() < 2 {
        return usage_error("convert needs <value> <from> [<to>]", json);
    }
    if rest.len() > 3 {
        return usage_error(
            "convert takes <value> <from> [<to>]; quote units with spaces, such as \"fl oz\"",
            json,
        );
    }
    let value_text = &rest[0];
    let to_text = rest.get(2).map(String::as_str).unwrap_or("auto");
    let converted = (|| -> Result<(units::Rational, &Unit, &Unit), Error> {
        let value = units::parse_value(value_text)?;
        let from = units::lookup(&rest[1])?;
        let to = if to_text.eq_ignore_ascii_case("auto") {
            units::best_unit(&value, from)
        } else {
            units::lookup(to_text)?
        };
        let result = units::convert_units(&value, from, to)?;
        Ok((result, from, to))
    })();
    let (result, from, to) = match converted {
        Ok(r) => r,
        Err(e) => return input_error(&e, json),
    };
    let shown = match decimals {
        Some(d) => units::format_number(&result, d),
        None => units::format_number_trimmed(&result, DEFAULT_DECIMALS),
    };
    if json {
        return Outcome::ok(format!(
            "{{\"value\":{},\"from\":{},\"to\":{},\"dimension\":{},\"result\":{shown},\"text\":{},\"exact\":{}}}\n",
            q(value_text),
            q(from.id),
            q(to.id),
            q(from.dimension.name()),
            q(&format!("{shown} {}", to.symbol)),
            q(&units::format_exact(&result)),
        ));
    }
    Outcome::ok(format!("{shown} {}\n", to.symbol))
}

/// How `u` relates to its dimension's base unit, such as `1 km = 1000 m` or
/// `K = F × 5/9 + 45967/180`.
fn definition(u: &Unit) -> String {
    let base = u.dimension.base_id();
    let off = u.offset();
    let factor = u.factor();
    if off.is_zero() {
        format!("1 {} = {} {base}", u.id, units::format_exact(&factor))
    } else if factor.is_one() {
        format!("{base} = {} + {}", u.id, units::format_exact(&off))
    } else {
        format!(
            "{base} = {} × {} + {}",
            u.id,
            units::format_exact(&factor),
            units::format_exact(&off)
        )
    }
}

fn unit_json(u: &Unit) -> String {
    format!(
        "{{\"id\":{},\"symbol\":{},\"name\":{},\"dimension\":{},\"system\":{},\"base\":{},\"factor\":{},\"offset\":{},\"symbols\":{},\"names\":{}}}",
        q(u.id),
        q(u.symbol),
        q(u.name),
        q(u.dimension.name()),
        q(u.system),
        q(u.dimension.base_id()),
        q(&units::format_exact(&u.factor())),
        q(&units::format_exact(&u.offset())),
        q_list(u.symbols),
        q_list(u.names),
    )
}

/// `s` padded with spaces to `width` characters.
fn pad(s: &str, width: usize) -> String {
    let n = s.chars().count();
    format!("{s}{}", " ".repeat(width.saturating_sub(n)))
}

fn list_cmd(rest: &[String], json: bool) -> Outcome {
    if rest.len() > 1 {
        return usage_error("list takes at most one dimension", json);
    }
    let dims = match rest.first() {
        None => units::dimensions(),
        Some(name) => match name.parse::<Dimension>() {
            Ok(d) => vec![d],
            Err(e) => return input_error(&e, json),
        },
    };
    if json {
        let rows: Vec<String> = dims
            .iter()
            .flat_map(|&d| units::list(d))
            .map(unit_json)
            .collect();
        return Outcome::ok(format!("[{}]\n", rows.join(",")));
    }
    let mut out = String::new();
    for d in dims {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&format!("{} (base unit: {})\n", d.name(), d.base_id()));
        for u in units::list(d) {
            out.push_str(&format!(
                "  {}{}{}{}\n",
                pad(u.id, 10),
                pad(u.symbol, 11),
                pad(u.name, 22),
                definition(u)
            ));
        }
    }
    Outcome::ok(out)
}

fn info_cmd(rest: &[String], json: bool) -> Outcome {
    if rest.len() != 1 {
        return usage_error("info takes one unit; quote units with spaces", json);
    }
    let u = match units::lookup(&rest[0]) {
        Ok(u) => u,
        Err(e) => return input_error(&e, json),
    };
    if json {
        return Outcome::ok(format!("{}\n", unit_json(u)));
    }
    let mut spellings: Vec<&str> = Vec::new();
    for s in u.symbols.iter().chain(u.names) {
        if !spellings.contains(s) {
            spellings.push(s);
        }
    }
    // Like the Blood version, the text form ends without a newline.
    Outcome::ok(format!(
        "id:         {}\nsymbol:     {}\nname:       {}\ndimension:  {}\nsystem:     {}\ndefinition: {}\nspellings:  {}",
        u.id,
        u.symbol,
        u.name,
        u.dimension.name(),
        u.system,
        definition(u),
        spellings.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    //! Ported from the Blood version's cli/main_tests.blood.

    use super::*;

    fn run_args(args: &[&str]) -> Outcome {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        run(&args)
    }

    #[test]
    fn convert_prints_the_result_and_the_target_symbol() {
        assert_eq!(
            run_args(&["convert", "10", "km", "mi"]).out,
            "6.213712 mi\n"
        );
        assert_eq!(run_args(&["convert", "98.6", "F", "C"]).out, "37 °C\n");
        assert_eq!(
            run_args(&["convert", "1", "imp-gal", "l"]).out,
            "4.54609 L\n"
        );
        assert_eq!(
            run_args(&["convert", "1536", "MiB", "GiB"]).out,
            "1.5 GiB\n"
        );
        assert_eq!(run_args(&["convert", "-40", "C", "F"]).out, "-40 °F\n");
        assert_eq!(run_args(&["convert", "1", "us-gal", "l"]).code, 0);
    }

    #[test]
    fn convert_picks_a_readable_unit_without_a_target_or_with_auto() {
        assert_eq!(run_args(&["convert", "1536", "MiB"]).out, "1.5 GiB\n");
        assert_eq!(run_args(&["convert", "2500", "m", "auto"]).out, "2.5 km\n");
    }

    #[test]
    fn decimals_fix_the_digits_after_the_point() {
        assert_eq!(
            run_args(&["convert", "1", "m", "ft", "--decimals", "3"]).out,
            "3.281 ft\n"
        );
        assert_eq!(
            run_args(&["convert", "1", "m", "ft", "--decimals=0"]).out,
            "3 ft\n"
        );
        assert_eq!(
            run_args(&["-d", "2", "convert", "1536", "MiB", "GiB"]).out,
            "1.50 GiB\n"
        );
        let bad = run_args(&["convert", "1", "m", "ft", "--decimals", "31"]);
        assert!(bad.code == 2 && bad.out.is_empty() && bad.err.contains("--decimals"));
        assert_eq!(run_args(&["convert", "1", "m", "ft", "-d"]).code, 2);
    }

    #[test]
    fn json_output_for_a_conversion() {
        let r = run_args(&["convert", "10", "km", "mi", "--json"]);
        assert_eq!(r.code, 0);
        assert_eq!(
            r.out,
            "{\"value\":\"10\",\"from\":\"km\",\"to\":\"mi\",\"dimension\":\"length\",\"result\":6.213712,\"text\":\"6.213712 mi\",\"exact\":\"78125/12573\"}\n"
        );
        let t = run_args(&["--json", "convert", "100", "C", "K"]);
        assert!(t.out.contains("\"result\":373.15") && t.out.contains("\"exact\":\"373.15\""));
    }

    #[test]
    fn bad_input_exits_1_with_a_message() {
        let mismatch = run_args(&["convert", "1", "kg", "m"]);
        assert!(mismatch.code == 1 && mismatch.out.is_empty());
        assert_eq!(
            mismatch.err,
            "units: cannot convert kg (mass) to m (length)\n"
        );
        let unknown = run_args(&["convert", "1", "furlong", "m"]);
        assert!(unknown.code == 1 && unknown.err.contains("unknown unit \"furlong\""));
        let number = run_args(&["convert", "1.2.3", "m", "km"]);
        assert!(number.code == 1 && number.err == "units: invalid number \"1.2.3\"\n");
        let gal = run_args(&["convert", "1", "gal", "l"]);
        assert!(gal.code == 1 && gal.err.contains("us-gal or imp-gal"));
        assert_eq!(run_args(&["list", "speed"]).code, 1);
        assert_eq!(run_args(&["info", "parsec"]).code, 1);
    }

    #[test]
    fn bad_input_with_json_reports_the_error_as_json() {
        let r = run_args(&["convert", "1", "kg", "m", "--json"]);
        assert!(r.code == 1 && r.err.is_empty());
        assert_eq!(
            r.out,
            "{\"error\":{\"code\":\"dimension_mismatch\",\"message\":\"cannot convert kg (mass) to m (length)\"}}\n"
        );
        assert!(run_args(&["convert", "x", "m", "km", "--json"])
            .out
            .contains("\"code\":\"invalid_number\""));
        let usage = run_args(&["frobnicate", "--json"]);
        assert!(usage.code == 2 && usage.out.contains("\"code\":\"usage\""));
        let quoted = run_args(&["info", "a\"b\\", "--json"]);
        assert!(quoted
            .out
            .contains(r#"unknown unit \"a\"b\\\" (run `units list`"#));
    }

    #[test]
    fn usage_errors_exit_2() {
        assert_eq!(run_args(&[]).code, 2);
        assert_eq!(run_args(&["frobnicate"]).code, 2);
        assert_eq!(run_args(&["convert", "1"]).code, 2);
        assert_eq!(run_args(&["convert", "1", "us", "fl", "oz", "ml"]).code, 2);
        assert_eq!(run_args(&["convert", "1", "m", "ft", "--bogus"]).code, 2);
        assert_eq!(run_args(&["list", "length", "mass"]).code, 2);
        // A leading `-` before a digit or dot is a number; anything else is an option.
        assert_eq!(run_args(&["convert", "-.5", "C", "F"]).out, "31.1 °F\n");
        assert_eq!(run_args(&["convert", "--5", "C", "F"]).code, 2);
    }

    #[test]
    fn help_and_version() {
        let h = run_args(&["--help"]);
        assert!(
            h.code == 0
                && h.out.contains("units convert <value> <from>")
                && h.out.contains("--json")
        );
        assert_eq!(run_args(&["help"]).out, h.out);
        assert_eq!(run_args(&["convert", "-h"]).code, 0);
        assert_eq!(run_args(&["--version"]).out, format!("units {VERSION}\n"));
    }

    #[test]
    fn list_prints_units_with_their_definitions() {
        let r = run_args(&["list", "length"]);
        assert_eq!(r.code, 0);
        assert!(r.out.contains("1 mi = 1609.344 m"));
        assert!(!r.out.contains("kg"));
        let t = run_args(&["list", "temperature"]).out;
        assert!(t.contains("K = C + 273.15") && t.contains("K = F × 5/9 + 45967/180"));
        let all = run_args(&["list"]).out;
        assert!(all.contains("length (base unit: m)") && all.contains("data (base unit: bit)"));
        assert!(all.contains(
            "  us-tsp    US tsp     US teaspoon           1 us-tsp = 0.00000492892159375 m3\n"
        ));
    }

    #[test]
    fn list_and_info_as_json() {
        let j = run_args(&["list", "mass", "--json"]).out;
        assert!(j.starts_with("[{\"id\":\"mg\"") && j.contains("\"factor\":\"0.45359237\""));
        let i = run_args(&["info", "kilometres", "--json"]).out;
        assert!(i.starts_with(
            "{\"id\":\"km\",\"symbol\":\"km\",\"name\":\"kilometre\",\"dimension\":\"length\""
        ));
        let text = run_args(&["info", "lbs"]).out;
        assert!(text.contains("definition: 1 lb = 0.45359237 kg"));
        assert!(text.ends_with("spellings:  lb, lbs, pound, pounds"));
    }
}
