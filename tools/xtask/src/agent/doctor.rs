use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use super::model::{
    Authority, CURRENT_PATH, Task, TaskStatus, ValidationConfig, WorkflowState, render_current,
};

pub(super) fn validate(
    root: &Path,
    state: &WorkflowState,
    config: &ValidationConfig,
    allow_missing_current: bool,
) -> Result<(), String> {
    let mut errors = Vec::new();
    if state.schema != 1 {
        errors.push(format!(
            "unsupported state schema {}; expected 1",
            state.schema
        ));
    }

    validate_tasks(root, state, config, &mut errors);
    validate_active_task(state, &mut errors);
    validate_dependencies(state, &mut errors);
    validate_current(root, state, allow_missing_current, &mut errors);
    validate_snapshots(root, &mut errors);

    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "workflow consistency check failed:\n- {}",
            errors.join("\n- ")
        ))
    }
}

fn validate_snapshots(root: &Path, errors: &mut Vec<String>) {
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) => {
                errors.push(format!("failed to scan {}: {error}", directory.display()));
                continue;
            }
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(error) => {
                    errors.push(format!("failed to inspect {}: {error}", path.display()));
                    continue;
                }
            };
            if file_type.is_dir() {
                let name = path.file_name().and_then(|name| name.to_str());
                if !matches!(name, Some(".git" | "target")) {
                    pending.push(path);
                }
            } else if path.extension().and_then(|extension| extension.to_str()) == Some("new")
                && path.to_string_lossy().ends_with(".snap.new")
            {
                errors.push(format!("unresolved snapshot update: {}", path.display()));
            }
        }
    }
}

fn validate_tasks(
    root: &Path,
    state: &WorkflowState,
    config: &ValidationConfig,
    errors: &mut Vec<String>,
) {
    let mut ids = HashSet::new();
    for task in &state.tasks {
        if !ids.insert(task.id.as_str()) {
            errors.push(format!("duplicate task id {}", task.id));
        }
        if !valid_task_id(&task.id) {
            errors.push(format!(
                "task id {} is not uppercase ASCII/digits/hyphens",
                task.id
            ));
        }
        if !config.profiles.contains_key(&task.validation) {
            errors.push(format!(
                "task {} names missing validation profile {}",
                task.id, task.validation
            ));
        }
        validate_file(root, &task.id, "packet", &task.packet, errors);
        validate_file(root, &task.id, "checkpoint", &task.checkpoint, errors);
        for context in &task.context {
            let path = context
                .split_once('#')
                .map_or(context.as_str(), |(path, _)| path);
            validate_file(root, &task.id, "context", path, errors);
        }
        if task.status == TaskStatus::Completed {
            let evidence = root
                .join("plan_v3/evidence")
                .join(format!("{}.toml", task.id));
            if !evidence.is_file() {
                errors.push(format!(
                    "completed task {} has no evidence at {}",
                    task.id,
                    evidence.display()
                ));
            }
            if let Err(error) = require_acceptance_complete(root, task) {
                errors.push(error);
            }
        }
        if task.authority == Authority::OwnerRequired && task.status == TaskStatus::Ready {
            errors.push(format!(
                "owner-required task {} cannot be ready for automatic activation",
                task.id
            ));
        }
    }
}

pub(super) fn require_acceptance_complete(root: &Path, task: &Task) -> Result<(), String> {
    let path = root.join(&task.packet);
    let packet = fs::read_to_string(&path)
        .map_err(|error| format!("failed to read {}: {error}", path.display()))?;
    if packet
        .lines()
        .any(|line| line.trim_start().starts_with("- [ ]"))
    {
        Err(format!(
            "task {} still has unchecked acceptance criteria in {}",
            task.id,
            path.display()
        ))
    } else {
        Ok(())
    }
}

fn valid_task_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'-')
}

fn validate_file(root: &Path, id: &str, kind: &str, path: &str, errors: &mut Vec<String>) {
    if !root.join(path).is_file() {
        errors.push(format!("task {id} {kind} does not exist: {path}"));
    }
}

fn validate_active_task(state: &WorkflowState, errors: &mut Vec<String>) {
    let active = state
        .tasks
        .iter()
        .filter(|task| matches!(task.status, TaskStatus::Active | TaskStatus::Verifying))
        .collect::<Vec<_>>();
    match (state.active_task.as_deref(), active.as_slice()) {
        (None, []) => {}
        (Some(id), [task]) if task.id == id => {}
        (None, _) => errors.push("active task status exists but active_task is unset".to_string()),
        (Some(id), []) => errors.push(format!("active_task names {id}, but it is not active")),
        (Some(id), _) => errors.push(format!(
            "active_task names {id}, but {} tasks have active/verifying status",
            active.len()
        )),
    }
}

fn validate_dependencies(state: &WorkflowState, errors: &mut Vec<String>) {
    let tasks = state
        .tasks
        .iter()
        .map(|task| (task.id.as_str(), task))
        .collect::<HashMap<_, _>>();

    for task in &state.tasks {
        for dependency in &task.depends_on {
            match tasks.get(dependency.as_str()) {
                None => errors.push(format!(
                    "task {} depends on missing task {dependency}",
                    task.id
                )),
                Some(_) if dependency == &task.id => {
                    errors.push(format!("task {} depends on itself", task.id));
                }
                Some(dependency_task)
                    if matches!(task.status, TaskStatus::Active | TaskStatus::Verifying)
                        && dependency_task.status != TaskStatus::Completed =>
                {
                    errors.push(format!(
                        "active task {} has incomplete dependency {dependency}",
                        task.id
                    ));
                }
                Some(_) => {}
            }
        }
    }
    if dependency_cycle(state) {
        errors.push("task dependency graph contains a cycle".to_string());
    }
}

fn dependency_cycle(state: &WorkflowState) -> bool {
    let mut remaining = state
        .tasks
        .iter()
        .map(|task| {
            (
                task.id.as_str(),
                task.depends_on.iter().map(String::as_str).collect(),
            )
        })
        .collect::<HashMap<&str, HashSet<&str>>>();
    loop {
        if remaining.is_empty() {
            return false;
        }
        let removable = remaining
            .iter()
            .filter(|(_, dependencies)| {
                dependencies
                    .iter()
                    .all(|dependency| !remaining.contains_key(dependency))
            })
            .map(|(id, _)| *id)
            .collect::<Vec<_>>();
        if removable.is_empty() {
            return true;
        }
        for id in removable {
            remaining.remove(id);
        }
    }
}

fn validate_current(
    root: &Path,
    state: &WorkflowState,
    allow_missing: bool,
    errors: &mut Vec<String>,
) {
    let path = root.join(CURRENT_PATH);
    let current = match fs::read_to_string(&path) {
        Ok(current) => current,
        Err(error) if allow_missing && error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => {
            errors.push(format!("failed to read {}: {error}", path.display()));
            return;
        }
    };
    if current != render_current(state) {
        errors.push(format!(
            "{} is stale; regenerate it through the agent workflow",
            path.display()
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::model::{Authority, Task, ValidationProfile};
    use std::collections::BTreeMap;

    fn task(id: &str, status: TaskStatus, dependencies: &[&str]) -> Task {
        Task {
            id: id.to_string(),
            title: id.to_string(),
            status,
            priority: 1,
            authority: Authority::Autonomous,
            validation: "test".to_string(),
            packet: "packet.md".to_string(),
            checkpoint: "checkpoint.md".to_string(),
            depends_on: dependencies.iter().map(|id| (*id).to_string()).collect(),
            context: Vec::new(),
            owner_gates: Vec::new(),
        }
    }

    #[test]
    fn detects_dependency_cycles() {
        let state = WorkflowState {
            schema: 1,
            active_task: None,
            last_completed: None,
            tasks: vec![
                task("ONE", TaskStatus::Ready, &["TWO"]),
                task("TWO", TaskStatus::Ready, &["ONE"]),
            ],
        };
        assert!(dependency_cycle(&state));
    }

    #[test]
    fn accepts_an_acyclic_dependency_graph() {
        let state = WorkflowState {
            schema: 1,
            active_task: None,
            last_completed: None,
            tasks: vec![
                task("ONE", TaskStatus::Completed, &[]),
                task("TWO", TaskStatus::Ready, &["ONE"]),
            ],
        };
        assert!(!dependency_cycle(&state));
    }

    #[test]
    fn config_fixture_uses_the_real_profile_shape() {
        let config = ValidationConfig {
            profiles: BTreeMap::from([(
                "test".to_string(),
                ValidationProfile {
                    description: "test".to_string(),
                    commands: Vec::new(),
                },
            )]),
        };
        assert!(config.profiles.contains_key("test"));
    }
}
