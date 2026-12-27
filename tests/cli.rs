//! Runs the built `units` binary to check which stream each result goes to and the exit
//! status the process returns.

use std::process::Command;

fn units(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_units"))
        .args(args)
        .output()
        .expect("run units");
    (
        out.status.code().expect("exit code"),
        String::from_utf8(out.stdout).expect("UTF-8 stdout"),
        String::from_utf8(out.stderr).expect("UTF-8 stderr"),
    )
}

#[test]
fn success_prints_on_stdout_and_exits_0() {
    assert_eq!(
        units(&["convert", "98.6", "F", "C"]),
        (0, "37 °C\n".into(), String::new())
    );
}

#[test]
fn bad_input_prints_on_stderr_and_exits_1() {
    assert_eq!(
        units(&["convert", "1", "kg", "m"]),
        (
            1,
            String::new(),
            "units: cannot convert kg (mass) to m (length)\n".into()
        )
    );
}

#[test]
fn json_errors_print_on_stdout() {
    assert_eq!(
        units(&["convert", "abc", "m", "km", "--json"]),
        (
            1,
            "{\"error\":{\"code\":\"invalid_number\",\"message\":\"invalid number \\\"abc\\\"\"}}\n"
                .into(),
            String::new()
        )
    );
}

#[test]
fn usage_errors_exit_2() {
    assert_eq!(
        units(&["convert", "1"]),
        (
            2,
            String::new(),
            "units: convert needs <value> <from> [<to>]\nRun `units --help` for usage.\n".into()
        )
    );
}

/// The unit table must hold the same records as the Blood version. The fixture is the output
/// of `units list --json` from the Blood CLI built at blood-units commit
/// 8d1cae3fc15465e4689284259eac9d946de987ce.
#[test]
fn unit_table_matches_the_blood_version() {
    let want = include_str!("fixtures/blood-list.json");
    assert_eq!(
        units(&["list", "--json"]),
        (0, want.to_string(), String::new())
    );
}
