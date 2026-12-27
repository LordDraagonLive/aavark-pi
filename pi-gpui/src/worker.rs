//! AARVAK worker companion entry point and desktop-side run/goal adapters.
//!
//! `aarvak --worker ...` runs without GPUI. The desktop launches this same
//! installed executable as a detached child, so closing the window does not
//! own or terminate an admitted background run.

use aarvak_core::{
    GoalRecord, OccurrenceRecord, OccurrenceState, RunRecord, RunState, ScheduleRecord, TaskRecord,
};
use aarvak_worker::{
    AutomationStore, GoalTaskStore, PiRunRequest, PiSupervisor, RunStore, StreamEvent,
    TrustedWorkspace,
};
use chrono::{DateTime, Utc};
use chrono_tz::Tz;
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
                serde_json::to_string_pretty(&list_runs(Path::new(&store))?)
                    .map_err(io::Error::other)?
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
        Some("list-schedules") => {
            let store = required_argument(&arguments[1..], "--store")?;
            println!(
                "{}",
                serde_json::to_string_pretty(&list_schedules(Path::new(&store))?)
                    .map_err(io::Error::other)?
            );
            Ok(())
        }
        Some("tick-schedules") => {
            let store = required_argument(&arguments[1..], "--store")?;
            let now_ms = required_argument(&arguments[1..], "--now-ms")?
                .parse()
                .map_err(io::Error::other)?;
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &AutomationStore::new(PathBuf::from(store))?.claim_due(now_ms, 86_400_000)?
                )
                .map_err(io::Error::other)?
            );
            Ok(())
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: aarvak --worker serve | start/run --run-id ID --workspace-id ID --workspace PATH --store PATH --pi PATH --prompt TEXT | recover-runs/list-runs/list-goals/list-tasks/list-schedules/tick-schedules",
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
    schedule_store: Option<PathBuf>,
    schedule_id: Option<String>,
    occurrence_due_ms: Option<u64>,
}

impl WorkerCommand {
    fn parse(arguments: &[std::ffi::OsString]) -> io::Result<Self> {
        let value = |name: &str| -> io::Result<std::ffi::OsString> {
            arguments
                .windows(2)
                .find(|pair| pair[0] == std::ffi::OsStr::new(name))
                .map(|pair| pair[1].clone())
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, format!("missing {name}"))
                })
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
            schedule_store: optional("--schedule-store").map(PathBuf::from),
            schedule_id: optional("--schedule-id")
                .map(|value| value.to_string_lossy().into_owned()),
            occurrence_due_ms: optional("--occurrence-due-ms")
                .and_then(|value| value.to_string_lossy().parse().ok()),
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
            StreamEvent::Status(record) => {
                println!("{}", json!({"type": "status", "data": record}))
            }
        }
        io::stdout().flush()?;
    }
    let record = handle.join()?;
    if let (Some(schedule_store), Some(schedule_id), Some(due_ms)) = (
        command.schedule_store,
        command.schedule_id,
        command.occurrence_due_ms,
    ) {
        let store = AutomationStore::new(schedule_store)?;
        let (state, outcome) = occurrence_outcome(&record);
        store.finish_occurrence(
            &schedule_id,
            due_ms,
            Some(record.id.clone()),
            outcome,
            state,
            unix_time_ms(),
        )?;
    }
    if record.state.is_terminal() {
        Ok(())
    } else {
        Err(io::Error::other(
            "worker run ended without a terminal state",
        ))
    }
}

fn occurrence_outcome(record: &RunRecord) -> (OccurrenceState, String) {
    match record.state {
        RunState::Completed => (
            OccurrenceState::Completed,
            record
                .status_detail
                .clone()
                .unwrap_or_else(|| "run completed".into()),
        ),
        RunState::Cancelled => (
            OccurrenceState::Cancelled,
            record
                .status_detail
                .clone()
                .unwrap_or_else(|| "run cancelled".into()),
        ),
        RunState::Failed | RunState::TimedOut => (
            OccurrenceState::Failed,
            record
                .status_detail
                .clone()
                .unwrap_or_else(|| format!("run ended as {:?}", record.state)),
        ),
        RunState::Interrupted => (
            OccurrenceState::Uncertain,
            record
                .status_detail
                .clone()
                .unwrap_or_else(|| "worker interrupted; reconcile before retry".into()),
        ),
        _ => (
            OccurrenceState::Uncertain,
            "worker exited without terminal schedule outcome".into(),
        ),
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
            Some("list_schedules") => {
                let store = AutomationStore::new(required_path(&request, "store")?)?;
                json!({"ok": true, "schedules": store.list_schedules()?})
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
    launch_detached_run_for_occurrence(
        store,
        pi,
        workspace,
        workspace_id,
        run_id,
        prompt,
        deadline,
        parent_run_id,
        delegation_depth,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
fn launch_detached_run_for_occurrence(
    store: &Path,
    pi: &Path,
    workspace: &Path,
    workspace_id: &str,
    run_id: &str,
    prompt: &str,
    deadline: Option<SystemTime>,
    parent_run_id: Option<&str>,
    delegation_depth: u8,
    occurrence: Option<(&Path, &str, u64)>,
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
    if let Some((schedule_store, schedule_id, due_ms)) = occurrence {
        command
            .arg("--schedule-store")
            .arg(schedule_store)
            .arg("--schedule-id")
            .arg(schedule_id)
            .arg("--occurrence-due-ms")
            .arg(due_ms.to_string());
    }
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

pub fn list_schedules(store: &Path) -> io::Result<Vec<ScheduleRecord>> {
    AutomationStore::new(store.to_path_buf())?.list_schedules()
}

pub fn create_schedule(store: &Path, schedule: ScheduleRecord) -> io::Result<()> {
    AutomationStore::new(store.to_path_buf())?.create_schedule(schedule)
}

pub fn set_schedule_enabled(store: &Path, id: &str, enabled: bool) -> io::Result<ScheduleRecord> {
    AutomationStore::new(store.to_path_buf())?.set_enabled(id, enabled, unix_time_ms())
}

pub fn app_state_root() -> io::Result<PathBuf> {
    crate::sessions::app_data_directory()
        .map(|path| path.join("state"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "AARVAK data directory unavailable"))
}

pub fn runs_store_path() -> io::Result<PathBuf> {
    Ok(app_state_root()?.join("runs"))
}

pub fn goals_store_path() -> io::Result<PathBuf> {
    Ok(app_state_root()?.join("goals-tasks"))
}

pub fn schedules_store_path() -> io::Result<PathBuf> {
    Ok(app_state_root()?.join("automations"))
}

pub fn list_app_runs() -> io::Result<Vec<RunRecord>> {
    list_runs(&runs_store_path()?)
}

pub fn list_app_goals() -> io::Result<Vec<GoalRecord>> {
    list_goals(&goals_store_path()?)
}

pub fn list_app_tasks(goal_id: &str) -> io::Result<Vec<TaskRecord>> {
    list_tasks(&goals_store_path()?, goal_id)
}

pub fn list_app_schedules() -> io::Result<Vec<ScheduleRecord>> {
    list_schedules(&schedules_store_path()?)
}

pub fn create_app_schedule(schedule: ScheduleRecord) -> io::Result<()> {
    create_schedule(&schedules_store_path()?, schedule)
}

pub fn set_app_schedule_enabled(id: &str, enabled: bool) -> io::Result<ScheduleRecord> {
    set_schedule_enabled(&schedules_store_path()?, id, enabled)
}

pub fn list_app_occurrences(schedule_id: Option<&str>) -> io::Result<Vec<OccurrenceRecord>> {
    let schedule_store = AutomationStore::new(schedules_store_path()?)?;
    reconcile_schedule_occurrences(&schedule_store, &RunStore::new(runs_store_path()?)?)?;
    schedule_store.list_occurrences(schedule_id)
}

fn reconcile_schedule_occurrences(
    schedule_store: &AutomationStore,
    run_store: &RunStore,
) -> io::Result<Vec<OccurrenceRecord>> {
    let mut reconciled = Vec::new();
    for occurrence in schedule_store.list_occurrences(None)? {
        if occurrence.state != OccurrenceState::Dispatched {
            continue;
        }
        let Some(run_id) = occurrence.run_id.as_deref() else {
            reconciled.push(schedule_store.finish_occurrence(
                &occurrence.schedule_id,
                occurrence.due_utc_ms,
                None,
                "dispatched occurrence has no linked run",
                OccurrenceState::Uncertain,
                unix_time_ms(),
            )?);
            continue;
        };
        let run = match run_store.load(run_id) {
            Ok(run) => run,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        let (state, outcome) = match run.state {
            RunState::Completed => (
                OccurrenceState::Completed,
                run.status_detail.unwrap_or_else(|| "run completed".into()),
            ),
            RunState::Cancelled => (
                OccurrenceState::Cancelled,
                run.status_detail.unwrap_or_else(|| "run cancelled".into()),
            ),
            RunState::Failed | RunState::TimedOut => (
                OccurrenceState::Failed,
                run.status_detail
                    .unwrap_or_else(|| format!("run ended as {:?}", run.state)),
            ),
            RunState::Interrupted => (
                OccurrenceState::Uncertain,
                run.status_detail
                    .unwrap_or_else(|| "worker interrupted; reconcile before retry".into()),
            ),
            RunState::Queued | RunState::Starting | RunState::Running | RunState::Waiting => {
                continue;
            }
        };
        reconciled.push(schedule_store.finish_occurrence(
            &occurrence.schedule_id,
            occurrence.due_utc_ms,
            Some(run_id.to_string()),
            outcome,
            state,
            unix_time_ms(),
        )?);
    }
    Ok(reconciled)
}

/// Claims due schedules and dispatches each through the same detached worker
/// entry point as owner-started background work. Dispatch failure is persisted
/// as a failed occurrence rather than silently losing the claim.
pub fn dispatch_due_app_schedules(pi: &Path) -> io::Result<Vec<OccurrenceRecord>> {
    let schedule_store = AutomationStore::new(schedules_store_path()?)?;
    let now = unix_time_ms();
    let mut due = schedule_store.reclaim_expired(now, aarvak_worker::DEFAULT_SCHEDULE_LEASE_MS)?;
    due.extend(schedule_store.claim_due(now, 86_400_000)?);
    dispatch_occurrences(pi, &schedule_store, due)
}

pub fn run_app_schedule_now(id: &str, pi: &Path) -> io::Result<OccurrenceRecord> {
    let schedule_store = AutomationStore::new(schedules_store_path()?)?;
    let occurrence = schedule_store.create_run_now(id, unix_time_ms())?;
    dispatch_occurrences(pi, &schedule_store, vec![occurrence])?
        .into_iter()
        .next()
        .ok_or_else(|| io::Error::other("manual occurrence was not dispatched"))
}

pub fn preview_app_schedule(id: &str, count: usize) -> io::Result<Vec<u64>> {
    AutomationStore::new(schedules_store_path()?)?.preview_next(id, count)
}

pub fn format_schedule_time(timestamp_ms: u64, timezone: &str) -> String {
    let timezone = timezone.parse::<Tz>().unwrap_or(chrono_tz::UTC);
    DateTime::<Utc>::from_timestamp_millis(timestamp_ms as i64)
        .map(|time| {
            time.with_timezone(&timezone)
                .format("%Y-%m-%d %H:%M:%S %Z")
                .to_string()
        })
        .unwrap_or_else(|| format!("UTC ms {timestamp_ms}"))
}

fn dispatch_occurrences(
    pi: &Path,
    schedule_store: &AutomationStore,
    due: Vec<OccurrenceRecord>,
) -> io::Result<Vec<OccurrenceRecord>> {
    let mut results = Vec::with_capacity(due.len());
    for occurrence in due {
        if occurrence.state == aarvak_core::OccurrenceState::Missed {
            results.push(occurrence);
            continue;
        }
        let schedule = schedule_store.load_schedule(&occurrence.schedule_id)?;
        let workspace = PathBuf::from(&schedule.workspace_id);
        let run_id = format!(
            "schedule-{}-{}",
            sanitize_id(&schedule.id),
            occurrence.due_utc_ms
        );
        let schedule_path = schedules_store_path()?;
        match launch_detached_run_for_occurrence(
            &runs_store_path()?,
            pi,
            &workspace,
            &schedule.workspace_id,
            &run_id,
            &schedule.prompt,
            Some(SystemTime::now() + Duration::from_secs(30 * 60)),
            None,
            0,
            Some((&schedule_path, &schedule.id, occurrence.due_utc_ms)),
        ) {
            Ok(()) => {
                let mut linked = occurrence;
                linked.state = aarvak_core::OccurrenceState::Dispatched;
                linked.run_id = Some(run_id.clone());
                schedule_store.save_occurrence(&linked)?;
                let mut schedule = schedule_store.load_schedule(&schedule.id)?;
                schedule.last_run_id = Some(run_id);
                schedule.last_outcome = Some("dispatched".into());
                schedule.updated_at_ms = unix_time_ms();
                schedule.version = schedule.version.saturating_add(1);
                schedule_store.save_schedule(&schedule)?;
                results.push(linked);
            }
            Err(error) => {
                results.push(schedule_store.complete_occurrence(
                    &schedule.id,
                    occurrence.due_utc_ms,
                    Some(run_id),
                    format!("dispatch failed: {error}"),
                    false,
                    unix_time_ms(),
                )?);
            }
        }
    }
    Ok(results)
}

fn sanitize_id(id: &str) -> String {
    id.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
                character
            } else {
                '-'
            }
        })
        .take(64)
        .collect()
}

fn unix_time_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(u64::MAX as u128) as u64
}

pub fn cancel_detached_run(run_id: &str) -> io::Result<RunRecord> {
    let store = RunStore::new(runs_store_path()?)?;
    let record = store.load(run_id)?;
    let Some(pid) = record.process_id else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "run has no active process",
        ));
    };
    terminate_pid_tree(pid)?;
    let mut record = store.load(run_id)?;
    record.state = aarvak_core::RunState::Cancelled;
    record.status_detail = Some("cancelled from AARVAK Runs panel".into());
    record.process_id = None;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(u64::MAX as u128) as u64;
    record.updated_at_ms = now;
    record.ended_at_ms = Some(now);
    store.save(&record)?;
    Ok(record)
}

#[cfg(windows)]
fn terminate_pid_tree(pid: u32) -> io::Result<()> {
    use std::os::windows::process::CommandExt;
    let status = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .creation_flags(0x08000000)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(
            "Windows could not terminate the run process tree",
        ))
    }
}

#[cfg(not(windows))]
fn terminate_pid_tree(pid: u32) -> io::Result<()> {
    let status = Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other("could not terminate run"))
    }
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
