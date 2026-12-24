//! Repository-only test and agent-workflow orchestration.

mod agent;
mod test_tiers;

use std::ffi::OsString;

/// Runs an xtask command and reports whether it completed successfully.
pub fn run(args: impl IntoIterator<Item = OsString>) -> bool {
    let args = args
        .into_iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect::<Vec<_>>();

    match args.as_slice() {
        [command] if command == "test" => test_tiers::run_default(),
        [command, tier] if command == "test" => test_tiers::run(tier),
        [command, action] if command == "agent" => agent::run(action),
        _ => {
            eprintln!(
                "usage:\n  cargo xtask test [fast|host|ide|examples|stress|adversarial|all]\n  \
                 cargo xtask agent [start|status|doctor|verify|finish]"
            );
            false
        }
    }
}
