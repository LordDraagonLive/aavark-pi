//! AARVAK worker companion entry point and desktop-side run/goal adapters.
//!
//! `aarvak --worker ...` runs without GPUI. The desktop launches this same
//! installed executable as a detached child, so closing the window does not
//! own or terminate an admitted background run.

use aarvak_core::{GoalRecord, RunRecord, TaskRecord};
use aarvak_worker::{
    GoalTaskStore, PiRunRequest, PiSupervisor, RunStore, StreamEvent, TrustedWorkspace,
};
use serde_json::json;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn maybe_run_companion() -> bool {
    let mut arguments = std::env::args_os();
    let _program = arguments.next();
    if arguments.next().as_deref() != Some(std::ffi::OsStr::new("--worker")) {
        return false;
    }
    let code = match run_companion(arguments.collect()) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("aarvak-worker: {error}");
            1
        }
    };
    std::process::exit(code);
}

fn run_companion(arguments: Vec<std::ffi::OsString>) -> io::Result<()> {
    match arguments.first().and_then(|value| value.to_str()) {
        Some("serve") => serve_requests(),
        Some("run") => execute_run(WorkerCommand::parse(&arguments[1..])?),
        Some("start") => launch_from_command(WorkerCommand::parse(&arguments[1..])?),
        Some("recover-runs") => {
            let store = required_argument(&arguments[1..], "--store")?;
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &RunStore::new(PathBuf::from(store))?.mark_stale_runs_interrupted()?
                )
                .map_err(io::Error::other)?
            );
            Ok(())
        }
        Some("list-runs") => {
            let store = required_argument(&arguments[1..], "--store")?;
            println!(
                "{}",
                serde_json::to_string_pretty(&list_runs(Path::new(&store))?).map_err(io::Error::other)?
            );
            Ok(())
        }
        Some("list-goals") => {
            let store = required_argument(&arguments[1..], "--store")?;
            println!(
                "{}",
                serde_json::to_string_pretty(&list_goals(Path::new(&store))?)
                    .map_err(io::Error::other)?
            );
            Ok(())
        }
        Some("list-tasks") => {
            let store = required_argument(&arguments[1..], "--store")?;
            let goal = required_argument(&arguments[1..], "--goal-id")?;
            println!(
                "{}",
                serde_json::to_string_pretty(&list_tasks(Path::new(&store), &goal)?)
                    .map_err(io::Error::other)?
            );
            Ok(())
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: aarvak --worker serve | start/run --run-id ID --workspace-id ID --workspace PATH --store PATH --pi PATH --prompt TEXT | recover-runs/list-runs/list-goals/list-tasks",
        )),
    }
}

#[derive(Debug)]
struct WorkerCommand {
    run_id: String,
    workspace_id: String,
    workspace: PathBuf,
    store: PathBuf,
    pi: PathBuf,
    prompt: String,
    deadline_ms: Option<u64>,
    parent_run_id: Option<String>,
    delegation_depth: u8,
}

impl WorkerCommand {
    fn parse(arguments: &[std::ffi::OsString]) -> io::Result<Self> {
        let value = |name: &str| -> io::Result<std::ffi::OsString> {
            arguments
                .windows(2)
                .find(|pair| pair[0] == std::ffi::OsStr::new(name))
                .map(|pair| pair[1].clone())
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, format!("missing {name}")))
        };
        let optional = |name: &str| {
            arguments
                .windows(2)
                .find(|pair| pair[0] == std::ffi::OsStr::new(name))
                .map(|pair| pair[1].clone())
        };
        Ok(Self {
            run_id: value("--run-id")?.to_string_lossy().into_owned(),
            workspace_id: value("--workspace-id")?.to_string_lossy().into_owned(),
            workspace: value("--workspace")?.into(),
            store: value("--store")?.into(),
            pi: value("--pi")?.into(),
            prompt: value("--prompt")?.to_string_lossy().into_owned(),
            deadline_ms: optional("--deadline-ms")
                .and_then(|value| value.to_string_lossy().parse().ok()),
            parent_run_id: optional("--parent-run-id")
                .map(|value| value.to_string_lossy().into_owned()),
            delegation_depth: optional("--delegation-depth")
                .and_then(|value| value.to_string_lossy().parse().ok())
                .unwrap_or(0),
        })
    }
}

fn required_argument(arguments: &[std::ffi::OsString], name: &str) -> io::Result<String> {
    arguments
        .windows(2)
        .find(|pair| pair[0] == std::ffi::OsStr::new(name))
        .map(|pair| pair[1].to_string_lossy().into_owned())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, format!("missing {name}")))
}

fn launch_from_command(command: WorkerCommand) -> io::Result<()> {
    launch_detached_run(
        &command.store,
        &command.pi,
        &command.workspace,
        &command.workspace_id,
        &command.run_id,
        &command.prompt,
        command
            .deadline_ms
            .map(|millis| UNIX_EPOCH + Duration::from_millis(millis)),
        command.parent_run_id.as_deref(),
        command.delegation_depth,
    )
}

fn execute_run(command: WorkerCommand) -> io::Result<()> {
    let store = RunStore::new(command.store)?;
    let supervisor = PiSupervisor::new(store);
    let workspace = TrustedWorkspace::new(command.workspace)?;
    let mut request = PiRunRequest::new(
        command.run_id,
        command.workspace_id,
        workspace,
        command.pi,
        command.prompt,
    );
    request.parent_run_id = command.parent_run_id;
    request.delegation_depth = command.delegation_depth;
    request.deadline = command
        .deadline_ms
        .map(|millis| UNIX_EPOCH + Duration::from_millis(millis));
    let handle = supervisor.start(request)?;
    while let Ok(event) = handle.events().recv() {
        match event {
            StreamEvent::Stdout(value) => println!("{}", json!({"type": "pi", "data": value})),
            StreamEvent::MalformedStdout(line) => {
                println!("{}", json!({"type": "malformed", "data": line}))
            }
            StreamEvent::Stderr(line) => println!("{}", json!({"type": "stderr", "data": line})),
            StreamEvent::Status(record) => println!("{}", json!({"type": "status", "data": record})),
        }
        io::stdout().flush()?;
    }
    let record = handle.join()?;
    if record.state.is_terminal() {
        Ok(())
    } else {
        Err(io::Error::other("worker run ended without a terminal state"))
    }
}

fn serve_requests() -> io::Result<()> {
    for line in io::stdin().lock().lines() {
        let line = line?;
        let request: serde_json::Value = serde_json::from_str(&line).map_err(io::Error::other)?;
        let response = match request["type"].as_str() {
            Some("list_runs") => {
                let store = RunStore::new(required_path(&request, "store")?)?;
                json!({"ok": true, "runs": store.list()?})
            }
            Some("list_goals") => {
                let store = GoalTaskStore::new(required_path(&request, "store")?)?;
                json!({"ok": true, "goals": store.list_goals()?})
            }
            Some("list_tasks") => {
                let store = GoalTaskStore::new(required_path(&request, "store")?)?;
                let goal_id = request["goal_id"].as_str().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "missing goal_id")
                })?;
                json!({"ok": true, "tasks": store.list_tasks(goal_id)?})
            }
            _ => json!({"ok": false, "error": "unknown worker request"}),
        };
        println!("{response}");
        io::stdout().flush()?;
    }
    Ok(())
}

fn required_path(request: &serde_json::Value, name: &str) -> io::Result<PathBuf> {
    request[name]
        .as_str()
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, format!("missing {name}")))
}

/// Desktop adapter: launch a run in a separate process and return immediately.
pub fn launch_detached_run(
    store: &Path,
    pi: &Path,
    workspace: &Path,
    workspace_id: &str,
    run_id: &str,
    prompt: &str,
    deadline: Option<SystemTime>,
    parent_run_id: Option<&str>,
    delegation_depth: u8,
) -> io::Result<()> {
    let executable = std::env::current_exe()?;
    let mut command = Command::new(executable);
    command
        .arg("--worker")
        .arg("run")
        .arg("--run-id")
        .arg(run_id)
        .arg("--workspace-id")
        .arg(workspace_id)
        .arg("--workspace")
        .arg(workspace)
        .arg("--store")
        .arg(store)
        .arg("--pi")
        .arg(pi)
        .arg("--prompt")
        .arg(prompt)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(deadline) = deadline {
        let millis = deadline
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        command.arg("--deadline-ms").arg(millis.to_string());
    }
    if let Some(parent_run_id) = parent_run_id {
        command.arg("--parent-run-id").arg(parent_run_id);
    }
    command
        .arg("--delegation-depth")
        .arg(delegation_depth.to_string());
    detach(&mut command);
    command.spawn().map(drop)
}

pub fn list_runs(store: &Path) -> io::Result<Vec<RunRecord>> {
    RunStore::new(store.to_path_buf())?.list()
}

pub fn list_goals(store: &Path) -> io::Result<Vec<GoalRecord>> {
    GoalTaskStore::new(store.to_path_buf())?.list_goals()
}

pub fn list_tasks(store: &Path, goal_id: &str) -> io::Result<Vec<TaskRecord>> {
    GoalTaskStore::new(store.to_path_buf())?.list_tasks(goal_id)
}

#[cfg(windows)]
fn detach(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;
    const DETACHED_PROCESS: u32 = 0x00000008;
    command.creation_flags(CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS);
}

#[cfg(not(windows))]
fn detach(_command: &mut Command) {}
