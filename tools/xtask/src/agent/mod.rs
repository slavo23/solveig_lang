//! Version-controlled agent task state and validation evidence.

mod doctor;
mod model;
mod verify;

use std::path::{Path, PathBuf};

use model::TaskStatus;

pub(super) fn run(action: &str) -> bool {
    let root = repository_root();
    let result = match action {
        "start" => start(&root),
        "status" => status(&root),
        "doctor" => doctor(&root),
        "verify" => verify(&root),
        "finish" => finish(&root),
        _ => Err(format!("unknown agent action `{action}`")),
    };

    match result {
        Ok(()) => true,
        Err(error) => {
            eprintln!("agent workflow error: {error}");
            false
        }
    }
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn start(root: &Path) -> Result<(), String> {
    let mut state = model::load_state(root)?;
    let config = model::load_validation(root)?;
    doctor::validate(root, &state, &config, true)?;

    if state.active_task().is_none() {
        let next = state
            .next_ready_task()
            .ok_or_else(|| "there is no active or dependency-ready task".to_string())?;
        let id = next.id.clone();
        state.activate(&id)?;
        eprintln!("claimed ready task {id}");
    }

    model::write_state_and_current(root, &state)?;
    print!("{}", model::render_current(&state));
    print_worktree(root)?;
    Ok(())
}

fn status(root: &Path) -> Result<(), String> {
    let state = model::load_state(root)?;
    print!("{}", model::render_current(&state));
    print_worktree(root)
}

fn doctor(root: &Path) -> Result<(), String> {
    let state = model::load_state(root)?;
    let config = model::load_validation(root)?;
    doctor::validate(root, &state, &config, false)?;
    println!("agent workflow is consistent");
    Ok(())
}

fn verify(root: &Path) -> Result<(), String> {
    let mut state = model::load_state(root)?;
    let config = model::load_validation(root)?;
    doctor::validate(root, &state, &config, false)?;

    let id = state
        .active_task()
        .map(|task| task.id.clone())
        .ok_or_else(|| "there is no active task to verify".to_string())?;
    state.set_status(&id, TaskStatus::Verifying)?;
    model::write_state_and_current(root, &state)?;

    if let Err(error) = verify::run(root, &state, &config, &id) {
        state.set_status(&id, TaskStatus::Active)?;
        model::write_state_and_current(root, &state)?;
        return Err(error);
    }

    println!("validation evidence recorded for {id}");
    Ok(())
}

fn finish(root: &Path) -> Result<(), String> {
    let mut state = model::load_state(root)?;
    let config = model::load_validation(root)?;
    doctor::validate(root, &state, &config, false)?;

    let task = state
        .active_task()
        .ok_or_else(|| "there is no active task to finish".to_string())?;
    if task.status != TaskStatus::Verifying {
        return Err(format!(
            "task {} is {}; run `cargo xtask agent verify` first",
            task.id, task.status
        ));
    }
    doctor::require_acceptance_complete(root, task)?;
    verify::require_fresh_success(root, &task.id)?;

    let completed = task.id.clone();
    state.complete(&completed)?;
    let activated = state.next_ready_task().map(|task| task.id.clone());
    if let Some(id) = &activated {
        state.activate(id)?;
    }
    model::write_state_and_current(root, &state)?;

    println!("completed {completed}");
    if let Some(id) = activated {
        println!("activated next ready task {id}");
    } else {
        println!("no dependency-ready task remains");
    }
    Ok(())
}

fn print_worktree(root: &Path) -> Result<(), String> {
    let output = std::process::Command::new("git")
        .args(["status", "--short"])
        .current_dir(root)
        .output()
        .map_err(|error| format!("failed to inspect the worktree: {error}"))?;
    if !output.status.success() {
        return Err("`git status --short` failed".to_string());
    }

    let status = String::from_utf8_lossy(&output.stdout);
    if status.is_empty() {
        println!("\n## Worktree\n\nClean.");
    } else {
        println!("\n## Worktree\n\n```text\n{status}```");
    }
    Ok(())
}
