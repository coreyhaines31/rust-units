//! The `units` command-line program.

use std::io::Write;
use std::process::ExitCode;

mod cli;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let r = cli::run(&args);
    if !r.err.is_empty() && std::io::stderr().write_all(r.err.as_bytes()).is_err() {
        return ExitCode::from(1);
    }
    if !r.out.is_empty() {
        let mut stdout = std::io::stdout();
        if stdout.write_all(r.out.as_bytes()).is_err() || stdout.flush().is_err() {
            return ExitCode::from(1);
        }
    }
    ExitCode::from(r.code)
}
