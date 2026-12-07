use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub(super) const STATE_PATH: &str = "plan_v3/state.toml";
pub(super) const CURRENT_PATH: &str = "plan_v3/CURRENT.md";
pub(super) const VALIDATION_PATH: &str = "plan_v3/validation.toml";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct WorkflowState {
    pub schema: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_task: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_completed: Option<String>,
    pub tasks: Vec<Task>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Task {
    pub id: String,
    pub title: String,
    pub status: TaskStatus,
    pub priority: u16,
    pub authority: Authority,
    pub validation: String,
    pub packet: String,
    pub checkpoint: String,
    #[serde(default)]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub context: Vec<String>,
    #[serde(default)]
    pub owner_gates: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum TaskStatus {
    Proposed,
    Ready,
    Active,
    Verifying,
    Completed,
    Blocked,
}

impl fmt::Display for TaskStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Proposed => "proposed",
            Self::Ready => "ready",
            Self::Active => "active",
            Self::Verifying => "verifying",
            Self::Completed => "completed",
            Self::Blocked => "blocked",
        };
        formatter.write_str(name)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Authority {
    Autonomous,
    ImplementationOnly,
    OwnerRequired,
}

impl fmt::Display for Authority {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Autonomous => "autonomous",
            Self::ImplementationOnly => "implementation-only",
            Self::OwnerRequired => "owner-required",
        };
        formatter.write_str(name)
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ValidationConfig {
    pub profiles: BTreeMap<String, ValidationProfile>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ValidationProfile {
    pub description: String,
    pub commands: Vec<CommandSpec>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CommandSpec {
    pub program: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub environment: BTreeMap<String, String>,
}

impl WorkflowState {
    pub(super) fn active_task(&self) -> Option<&Task> {
        let active = self.active_task.as_deref()?;
        self.tasks.iter().find(|task| task.id == active)
    }

    pub(super) fn next_ready_task(&self) -> Option<&Task> {
        let completed = self
            .tasks
            .iter()
            .filter(|task| task.status == TaskStatus::Completed)
            .map(|task| task.id.as_str())
            .collect::<HashSet<_>>();
        self.tasks
            .iter()
            .filter(|task| {
                task.status == TaskStatus::Ready
                    && task.authority != Authority::OwnerRequired
                    && task
                        .depends_on
                        .iter()
                        .all(|id| completed.contains(id.as_str()))
            })
            .max_by(|left, right| {
                left.priority
                    .cmp(&right.priority)
                    .then_with(|| right.id.cmp(&left.id))
            })
    }

    pub(super) fn activate(&mut self, id: &str) -> Result<(), String> {
        if self.active_task.is_some() {
            return Err("cannot activate a second task".to_string());
        }
        self.set_status(id, TaskStatus::Active)?;
        self.active_task = Some(id.to_string());
        Ok(())
    }

    pub(super) fn complete(&mut self, id: &str) -> Result<(), String> {
        if self.active_task.as_deref() != Some(id) {
            return Err(format!("task {id} is not the active task"));
        }
        self.set_status(id, TaskStatus::Completed)?;
        self.active_task = None;
        self.last_completed = Some(id.to_string());
        Ok(())
    }

    pub(super) fn set_status(&mut self, id: &str, status: TaskStatus) -> Result<(), String> {
        let task = self
            .tasks
            .iter_mut()
            .find(|task| task.id == id)
            .ok_or_else(|| format!("unknown task {id}"))?;
        task.status = status;
        Ok(())
    }
}

pub(super) fn load_state(root: &Path) -> Result<WorkflowState, String> {
    load_toml(&root.join(STATE_PATH))
}

pub(super) fn load_validation(root: &Path) -> Result<ValidationConfig, String> {
    load_toml(&root.join(VALIDATION_PATH))
}

fn load_toml<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("failed to read {}: {error}", path.display()))?;
    toml::from_str(&contents)
        .map_err(|error| format!("failed to parse {}: {error}", path.display()))
}

pub(super) fn write_state_and_current(root: &Path, state: &WorkflowState) -> Result<(), String> {
    let serialized = toml::to_string_pretty(state)
        .map_err(|error| format!("failed to serialize workflow state: {error}"))?;
    write_atomic(&root.join(STATE_PATH), &serialized)?;
    write_atomic(&root.join(CURRENT_PATH), &render_current(state))
}

pub(super) fn write_atomic(path: &Path, contents: &str) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("{} has no parent directory", path.display()))?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("failed to create {}: {error}", parent.display()))?;
    let temporary = temporary_path(path);
    fs::write(&temporary, contents)
        .map_err(|error| format!("failed to write {}: {error}", temporary.display()))?;
    fs::rename(&temporary, path)
        .map_err(|error| format!("failed to replace {}: {error}", path.display()))
}

fn temporary_path(path: &Path) -> PathBuf {
    let mut temporary = path.as_os_str().to_os_string();
    temporary.push(".tmp");
    PathBuf::from(temporary)
}

pub(super) fn render_current(state: &WorkflowState) -> String {
    let mut output = String::from(
        "# Current Solveig work\n\n> Generated from `plan_v3/state.toml`; do not edit by hand.\n",
    );

    if let Some(task) = state.active_task() {
        output.push_str(&format!(
            "\n## Active task\n\n**{} — {}**\n\n- Status: `{}`\n- Authority: `{}`\n- Validation profile: `{}`\n- Task packet: [`{}`]({})\n- Checkpoint: [`{}`]({})\n",
            task.id,
            task.title,
            task.status,
            task.authority,
            task.validation,
            task.packet,
            relative_link(&task.packet),
            task.checkpoint,
            relative_link(&task.checkpoint),
        ));
        append_context(&mut output, task);
        append_owner_gates(&mut output, task);
        output.push_str(
            "\nRun `cargo xtask agent status` to inspect the worktree and `cargo xtask agent verify` only after every acceptance criterion is satisfied.\n",
        );
    } else if let Some(task) = state.next_ready_task() {
        output.push_str(&format!(
            "\n## Next ready task\n\n**{} — {}**\n\nRun `cargo xtask agent start` to claim it.\n",
            task.id, task.title
        ));
    } else {
        output.push_str("\n## No ready work\n\nOwner selection is required.\n");
    }

    if let Some(id) = &state.last_completed {
        output.push_str(&format!("\nLast completed task: `{id}`.\n"));
    }
    output
}

fn append_context(output: &mut String, task: &Task) {
    if task.context.is_empty() {
        return;
    }
    output.push_str("\n### Required context\n");
    for path in &task.context {
        output.push_str(&format!("\n- `{path}`"));
    }
    output.push('\n');
}

fn append_owner_gates(output: &mut String, task: &Task) {
    output.push_str("\n### Owner gates\n");
    if task.owner_gates.is_empty() {
        output.push_str("\nNone. Proceed without asking for additional approval.\n");
    } else {
        for gate in &task.owner_gates {
            output.push_str(&format!("\n- {gate}"));
        }
        output.push('\n');
    }
}

fn relative_link(path: &str) -> String {
    path.strip_prefix("plan_v3/")
        .map_or_else(|| path.to_string(), ToString::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(id: &str, status: TaskStatus, priority: u16, dependencies: &[&str]) -> Task {
        Task {
            id: id.to_string(),
            title: format!("Task {id}"),
            status,
            priority,
            authority: Authority::Autonomous,
            validation: "test".to_string(),
            packet: format!("plan_v3/tasks/{id}.md"),
            checkpoint: format!("plan_v3/checkpoints/{id}.md"),
            depends_on: dependencies.iter().map(|id| (*id).to_string()).collect(),
            context: Vec::new(),
            owner_gates: Vec::new(),
        }
    }

    #[test]
    fn next_ready_task_respects_dependencies_then_priority() {
        let state = WorkflowState {
            schema: 1,
            active_task: None,
            last_completed: Some("DONE".to_string()),
            tasks: vec![
                task("DONE", TaskStatus::Completed, 1, &[]),
                task("LOW", TaskStatus::Ready, 10, &["DONE"]),
                task("HIGH", TaskStatus::Ready, 20, &["DONE"]),
                task("BLOCKED", TaskStatus::Ready, 30, &["MISSING"]),
            ],
        };

        assert_eq!(
            state.next_ready_task().map(|task| task.id.as_str()),
            Some("HIGH")
        );
    }

    #[test]
    fn current_page_is_derived_from_active_state() {
        let active = task("ACTIVE", TaskStatus::Active, 1, &[]);
        let state = WorkflowState {
            schema: 1,
            active_task: Some(active.id.clone()),
            last_completed: None,
            tasks: vec![active],
        };

        let current = render_current(&state);
        assert!(current.contains("**ACTIVE — Task ACTIVE**"));
        assert!(current.contains("Status: `active`"));
        assert!(current.contains("None. Proceed without asking"));
    }
}
