//! `cargo run <day>` runs the tests for that day's module.
//!
//! Extra arguments are forwarded to the test harness, e.g.
//! `cargo run -- 3 --nocapture` to see `println!` output.

use std::env;
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);

    let Some(day) = args
        .next()
        .and_then(|arg| arg.parse::<u8>().ok())
        .filter(|day| (1..=12).contains(day))
    else {
        eprintln!("usage: cargo run -- <day 1-12> [test harness args...]");
        return ExitCode::FAILURE;
    };

    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["test", "--lib"])
        .arg(format!("day{day:02}::"))
        .arg("--")
        .args(args)
        .status();

    match status {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(err) => {
            eprintln!("failed to run cargo test: {err}");
            ExitCode::FAILURE
        }
    }
}
