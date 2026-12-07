use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::model::{CommandSpec, ValidationConfig, WorkflowState, write_atomic};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Evidence {
    task: String,
    profile: String,
    workspace_fingerprint: String,
    unix_timestamp: u64,
    passed: bool,
    commands: Vec<CommandEvidence>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct CommandEvidence {
    program: String,
    args: Vec<String>,
    environment: BTreeMap<String, String>,
    duration_milliseconds: u128,
    passed: bool,
}

pub(super) fn run(
    root: &Path,
    state: &WorkflowState,
    config: &ValidationConfig,
    id: &str,
) -> Result<(), String> {
    let task = state
        .active_task()
        .filter(|task| task.id == id)
        .ok_or_else(|| format!("{id} is not the active task"))?;
    let profile = config
        .profiles
        .get(&task.validation)
        .ok_or_else(|| format!("missing validation profile {}", task.validation))?;
    eprintln!(
        "validation profile {}: {}",
        task.validation, profile.description
    );

    let mut results = Vec::new();
    for command in &profile.commands {
        let result = run_command(root, command)?;
        let passed = result.passed;
        results.push(result);
        if !passed {
            let evidence = evidence(root, id, &task.validation, false, results)?;
            write_evidence(root, &evidence)?;
            return Err(format!("validation command failed for {id}"));
        }
    }

    let evidence = evidence(root, id, &task.validation, true, results)?;
    write_evidence(root, &evidence)
}

pub(super) fn require_fresh_success(root: &Path, id: &str) -> Result<(), String> {
    let path = evidence_path(root, id);
    let contents = fs::read_to_string(&path)
        .map_err(|error| format!("failed to read {}: {error}", path.display()))?;
    let evidence = toml::from_str::<Evidence>(&contents)
        .map_err(|error| format!("failed to parse {}: {error}", path.display()))?;
    if evidence.task != id || !evidence.passed {
        return Err(format!("{id} has no successful validation evidence"));
    }
    let fingerprint = workspace_fingerprint(root)?;
    if evidence.workspace_fingerprint != fingerprint {
        return Err(format!(
            "validation evidence for {id} is stale; run `cargo xtask agent verify` again"
        ));
    }
    Ok(())
}

fn run_command(root: &Path, command: &CommandSpec) -> Result<CommandEvidence, String> {
    let rendered_environment = command
        .environment
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join(" ");
    let prefix = if rendered_environment.is_empty() {
        String::new()
    } else {
        format!("{rendered_environment} ")
    };
    eprintln!("+ {prefix}{} {}", command.program, command.args.join(" "));
    let started = Instant::now();
    let status = Command::new(&command.program)
        .args(&command.args)
        .envs(&command.environment)
        .current_dir(root)
        .status()
        .map_err(|error| format!("failed to start {}: {error}", command.program))?;

    Ok(CommandEvidence {
        program: command.program.clone(),
        args: command.args.clone(),
        environment: command.environment.clone(),
        duration_milliseconds: started.elapsed().as_millis(),
        passed: status.success(),
    })
}

fn evidence(
    root: &Path,
    id: &str,
    profile: &str,
    passed: bool,
    commands: Vec<CommandEvidence>,
) -> Result<Evidence, String> {
    let unix_timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("system clock precedes the Unix epoch: {error}"))?
        .as_secs();
    Ok(Evidence {
        task: id.to_string(),
        profile: profile.to_string(),
        workspace_fingerprint: workspace_fingerprint(root)?,
        unix_timestamp,
        passed,
        commands,
    })
}

fn write_evidence(root: &Path, evidence: &Evidence) -> Result<(), String> {
    let serialized = toml::to_string_pretty(evidence)
        .map_err(|error| format!("failed to serialize validation evidence: {error}"))?;
    write_atomic(&evidence_path(root, &evidence.task), &serialized)
}

fn evidence_path(root: &Path, id: &str) -> PathBuf {
    root.join("plan_v3/evidence").join(format!("{id}.toml"))
}

fn workspace_fingerprint(root: &Path) -> Result<String, String> {
    let mut material = git_output(root, &["rev-parse", "HEAD"])?;
    material.extend(git_output(root, &["diff", "--binary", "HEAD", "--"])?);

    let untracked = git_output(root, &["ls-files", "--others", "--exclude-standard", "-z"])?;
    let mut paths = untracked
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .filter(|path| !path.starts_with("plan_v3/evidence/"))
        .collect::<Vec<_>>();
    paths.sort();
    for path in paths {
        material.extend(path.as_bytes());
        material.push(0);
        material.extend(
            fs::read(root.join(&path))
                .map_err(|error| format!("failed to fingerprint {path}: {error}"))?,
        );
    }

    let mut child = Command::new("git")
        .args(["hash-object", "--stdin"])
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("failed to start `git hash-object`: {error}"))?;
    child
        .stdin
        .take()
        .ok_or_else(|| "`git hash-object` stdin was unavailable".to_string())?
        .write_all(&material)
        .map_err(|error| format!("failed to write fingerprint material: {error}"))?;
    let output = child
        .wait_with_output()
        .map_err(|error| format!("failed to collect `git hash-object`: {error}"))?;
    if !output.status.success() {
        return Err("`git hash-object` failed".to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn git_output(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| format!("failed to start `git {}`: {error}", args.join(" ")))?;
    if !output.status.success() {
        return Err(format!("`git {}` failed", args.join(" ")));
    }
    Ok(output.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_round_trips_through_toml() {
        let evidence = Evidence {
            task: "TEST-001".to_string(),
            profile: "test".to_string(),
            workspace_fingerprint: "abc".to_string(),
            unix_timestamp: 1,
            passed: true,
            commands: Vec::new(),
        };
        let serialized = toml::to_string(&evidence);
        assert!(serialized.is_ok());
        let Ok(serialized) = serialized else {
            return;
        };
        let parsed = toml::from_str::<Evidence>(&serialized);
        assert!(parsed.is_ok());
        let Ok(parsed) = parsed else {
            return;
        };
        assert_eq!(parsed.task, evidence.task);
        assert!(parsed.passed);
    }
}
