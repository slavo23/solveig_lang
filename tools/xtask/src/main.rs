//! Repository orchestration entry point.

use std::process::ExitCode;

fn main() -> ExitCode {
    if xtask::run(std::env::args_os().skip(1)) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
