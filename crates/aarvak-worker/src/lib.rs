//! Windows-first supervision for an installed Pi RPC process.
//!
//! The supervisor owns process lifetime, JSONL/stderr streaming, cancellation,
//! deadlines, heartbeats, and a durable per-run ledger. It deliberately does
//! not grant authority: callers must explicitly trust a workspace before it can
//! be used, and Pi starts with project-local resources disabled unless the run
//! request opts in.

use aarvak_core::{
    ApprovalRecord, ApprovalState, ArtifactReference, EvidenceReference, GoalRecord, GoalState,
    OccurrenceRecord, OccurrenceState, RunRecord, RunState, ScheduleRecord, ScheduleRecurrence,
    TaskRecord, TaskState,
};
use chrono::{
    DateTime, Datelike, Duration as ChronoDuration, LocalResult, TimeZone, Timelike, Utc,
};
use chrono_tz::Tz;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const BERNARD_PROFILE: &str = include_str!("../../../pi-gpui/assets/bernard-profile.md");

pub const MAX_CONCURRENT_RUNS: usize = 3;
pub const MAX_DELEGATION_DEPTH: u8 = 1;
pub const MAX_ITERATIONS: u32 = 20;
pub const MAX_REVIEW_CYCLES: u32 = 2;
pub const DEFAULT_HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
pub const DEFAULT_ABORT_GRACE: Duration = Duration::from_secs(3);
pub const DEFAULT_SCHEDULE_LEASE_MS: u64 = 60_000;
const POLL_INTERVAL: Duration = Duration::from_millis(50);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerEvent {
    Accepted,
    AgentStarted,
    AgentEnded,
    AgentSettled,
    Aborted,
    TimedOut,
    ChildExited,
}

pub fn prompt_request(id: impl Into<String>, message: impl Into<String>) -> Value {
    json!({ "id": id.into(), "type": "prompt", "message": message.into() })
}

pub fn abort_request(id: impl Into<String>) -> Value {
    json!({ "id": id.into(), "type": "abort" })
}

pub fn can_continue(run: &RunRecord) -> bool {
    run.iteration < MAX_ITERATIONS && run.review_cycles <= MAX_REVIEW_CYCLES
}

pub fn transition(run: &mut RunRecord, event: WorkerEvent) {
    run.state = match event {
        WorkerEvent::Accepted | WorkerEvent::AgentStarted => RunState::Running,
        WorkerEvent::AgentEnded => RunState::Waiting,
        WorkerEvent::AgentSettled => RunState::Completed,
        WorkerEvent::Aborted => RunState::Cancelled,
        WorkerEvent::TimedOut => RunState::TimedOut,
        WorkerEvent::ChildExited => RunState::Failed,
    };
}

#[derive(Debug, Clone)]
pub struct TrustedWorkspace {
    root: PathBuf,
}

impl TrustedWorkspace {
    pub fn new(root: impl AsRef<Path>) -> io::Result<Self> {
        let root = fs::canonicalize(root)?;
        if !root.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "trusted workspace must be a directory",
            ));
        }
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn resolve_existing(&self, candidate: impl AsRef<Path>) -> io::Result<PathBuf> {
        let candidate = candidate.as_ref();
        reject_parent_components(candidate)?;
        let candidate = if candidate.is_absolute() {
            candidate.to_path_buf()
        } else {
            self.root.join(candidate)
        };
        let canonical = fs::canonicalize(candidate)?;
        self.ensure_contains(&canonical)?;
        Ok(canonical)
    }

    pub fn resolve_for_write(&self, candidate: impl AsRef<Path>) -> io::Result<PathBuf> {
        let candidate = candidate.as_ref();
        reject_parent_components(candidate)?;
        let candidate = if candidate.is_absolute() {
            candidate.to_path_buf()
        } else {
            self.root.join(candidate)
        };
        let parent = candidate.parent().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "path has no parent directory")
        })?;
        let canonical_parent = fs::canonicalize(parent)?;
        self.ensure_contains(&canonical_parent)?;
        let name = candidate
            .file_name()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?;
        Ok(canonical_parent.join(name))
    }

    fn ensure_contains(&self, candidate: &Path) -> io::Result<()> {
        if candidate == self.root || candidate.starts_with(&self.root) {
            Ok(())
        } else {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "path {} is outside trusted workspace {}",
                    candidate.display(),
                    self.root.display()
                ),
            ))
        }
    }
}

fn reject_parent_components(path: &Path) -> io::Result<()> {
    if path
        .components()
        .any(|component| component == Component::ParentDir)
    {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "parent traversal is not allowed in a trusted workspace path",
        ))
    } else {
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct RunStore {
    root: PathBuf,
}

impl RunStore {
    pub fn new(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn run_directory(&self, run_id: &str) -> io::Result<PathBuf> {
        validate_run_id(run_id)?;
        Ok(self.root.join(run_id))
    }

    pub fn load(&self, run_id: &str) -> io::Result<RunRecord> {
        let path = self.run_directory(run_id)?.join("run.json");
        let file = File::open(path)?;
        serde_json::from_reader(BufReader::new(file)).map_err(invalid_data)
    }

    pub fn list(&self) -> io::Result<Vec<RunRecord>> {
        let mut records = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let path = entry.path().join("run.json");
            if !path.is_file() {
                continue;
            }
            let file = File::open(path)?;
            records.push(serde_json::from_reader(BufReader::new(file)).map_err(invalid_data)?);
        }
        records.sort_by_key(|record: &RunRecord| record.created_at_ms);
        Ok(records)
    }

    pub fn mark_stale_runs_interrupted(&self) -> io::Result<Vec<String>> {
        let mut changed = Vec::new();
        for mut record in self.list()? {
            if matches!(
                record.state,
                RunState::Starting | RunState::Running | RunState::Waiting
            ) {
                record.state = RunState::Interrupted;
                let now = unix_time_ms();
                record.updated_at_ms = now;
                record.ended_at_ms = Some(now);
                record.process_id = None;
                record.status_detail = Some("worker restarted while run was active".into());
                self.persist(&record)?;
                changed.push(record.id);
            }
        }
        Ok(changed)
    }

    fn initialize(&self, record: &mut RunRecord) -> io::Result<RunArtifacts> {
        let directory = self.run_directory(&record.id)?;
        fs::create_dir_all(&directory)?;
        let artifacts = RunArtifacts::new(directory);
        record.artifacts = artifacts.references();
        self.persist(record)?;
        Ok(artifacts)
    }

    pub fn save(&self, record: &RunRecord) -> io::Result<()> {
        let directory = self.run_directory(&record.id)?;
        fs::create_dir_all(&directory)?;
        atomic_write_json(&directory.join("run.json"), record)
    }

    fn persist(&self, record: &RunRecord) -> io::Result<()> {
        self.save(record)
    }
}

fn validate_run_id(run_id: &str) -> io::Result<()> {
    validate_id(run_id, "run")
}

fn validate_id(id: &str, kind: &str) -> io::Result<()> {
    if !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{kind} ID must contain only ASCII letters, digits, '-' or '_'"),
        ))
    }
}

#[derive(Debug, Clone)]
pub struct GoalTaskStore {
    root: PathBuf,
}

impl GoalTaskStore {
    pub fn new(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        fs::create_dir_all(root.join("goals"))?;
        fs::create_dir_all(root.join("tasks"))?;
        Ok(Self { root })
    }

    pub fn create_goal(&self, goal: GoalRecord) -> io::Result<()> {
        validate_id(&goal.id, "goal")?;
        if goal.objective.trim().is_empty() || goal.acceptance_criteria.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "goal objective and acceptance criteria are required",
            ));
        }
        let path = self.goal_path(&goal.id)?;
        if path.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "goal already exists",
            ));
        }
        atomic_write_json(&path, &goal)
    }

    pub fn load_goal(&self, id: &str) -> io::Result<GoalRecord> {
        read_json(&self.goal_path(id)?)
    }

    pub fn list_goals(&self) -> io::Result<Vec<GoalRecord>> {
        read_json_directory(&self.root.join("goals"))
    }

    pub fn set_goal_state(
        &self,
        id: &str,
        state: GoalState,
        now_ms: u64,
    ) -> io::Result<GoalRecord> {
        let mut goal = self.load_goal(id)?;
        if goal.state.is_terminal() && goal.state != state {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "terminal goals cannot be reactivated",
            ));
        }
        if state == GoalState::Completed {
            self.ensure_goal_completable(&goal)?;
            goal.completed_at_ms = Some(now_ms);
        }
        goal.state = state;
        goal.updated_at_ms = now_ms;
        atomic_write_json(&self.goal_path(id)?, &goal)?;
        Ok(goal)
    }

    pub fn add_goal_evidence(
        &self,
        id: &str,
        evidence: EvidenceReference,
        now_ms: u64,
    ) -> io::Result<GoalRecord> {
        let mut goal = self.load_goal(id)?;
        goal.evidence.push(evidence);
        goal.updated_at_ms = now_ms;
        atomic_write_json(&self.goal_path(id)?, &goal)?;
        Ok(goal)
    }

    pub fn create_task(&self, task: TaskRecord) -> io::Result<()> {
        validate_id(&task.id, "task")?;
        let mut goal = self.load_goal(&task.goal_id)?;
        if task.title.trim().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "task title is required",
            ));
        }
        for dependency in &task.dependencies {
            let dependency = self.load_task(dependency)?;
            if dependency.goal_id != task.goal_id {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "task dependencies must belong to the same goal",
                ));
            }
        }
        let path = self.task_path(&task.id)?;
        if path.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "task already exists",
            ));
        }
        atomic_write_json(&path, &task)?;
        goal.task_ids.push(task.id);
        goal.updated_at_ms = goal.updated_at_ms.max(task.created_at_ms);
        atomic_write_json(&self.goal_path(&goal.id)?, &goal)
    }

    pub fn load_task(&self, id: &str) -> io::Result<TaskRecord> {
        read_json(&self.task_path(id)?)
    }

    pub fn list_tasks(&self, goal_id: &str) -> io::Result<Vec<TaskRecord>> {
        let mut tasks: Vec<TaskRecord> = read_json_directory(&self.root.join("tasks"))?;
        tasks.retain(|task| task.goal_id == goal_id);
        tasks.sort_by_key(|task| (task.priority, task.created_at_ms));
        Ok(tasks)
    }

    pub fn set_task_state(
        &self,
        id: &str,
        state: TaskState,
        now_ms: u64,
    ) -> io::Result<TaskRecord> {
        let mut task = self.load_task(id)?;
        if task.state.is_terminal() && task.state != state {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "terminal tasks cannot be reactivated",
            ));
        }
        if matches!(
            state,
            TaskState::Ready | TaskState::Running | TaskState::Verifying
        ) {
            self.ensure_dependencies_completed(&task)?;
        }
        if state == TaskState::Completed {
            self.ensure_dependencies_completed(&task)?;
            if task.evidence.is_empty() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "task completion requires evidence",
                ));
            }
            task.completed_at_ms = Some(now_ms);
        }
        task.state = state;
        task.updated_at_ms = now_ms;
        task.version = task.version.saturating_add(1);
        atomic_write_json(&self.task_path(id)?, &task)?;
        Ok(task)
    }

    pub fn add_task_evidence(
        &self,
        id: &str,
        evidence: EvidenceReference,
        now_ms: u64,
    ) -> io::Result<TaskRecord> {
        let mut task = self.load_task(id)?;
        task.evidence.push(evidence);
        task.updated_at_ms = now_ms;
        task.version = task.version.saturating_add(1);
        atomic_write_json(&self.task_path(id)?, &task)?;
        Ok(task)
    }

    pub fn set_task_blocker(
        &self,
        id: &str,
        blocker: Option<String>,
        now_ms: u64,
    ) -> io::Result<TaskRecord> {
        let mut task = self.load_task(id)?;
        task.blocker = blocker;
        task.state = if task.blocker.is_some() {
            TaskState::Blocked
        } else {
            TaskState::Ready
        };
        task.updated_at_ms = now_ms;
        task.version = task.version.saturating_add(1);
        atomic_write_json(&self.task_path(id)?, &task)?;
        Ok(task)
    }

    fn ensure_dependencies_completed(&self, task: &TaskRecord) -> io::Result<()> {
        for dependency in &task.dependencies {
            if self.load_task(dependency)?.state != TaskState::Completed {
                return Err(io::Error::new(
                    io::ErrorKind::WouldBlock,
                    format!("dependency {dependency} is not completed"),
                ));
            }
        }
        Ok(())
    }

    fn ensure_goal_completable(&self, goal: &GoalRecord) -> io::Result<()> {
        if goal.acceptance_criteria.is_empty() || goal.evidence.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "goal completion requires acceptance criteria and evidence",
            ));
        }
        let tasks = self.list_tasks(&goal.id)?;
        if tasks.is_empty() || tasks.iter().any(|task| task.state != TaskState::Completed) {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "all goal tasks must be completed before the goal",
            ));
        }
        Ok(())
    }

    fn goal_path(&self, id: &str) -> io::Result<PathBuf> {
        validate_id(id, "goal")?;
        Ok(self.root.join("goals").join(format!("{id}.json")))
    }

    fn task_path(&self, id: &str) -> io::Result<PathBuf> {
        validate_id(id, "task")?;
        Ok(self.root.join("tasks").join(format!("{id}.json")))
    }
}

#[derive(Debug, Clone)]
pub struct AutomationStore {
    root: PathBuf,
}

struct StoreLock {
    path: PathBuf,
}

impl Drop for StoreLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

impl AutomationStore {
    pub fn new(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        fs::create_dir_all(root.join("schedules"))?;
        fs::create_dir_all(root.join("occurrences"))?;
        Ok(Self { root })
    }

    fn lock(&self, now_ms: u64) -> io::Result<StoreLock> {
        let path = self.root.join("scheduler.lock");
        for _ in 0..200 {
            match OpenOptions::new().create_new(true).write(true).open(&path) {
                Ok(mut file) => {
                    writeln!(file, "{} {}", std::process::id(), now_ms)?;
                    file.sync_all()?;
                    return Ok(StoreLock { path });
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    let stale = fs::metadata(&path)
                        .and_then(|metadata| metadata.modified())
                        .ok()
                        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
                        .is_some_and(|age| age > Duration::from_secs(120));
                    if stale {
                        let _ = fs::remove_file(&path);
                        continue;
                    }
                    thread::sleep(Duration::from_millis(5));
                }
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            "scheduler state is locked by another process",
        ))
    }

    pub fn create_schedule(&self, schedule: ScheduleRecord) -> io::Result<()> {
        validate_id(&schedule.id, "schedule")?;
        if schedule.prompt.trim().is_empty() || schedule.timezone.trim().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "schedule prompt and timezone are required",
            ));
        }
        let path = self.schedule_path(&schedule.id)?;
        if path.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "schedule already exists",
            ));
        }
        atomic_write_json(&path, &schedule)
    }

    pub fn save_schedule(&self, schedule: &ScheduleRecord) -> io::Result<()> {
        atomic_write_json(&self.schedule_path(&schedule.id)?, schedule)
    }

    pub fn load_schedule(&self, id: &str) -> io::Result<ScheduleRecord> {
        read_json(&self.schedule_path(id)?)
    }

    pub fn save_occurrence(&self, occurrence: &OccurrenceRecord) -> io::Result<()> {
        atomic_write_json(
            &self.occurrence_path(&occurrence.schedule_id, occurrence.due_utc_ms)?,
            occurrence,
        )
    }

    pub fn list_schedules(&self) -> io::Result<Vec<ScheduleRecord>> {
        let mut schedules = read_json_directory(&self.root.join("schedules"))?;
        schedules.sort_by_key(|schedule: &ScheduleRecord| schedule.next_due_utc_ms);
        Ok(schedules)
    }

    pub fn list_occurrences(&self, schedule_id: Option<&str>) -> io::Result<Vec<OccurrenceRecord>> {
        let mut occurrences: Vec<OccurrenceRecord> =
            read_json_directory(&self.root.join("occurrences"))?;
        if let Some(schedule_id) = schedule_id {
            occurrences.retain(|occurrence| occurrence.schedule_id == schedule_id);
        }
        occurrences.sort_by_key(|occurrence| occurrence.due_utc_ms);
        Ok(occurrences)
    }

    pub fn set_enabled(&self, id: &str, enabled: bool, now_ms: u64) -> io::Result<ScheduleRecord> {
        let mut schedule = self.load_schedule(id)?;
        schedule.enabled = enabled;
        schedule.updated_at_ms = now_ms;
        schedule.version = schedule.version.saturating_add(1);
        self.save_schedule(&schedule)?;
        Ok(schedule)
    }

    pub fn claim_due(&self, now_ms: u64, stale_after_ms: u64) -> io::Result<Vec<OccurrenceRecord>> {
        self.claim_due_with_lease(now_ms, stale_after_ms, DEFAULT_SCHEDULE_LEASE_MS)
    }

    pub fn claim_due_with_lease(
        &self,
        now_ms: u64,
        stale_after_ms: u64,
        lease_ms: u64,
    ) -> io::Result<Vec<OccurrenceRecord>> {
        let _lock = self.lock(now_ms)?;
        let mut claimed = Vec::new();
        for mut schedule in self.list_schedules()? {
            if !schedule.enabled || schedule.next_due_utc_ms > now_ms {
                continue;
            }
            let due = schedule.next_due_utc_ms;
            let occurrence_path = self.occurrence_path(&schedule.id, due)?;
            let stale = now_ms.saturating_sub(due) > stale_after_ms;
            let token = format!("{}-{now_ms}-{}", schedule.id, std::process::id());
            let occurrence = OccurrenceRecord {
                schedule_id: schedule.id.clone(),
                due_utc_ms: due,
                state: if stale {
                    OccurrenceState::Missed
                } else {
                    OccurrenceState::Claimed
                },
                run_id: None,
                claimed_at_ms: now_ms,
                lease_expires_at_ms: (!stale).then(|| now_ms.saturating_add(lease_ms)),
                claim_token: (!stale).then_some(token),
                manual: false,
                attempt: 1,
                outcome: stale.then(|| "stale occurrence skipped".into()),
            };
            match atomic_create_json(&occurrence_path, &occurrence) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
            schedule.last_outcome = occurrence.outcome.clone();
            schedule.next_due_utc_ms =
                next_due_utc_ms_in_timezone(&schedule.recurrence, due, &schedule.timezone)?;
            if matches!(schedule.recurrence, ScheduleRecurrence::Once) {
                schedule.enabled = false;
            }
            schedule.updated_at_ms = now_ms;
            schedule.version = schedule.version.saturating_add(1);
            if let Err(error) = self.save_schedule(&schedule) {
                let _ = fs::remove_file(&occurrence_path);
                return Err(error);
            }
            claimed.push(occurrence);
        }
        Ok(claimed)
    }

    pub fn reclaim_expired(&self, now_ms: u64, lease_ms: u64) -> io::Result<Vec<OccurrenceRecord>> {
        let _lock = self.lock(now_ms)?;
        let mut reclaimed = Vec::new();
        for mut occurrence in self.list_occurrences(None)? {
            if occurrence.state != OccurrenceState::Claimed
                || occurrence.run_id.is_some()
                || occurrence
                    .lease_expires_at_ms
                    .is_none_or(|expires| expires > now_ms)
            {
                continue;
            }
            occurrence.claimed_at_ms = now_ms;
            occurrence.lease_expires_at_ms = Some(now_ms.saturating_add(lease_ms));
            occurrence.claim_token = Some(format!(
                "{}-{now_ms}-{}",
                occurrence.schedule_id,
                std::process::id()
            ));
            occurrence.attempt = occurrence.attempt.saturating_add(1);
            occurrence.outcome = Some("expired claim reclaimed".into());
            self.save_occurrence(&occurrence)?;
            reclaimed.push(occurrence);
        }
        Ok(reclaimed)
    }

    pub fn create_run_now(&self, schedule_id: &str, now_ms: u64) -> io::Result<OccurrenceRecord> {
        let _lock = self.lock(now_ms)?;
        let schedule = self.load_schedule(schedule_id)?;
        let mut due = now_ms;
        while self.occurrence_path(&schedule.id, due)?.exists() {
            due = due.saturating_add(1);
        }
        let occurrence = OccurrenceRecord {
            schedule_id: schedule.id,
            due_utc_ms: due,
            state: OccurrenceState::Claimed,
            run_id: None,
            claimed_at_ms: now_ms,
            lease_expires_at_ms: Some(now_ms.saturating_add(DEFAULT_SCHEDULE_LEASE_MS)),
            claim_token: Some(format!("manual-{now_ms}-{}", std::process::id())),
            manual: true,
            attempt: 1,
            outcome: Some("manual run requested".into()),
        };
        atomic_create_json(
            &self.occurrence_path(&occurrence.schedule_id, occurrence.due_utc_ms)?,
            &occurrence,
        )?;
        Ok(occurrence)
    }

    pub fn preview_next(&self, id: &str, count: usize) -> io::Result<Vec<u64>> {
        let schedule = self.load_schedule(id)?;
        preview_due_times(&schedule, count)
    }

    pub fn complete_occurrence(
        &self,
        schedule_id: &str,
        due_utc_ms: u64,
        run_id: Option<String>,
        outcome: impl Into<String>,
        success: bool,
        now_ms: u64,
    ) -> io::Result<OccurrenceRecord> {
        self.finish_occurrence(
            schedule_id,
            due_utc_ms,
            run_id,
            outcome,
            if success {
                OccurrenceState::Completed
            } else {
                OccurrenceState::Failed
            },
            now_ms,
        )
    }

    pub fn finish_occurrence(
        &self,
        schedule_id: &str,
        due_utc_ms: u64,
        run_id: Option<String>,
        outcome: impl Into<String>,
        state: OccurrenceState,
        now_ms: u64,
    ) -> io::Result<OccurrenceRecord> {
        if !matches!(
            state,
            OccurrenceState::Completed
                | OccurrenceState::Failed
                | OccurrenceState::Cancelled
                | OccurrenceState::Uncertain
        ) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "occurrence final state must be terminal",
            ));
        }
        let path = self.occurrence_path(schedule_id, due_utc_ms)?;
        let mut occurrence: OccurrenceRecord = read_json(&path)?;
        occurrence.state = state;
        occurrence.run_id = run_id.clone();
        occurrence.outcome = Some(outcome.into());
        atomic_write_json(&path, &occurrence)?;
        let mut schedule = self.load_schedule(schedule_id)?;
        schedule.last_run_id = run_id;
        schedule.last_outcome = occurrence.outcome.clone();
        schedule.updated_at_ms = now_ms;
        schedule.version = schedule.version.saturating_add(1);
        self.save_schedule(&schedule)?;
        Ok(occurrence)
    }

    fn schedule_path(&self, id: &str) -> io::Result<PathBuf> {
        validate_id(id, "schedule")?;
        Ok(self.root.join("schedules").join(format!("{id}.json")))
    }

    fn occurrence_path(&self, schedule_id: &str, due_utc_ms: u64) -> io::Result<PathBuf> {
        validate_id(schedule_id, "schedule")?;
        Ok(self
            .root
            .join("occurrences")
            .join(format!("{schedule_id}-{due_utc_ms}.json")))
    }
}

pub fn preview_due_times(schedule: &ScheduleRecord, count: usize) -> io::Result<Vec<u64>> {
    let mut times = Vec::new();
    let mut due = schedule.next_due_utc_ms;
    for _ in 0..count {
        if due == u64::MAX {
            break;
        }
        times.push(due);
        due = next_due_utc_ms_in_timezone(&schedule.recurrence, due, &schedule.timezone)?;
    }
    Ok(times)
}

pub fn next_due_utc_ms_in_timezone(
    recurrence: &ScheduleRecurrence,
    due_utc_ms: u64,
    timezone: &str,
) -> io::Result<u64> {
    if matches!(recurrence, ScheduleRecurrence::Once) {
        return Ok(u64::MAX);
    }
    let timezone: Tz = timezone.parse().map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("unknown schedule timezone {timezone}"),
        )
    })?;
    let due_utc = DateTime::<Utc>::from_timestamp_millis(due_utc_ms as i64).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "schedule due time is outside range",
        )
    })?;
    let local = due_utc.with_timezone(&timezone);
    let date = match recurrence {
        ScheduleRecurrence::Daily => local.date_naive() + ChronoDuration::days(1),
        ScheduleRecurrence::Weekly { weekday } => {
            if !(1..=7).contains(weekday) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "weekly weekday must be Monday=1 through Sunday=7",
                ));
            }
            let current = local.weekday().number_from_monday() as i64;
            let wanted = i64::from(*weekday);
            let days = ((wanted - current).rem_euclid(7)).max(1);
            local.date_naive() + ChronoDuration::days(days)
        }
        ScheduleRecurrence::Once => unreachable!(),
    };
    let local_naive = date
        .and_hms_opt(local.hour(), local.minute(), local.second())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid local due time"))?;
    let next = match timezone.from_local_datetime(&local_naive) {
        LocalResult::Single(value) => value,
        LocalResult::Ambiguous(first, second) => first.min(second),
        LocalResult::None => {
            let mut candidate = local_naive;
            loop {
                candidate += ChronoDuration::minutes(1);
                match timezone.from_local_datetime(&candidate) {
                    LocalResult::Single(value) => break value,
                    LocalResult::Ambiguous(first, second) => break first.min(second),
                    LocalResult::None => {}
                }
            }
        }
    };
    Ok(next.timestamp_millis().max(0) as u64)
}

#[derive(Debug, Clone)]
pub struct ApprovalStore {
    root: PathBuf,
}

impl ApprovalStore {
    pub fn new(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    pub fn create(&self, approval: ApprovalRecord) -> io::Result<()> {
        validate_id(&approval.id, "approval")?;
        if approval.action_hash.trim().is_empty() || approval.nonce.trim().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "approval hash and nonce are required",
            ));
        }
        let path = self.path(&approval.id)?;
        if path.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "approval already exists",
            ));
        }
        atomic_create_json(&path, &approval)
    }

    pub fn load(&self, id: &str) -> io::Result<ApprovalRecord> {
        read_json(&self.path(id)?)
    }

    pub fn list(&self) -> io::Result<Vec<ApprovalRecord>> {
        read_json_directory(&self.root)
    }

    pub fn decide(
        &self,
        id: &str,
        state: ApprovalState,
        now_ms: u64,
    ) -> io::Result<ApprovalRecord> {
        if !matches!(
            state,
            ApprovalState::Approved | ApprovalState::Denied | ApprovalState::Revoked
        ) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid owner decision",
            ));
        }
        let mut approval = self.load(id)?;
        if matches!(
            approval.state,
            ApprovalState::Consumed | ApprovalState::Revoked | ApprovalState::Denied
        ) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "approval is terminal",
            ));
        }
        approval.state = state;
        approval.updated_at_ms = now_ms;
        atomic_write_json(&self.path(id)?, &approval)?;
        Ok(approval)
    }

    pub fn consume(
        &self,
        id: &str,
        action_hash: &str,
        scope: &str,
        nonce: &str,
        now_ms: u64,
    ) -> io::Result<ApprovalRecord> {
        let mut approval = self.load(id)?;
        if now_ms > approval.expires_at_ms {
            approval.state = ApprovalState::Expired;
            approval.updated_at_ms = now_ms;
            atomic_write_json(&self.path(id)?, &approval)?;
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "approval expired",
            ));
        }
        if approval.state != ApprovalState::Approved
            || approval.action_hash != action_hash
            || approval.scope != scope
            || approval.nonce != nonce
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "approval does not match the action",
            ));
        }
        approval.state = ApprovalState::Consumed;
        approval.updated_at_ms = now_ms;
        atomic_write_json(&self.path(id)?, &approval)?;
        Ok(approval)
    }

    fn path(&self, id: &str) -> io::Result<PathBuf> {
        validate_id(id, "approval")?;
        Ok(self.root.join(format!("{id}.json")))
    }
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> io::Result<T> {
    serde_json::from_reader(BufReader::new(File::open(path)?)).map_err(invalid_data)
}

fn read_json_directory<T: serde::de::DeserializeOwned>(directory: &Path) -> io::Result<Vec<T>> {
    let mut records = Vec::new();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry.file_type()?.is_file()
            && entry
                .path()
                .extension()
                .and_then(|extension| extension.to_str())
                == Some("json")
        {
            records.push(read_json(&entry.path())?);
        }
    }
    Ok(records)
}

fn atomic_create_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let file = OpenOptions::new().create_new(true).write(true).open(path)?;
    let mut writer = BufWriter::new(file);
    serde_json::to_writer_pretty(&mut writer, value).map_err(invalid_data)?;
    writer.write_all(b"\n")?;
    writer.flush()?;
    writer.get_ref().sync_all()
}

fn atomic_write_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let temporary = path.with_extension("json.tmp");
    {
        let file = File::create(&temporary)?;
        let mut writer = BufWriter::new(file);
        serde_json::to_writer_pretty(&mut writer, value).map_err(invalid_data)?;
        writer.write_all(b"\n")?;
        writer.flush()?;
        writer.get_ref().sync_all()?;
    }
    if cfg!(windows) && path.exists() {
        fs::remove_file(path)?;
    }
    fs::rename(temporary, path)
}

fn invalid_data(error: impl ToString) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}

#[derive(Debug, Clone)]
struct RunArtifacts {
    directory: PathBuf,
    stdout: PathBuf,
    stderr: PathBuf,
    events: PathBuf,
}

impl RunArtifacts {
    fn new(directory: PathBuf) -> Self {
        Self {
            stdout: directory.join("stdout.jsonl"),
            stderr: directory.join("stderr.log"),
            events: directory.join("events.jsonl"),
            directory,
        }
    }

    fn references(&self) -> Vec<ArtifactReference> {
        [
            ("stdout_jsonl", &self.stdout),
            ("stderr", &self.stderr),
            ("worker_events", &self.events),
        ]
        .into_iter()
        .map(|(kind, path)| ArtifactReference {
            kind: kind.into(),
            path: path
                .strip_prefix(&self.directory)
                .unwrap_or(path)
                .to_string_lossy()
                .into_owned(),
        })
        .collect()
    }
}

#[derive(Debug, Clone)]
pub struct PiRunRequest {
    pub run_id: String,
    pub workspace_id: String,
    pub workspace: TrustedWorkspace,
    pub executable: PathBuf,
    pub prompt: String,
    pub model: Option<String>,
    pub thinking: Option<String>,
    pub deadline: Option<SystemTime>,
    pub session: Option<PathBuf>,
    pub extra_args: Vec<String>,
    pub environment: BTreeMap<String, String>,
    pub load_project_resources: bool,
    pub parent_run_id: Option<String>,
    pub delegation_depth: u8,
}

impl PiRunRequest {
    pub fn new(
        run_id: impl Into<String>,
        workspace_id: impl Into<String>,
        workspace: TrustedWorkspace,
        executable: impl Into<PathBuf>,
        prompt: impl Into<String>,
    ) -> Self {
        Self {
            run_id: run_id.into(),
            workspace_id: workspace_id.into(),
            workspace,
            executable: executable.into(),
            prompt: prompt.into(),
            model: None,
            thinking: None,
            deadline: None,
            session: None,
            extra_args: Vec::new(),
            environment: BTreeMap::new(),
            load_project_resources: false,
            parent_run_id: None,
            delegation_depth: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum StreamEvent {
    Stdout(Value),
    MalformedStdout(String),
    Stderr(String),
    Status(RunRecord),
}

#[derive(Debug)]
enum Control {
    Cancel,
}

#[derive(Debug)]
pub struct RunHandle {
    run_id: String,
    control: mpsc::Sender<Control>,
    events: mpsc::Receiver<StreamEvent>,
    completion: Option<thread::JoinHandle<io::Result<RunRecord>>>,
}

impl RunHandle {
    pub fn run_id(&self) -> &str {
        &self.run_id
    }

    pub fn cancel(&self) -> io::Result<()> {
        self.control
            .send(Control::Cancel)
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "run is no longer active"))
    }

    pub fn events(&self) -> &mpsc::Receiver<StreamEvent> {
        &self.events
    }

    pub fn join(mut self) -> io::Result<RunRecord> {
        let completion = self
            .completion
            .take()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "run was already joined"))?;
        completion
            .join()
            .map_err(|_| io::Error::other("run supervisor thread panicked"))?
    }
}

#[derive(Debug, Clone)]
pub struct PiSupervisor {
    store: RunStore,
    heartbeat_interval: Duration,
    abort_grace: Duration,
}

impl PiSupervisor {
    pub fn new(store: RunStore) -> Self {
        Self {
            store,
            heartbeat_interval: DEFAULT_HEARTBEAT_INTERVAL,
            abort_grace: DEFAULT_ABORT_GRACE,
        }
    }

    pub fn with_timing(mut self, heartbeat_interval: Duration, abort_grace: Duration) -> Self {
        self.heartbeat_interval = heartbeat_interval;
        self.abort_grace = abort_grace;
        self
    }

    pub fn start(&self, request: PiRunRequest) -> io::Result<RunHandle> {
        validate_run_id(&request.run_id)?;
        if request.prompt.trim().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Pi prompt must not be empty",
            ));
        }
        if self.store.run_directory(&request.run_id)?.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("run {} already exists", request.run_id),
            ));
        }
        if request.delegation_depth > MAX_DELEGATION_DEPTH {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "delegation depth {} exceeds the maximum of {MAX_DELEGATION_DEPTH}",
                    request.delegation_depth
                ),
            ));
        }
        if request.delegation_depth > 0 && request.parent_run_id.is_none() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "delegated runs require a parent run ID",
            ));
        }
        let active_runs = self
            .store
            .list()?
            .into_iter()
            .filter(|record| {
                matches!(
                    record.state,
                    RunState::Starting | RunState::Running | RunState::Waiting
                )
            })
            .count();
        if active_runs >= MAX_CONCURRENT_RUNS {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                format!("maximum of {MAX_CONCURRENT_RUNS} concurrent runs reached"),
            ));
        }
        if let Some(session) = &request.session {
            request.workspace.resolve_existing(session)?;
        }

        let now = unix_time_ms();
        let mut record = RunRecord::queued(
            &request.run_id,
            &request.workspace_id,
            request.model.clone(),
            now,
            request.deadline.map(system_time_ms),
        );
        record.state = RunState::Starting;
        record.parent_run_id = request.parent_run_id.clone();
        record.delegation_depth = request.delegation_depth;
        let artifacts = self.store.initialize(&mut record)?;

        let (control_tx, control_rx) = mpsc::channel();
        let (event_tx, event_rx) = mpsc::channel();
        let store = self.store.clone();
        let heartbeat_interval = self.heartbeat_interval;
        let abort_grace = self.abort_grace;
        let run_id = request.run_id.clone();
        let completion = thread::Builder::new()
            .name(format!("aarvak-run-{run_id}"))
            .spawn(move || {
                supervise(
                    store,
                    artifacts,
                    record,
                    request,
                    control_rx,
                    event_tx,
                    heartbeat_interval,
                    abort_grace,
                )
            })?;

        Ok(RunHandle {
            run_id,
            control: control_tx,
            events: event_rx,
            completion: Some(completion),
        })
    }
}

#[derive(Debug)]
enum ReaderMessage {
    StdoutLine(Vec<u8>),
    StderrLine(String),
    StdoutClosed,
    StderrClosed,
}

fn supervise(
    store: RunStore,
    artifacts: RunArtifacts,
    mut record: RunRecord,
    request: PiRunRequest,
    controls: mpsc::Receiver<Control>,
    events: mpsc::Sender<StreamEvent>,
    heartbeat_interval: Duration,
    abort_grace: Duration,
) -> io::Result<RunRecord> {
    let result = supervise_inner(
        &store,
        &artifacts,
        &mut record,
        &request,
        controls,
        &events,
        heartbeat_interval,
        abort_grace,
    );
    if let Err(error) = &result {
        let now = unix_time_ms();
        record.state = RunState::Failed;
        record.updated_at_ms = now;
        record.ended_at_ms = Some(now);
        record.process_id = None;
        record.status_detail = Some(error.to_string());
        let _ = store.persist(&record);
        let _ = events.send(StreamEvent::Status(record.clone()));
    }
    result.map(|()| record)
}

#[allow(clippy::too_many_arguments)]
fn supervise_inner(
    store: &RunStore,
    artifacts: &RunArtifacts,
    record: &mut RunRecord,
    request: &PiRunRequest,
    controls: mpsc::Receiver<Control>,
    events: &mpsc::Sender<StreamEvent>,
    heartbeat_interval: Duration,
    abort_grace: Duration,
) -> io::Result<()> {
    let mut command = pi_command(request)?;
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdin = Arc::new(Mutex::new(Some(
        child.stdin.take().ok_or_else(|| missing_pipe("stdin"))?,
    )));
    let stdout = child.stdout.take().ok_or_else(|| missing_pipe("stdout"))?;
    let stderr = child.stderr.take().ok_or_else(|| missing_pipe("stderr"))?;

    let now = unix_time_ms();
    record.state = RunState::Running;
    record.process_id = Some(child.id());
    record.started_at_ms = Some(now);
    record.last_heartbeat_ms = Some(now);
    record.updated_at_ms = now;
    store.persist(record)?;
    emit_status(events, artifacts, record)?;

    let (reader_tx, reader_rx) = mpsc::channel();
    let stdout_thread = spawn_stdout_reader(stdout, reader_tx.clone());
    let stderr_thread = spawn_stderr_reader(stderr, reader_tx);
    let mut stdout_log = append_file(&artifacts.stdout)?;
    let mut stderr_log = append_file(&artifacts.stderr)?;

    send_jsonl(
        &stdin,
        &prompt_request(format!("prompt-{}", record.id), &request.prompt),
    )?;

    let mut next_heartbeat = SystemTime::now() + heartbeat_interval;
    let mut stop_reason: Option<RunState> = None;
    let mut force_kill_at: Option<SystemTime> = None;
    let mut stdout_closed = false;
    let mut stderr_closed = false;
    let mut status: Option<ExitStatus> = None;

    loop {
        while controls.try_recv().is_ok() {
            if stop_reason.is_none() {
                stop_reason = Some(RunState::Cancelled);
                record.status_detail = Some("cancel requested".into());
                let _ = send_jsonl(&stdin, &abort_request(format!("abort-{}", record.id)));
                force_kill_at = Some(SystemTime::now() + abort_grace);
            }
        }

        if stop_reason.is_none()
            && record.state != RunState::Completed
            && request
                .deadline
                .is_some_and(|deadline| SystemTime::now() >= deadline)
        {
            stop_reason = Some(RunState::TimedOut);
            record.status_detail = Some("deadline exceeded".into());
            let _ = send_jsonl(&stdin, &abort_request(format!("deadline-{}", record.id)));
            force_kill_at = Some(SystemTime::now() + abort_grace);
        }

        if force_kill_at.is_some_and(|deadline| SystemTime::now() >= deadline) {
            if child.try_wait()?.is_none() {
                terminate_process_tree(&mut child)?;
            }
            force_kill_at = None;
        }

        match reader_rx.recv_timeout(POLL_INTERVAL) {
            Ok(ReaderMessage::StdoutLine(bytes)) => {
                stdout_log.write_all(&bytes)?;
                stdout_log.write_all(b"\n")?;
                stdout_log.flush()?;
                match serde_json::from_slice::<Value>(&bytes) {
                    Ok(value) => {
                        apply_rpc_record(record, &value);
                        append_worker_event(artifacts, "stdout", &value)?;
                        let _ = events.send(StreamEvent::Stdout(value));
                    }
                    Err(_) => {
                        let line = String::from_utf8_lossy(&bytes).into_owned();
                        append_worker_event(artifacts, "malformed_stdout", &line)?;
                        let _ = events.send(StreamEvent::MalformedStdout(line));
                    }
                }
                record.updated_at_ms = unix_time_ms();
                store.persist(record)?;
            }
            Ok(ReaderMessage::StderrLine(line)) => {
                let redacted = redact_stderr(&line);
                writeln!(stderr_log, "{redacted}")?;
                stderr_log.flush()?;
                append_worker_event(artifacts, "stderr", &redacted)?;
                let _ = events.send(StreamEvent::Stderr(redacted));
            }
            Ok(ReaderMessage::StdoutClosed) => stdout_closed = true,
            Ok(ReaderMessage::StderrClosed) => stderr_closed = true,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                stdout_closed = true;
                stderr_closed = true;
            }
        }

        if SystemTime::now() >= next_heartbeat {
            record.last_heartbeat_ms = Some(unix_time_ms());
            record.updated_at_ms = record.last_heartbeat_ms.unwrap_or(record.updated_at_ms);
            store.persist(record)?;
            emit_status(events, artifacts, record)?;
            next_heartbeat = SystemTime::now() + heartbeat_interval;
        }

        if record.state == RunState::Completed && stop_reason.is_none() {
            if let Ok(mut input) = stdin.lock() {
                input.take();
            }
        }
        if status.is_none() {
            status = child.try_wait()?;
        }
        if status.is_some() && stdout_closed && stderr_closed {
            break;
        }
    }

    let _ = stdout_thread.join();
    let _ = stderr_thread.join();
    let status = status.or_else(|| child.wait().ok());
    let now = unix_time_ms();
    record.exit_code = status.as_ref().and_then(ExitStatus::code);
    record.process_id = None;
    record.updated_at_ms = now;
    record.ended_at_ms = Some(now);
    record.last_heartbeat_ms = Some(now);
    record.state = match stop_reason {
        Some(reason) => reason,
        None if record.state == RunState::Completed => RunState::Completed,
        None if status.as_ref().is_some_and(ExitStatus::success) => RunState::Interrupted,
        None => RunState::Failed,
    };
    if record.state == RunState::Interrupted && record.status_detail.is_none() {
        record.status_detail = Some("Pi exited before agent_settled".into());
    }
    store.persist(record)?;
    emit_status(events, artifacts, record)?;
    Ok(())
}

fn pi_command(request: &PiRunRequest) -> io::Result<Command> {
    let executable = resolve_executable(&request.executable)?;
    let mut command = Command::new(executable);
    command.args(["--mode", "rpc"]);
    command.arg("--append-system-prompt").arg(BERNARD_PROFILE);
    if !request.load_project_resources {
        command.args([
            "--no-approve",
            "--no-context-files",
            "--no-extensions",
            "--no-skills",
            "--no-prompt-templates",
        ]);
    } else {
        command.arg("--approve");
    }
    if let Some(model) = &request.model {
        command.arg("--model").arg(model);
    }
    if let Some(thinking) = &request.thinking {
        command.arg("--thinking").arg(thinking);
    }
    if let Some(session) = &request.session {
        let session = request.workspace.resolve_existing(session)?;
        command.arg("--session").arg(session);
    }
    command.args(&request.extra_args);
    command.current_dir(request.workspace.root());
    for (name, value) in &request.environment {
        if !allowed_environment_name(name) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("environment variable {name} is not allowed for a supervised run"),
            ));
        }
        command.env(name, value);
    }
    hide_console(&mut command);
    Ok(command)
}

fn resolve_executable(executable: &Path) -> io::Result<PathBuf> {
    if executable.components().count() > 1 || executable.extension().is_some() {
        let executable = fs::canonicalize(executable)?;
        if executable.is_file() {
            return Ok(executable);
        }
    }
    if executable.components().count() == 1 {
        if let Some(path) = find_on_path(executable) {
            return Ok(path);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!("Pi executable {} was not found", executable.display()),
    ))
}

fn find_on_path(name: &Path) -> Option<PathBuf> {
    let name = name.to_str()?;
    let path = std::env::var_os("PATH")?;
    let extensions: Vec<String> = if cfg!(windows) && Path::new(name).extension().is_none() {
        std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into())
            .split(';')
            .filter(|extension| !extension.is_empty())
            .map(str::to_string)
            .chain(std::iter::once(String::new()))
            .collect()
    } else {
        vec![String::new()]
    };
    std::env::split_paths(&path).find_map(|directory| {
        extensions
            .iter()
            .map(|extension| directory.join(format!("{name}{extension}")))
            .find(|candidate| candidate.is_file())
    })
}

fn allowed_environment_name(name: &str) -> bool {
    matches!(
        name,
        "PI_OFFLINE"
            | "PI_CODING_AGENT_DIR"
            | "PI_CODING_AGENT_SESSION_DIR"
            | "HTTP_PROXY"
            | "HTTPS_PROXY"
            | "NO_PROXY"
            | "NODE_EXTRA_CA_CERTS"
    )
}

#[cfg(windows)]
fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console(_command: &mut Command) {}

fn send_jsonl(stdin: &Arc<Mutex<Option<ChildStdin>>>, value: &Value) -> io::Result<()> {
    let mut line = value.to_string();
    if line.contains(['\u{2028}', '\u{2029}']) {
        line = line
            .replace('\u{2028}', "\\u2028")
            .replace('\u{2029}', "\\u2029");
    }
    let mut input = stdin
        .lock()
        .map_err(|_| io::Error::other("Pi stdin lock was poisoned"))?;
    let stdin = input
        .as_mut()
        .ok_or_else(|| io::Error::new(io::ErrorKind::BrokenPipe, "Pi stdin is closed"))?;
    stdin.write_all(line.as_bytes())?;
    stdin.write_all(b"\n")?;
    stdin.flush()
}

fn spawn_stdout_reader(
    stdout: impl Read + Send + 'static,
    sender: mpsc::Sender<ReaderMessage>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut buffer = Vec::new();
        loop {
            buffer.clear();
            match reader.read_until(b'\n', &mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    while matches!(buffer.last(), Some(b'\n' | b'\r')) {
                        buffer.pop();
                    }
                    if !buffer.is_empty()
                        && sender
                            .send(ReaderMessage::StdoutLine(buffer.clone()))
                            .is_err()
                    {
                        return;
                    }
                }
            }
        }
        let _ = sender.send(ReaderMessage::StdoutClosed);
    })
}

fn spawn_stderr_reader(
    stderr: impl Read + Send + 'static,
    sender: mpsc::Sender<ReaderMessage>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        for line in BufReader::new(stderr).lines() {
            match line {
                Ok(line) => {
                    if sender.send(ReaderMessage::StderrLine(line)).is_err() {
                        return;
                    }
                }
                Err(_) => break,
            }
        }
        let _ = sender.send(ReaderMessage::StderrClosed);
    })
}

fn apply_rpc_record(record: &mut RunRecord, value: &Value) {
    match value.get("type").and_then(Value::as_str) {
        Some("response")
            if value.get("command").and_then(Value::as_str) == Some("prompt")
                && value.get("success").and_then(Value::as_bool) == Some(true) =>
        {
            transition(record, WorkerEvent::Accepted)
        }
        Some("response")
            if value.get("command").and_then(Value::as_str) == Some("prompt")
                && value.get("success").and_then(Value::as_bool) == Some(false) =>
        {
            record.state = RunState::Failed;
            record.status_detail = value
                .get("error")
                .and_then(Value::as_str)
                .map(str::to_string)
                .or_else(|| Some("Pi rejected the prompt".into()));
        }
        Some("agent_start") => transition(record, WorkerEvent::AgentStarted),
        Some("turn_start") => record.iteration = record.iteration.saturating_add(1),
        Some("agent_end") => transition(record, WorkerEvent::AgentEnded),
        Some("agent_settled") if value.get("aborted").and_then(Value::as_bool) == Some(true) => {
            transition(record, WorkerEvent::Aborted)
        }
        Some("agent_settled") => transition(record, WorkerEvent::AgentSettled),
        _ => {}
    }
}

fn emit_status(
    events: &mpsc::Sender<StreamEvent>,
    artifacts: &RunArtifacts,
    record: &RunRecord,
) -> io::Result<()> {
    append_worker_event(artifacts, "status", record)?;
    let _ = events.send(StreamEvent::Status(record.clone()));
    Ok(())
}

#[derive(Serialize)]
struct LedgerEvent<'a, T: Serialize> {
    timestamp_ms: u64,
    kind: &'a str,
    data: &'a T,
}

fn append_worker_event<T: Serialize>(
    artifacts: &RunArtifacts,
    kind: &str,
    data: &T,
) -> io::Result<()> {
    let mut file = append_file(&artifacts.events)?;
    serde_json::to_writer(
        &mut file,
        &LedgerEvent {
            timestamp_ms: unix_time_ms(),
            kind,
            data,
        },
    )
    .map_err(invalid_data)?;
    file.write_all(b"\n")?;
    file.flush()
}

fn redact_stderr(line: &str) -> String {
    const SECRET_MARKERS: [&str; 6] = [
        "api_key",
        "api-key",
        "authorization",
        "access_token",
        "refresh_token",
        "bearer ",
    ];
    let lower = line.to_ascii_lowercase();
    if SECRET_MARKERS.iter().any(|marker| lower.contains(marker)) {
        "[redacted diagnostic containing credential-like data]".into()
    } else {
        line.to_string()
    }
}

fn append_file(path: &Path) -> io::Result<BufWriter<File>> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map(BufWriter::new)
}

fn missing_pipe(name: &str) -> io::Error {
    io::Error::other(format!("Pi {name} pipe was not created"))
}

fn system_time_ms(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(u64::MAX as u128) as u64
}

fn unix_time_ms() -> u64 {
    system_time_ms(SystemTime::now())
}

#[cfg(windows)]
fn terminate_process_tree(child: &mut Child) -> io::Result<()> {
    use std::os::windows::process::CommandExt;

    let status = Command::new("taskkill")
        .args(["/PID", &child.id().to_string(), "/T", "/F"])
        .creation_flags(0x08000000)
        .status()?;
    if status.success() || child.try_wait()?.is_some() {
        Ok(())
    } else {
        child.kill()
    }
}

#[cfg(not(windows))]
fn terminate_process_tree(child: &mut Child) -> io::Result<()> {
    child.kill()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEMP: AtomicU64 = AtomicU64::new(1);

    fn temp_directory(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "aarvak-worker-{name}-{}-{}",
            std::process::id(),
            NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn requests_are_jsonl_compatible() {
        assert_eq!(prompt_request("p1", "hello")["type"], "prompt");
        assert_eq!(abort_request("a1")["type"], "abort");
    }

    #[test]
    fn limits_are_enforced_before_dispatch() {
        let mut run = RunRecord::queued("r1", "w1", None, 0, None);
        run.iteration = MAX_ITERATIONS;
        run.review_cycles = MAX_REVIEW_CYCLES;
        assert!(!can_continue(&run));
        transition(&mut run, WorkerEvent::Aborted);
        assert_eq!(run.state, RunState::Cancelled);
    }

    #[test]
    fn workspace_rejects_escape_and_accepts_children() {
        let root = temp_directory("workspace");
        fs::write(root.join("inside.txt"), "ok").unwrap();
        let workspace = TrustedWorkspace::new(&root).unwrap();
        assert_eq!(
            workspace.resolve_existing("inside.txt").unwrap(),
            fs::canonicalize(root.join("inside.txt")).unwrap()
        );
        assert_eq!(
            workspace
                .resolve_existing("../outside.txt")
                .unwrap_err()
                .kind(),
            io::ErrorKind::PermissionDenied
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn run_store_persists_and_recovers_active_runs() {
        let root = temp_directory("store");
        let store = RunStore::new(&root).unwrap();
        let mut record = RunRecord::queued("run_1", "workspace", None, 12, None);
        record.state = RunState::Running;
        store.initialize(&mut record).unwrap();
        assert_eq!(store.load("run_1").unwrap().state, RunState::Running);
        assert_eq!(store.mark_stale_runs_interrupted().unwrap(), ["run_1"]);
        assert_eq!(store.load("run_1").unwrap().state, RunState::Interrupted);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn admission_rejects_fourth_active_run_and_depth_two() {
        let root = temp_directory("admission");
        let run_root = root.join("runs");
        let workspace_root = root.join("workspace");
        fs::create_dir_all(&workspace_root).unwrap();
        let store = RunStore::new(&run_root).unwrap();
        for index in 0..MAX_CONCURRENT_RUNS {
            let mut record =
                RunRecord::queued(format!("active_{index}"), "workspace", None, 0, None);
            record.state = RunState::Running;
            store.initialize(&mut record).unwrap();
        }
        let supervisor = PiSupervisor::new(store.clone());
        let request = PiRunRequest::new(
            "fourth",
            "workspace",
            TrustedWorkspace::new(&workspace_root).unwrap(),
            "pi",
            "hello",
        );
        assert_eq!(
            supervisor.start(request).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );

        for record in store.list().unwrap() {
            let mut completed = record;
            completed.state = RunState::Completed;
            store.persist(&completed).unwrap();
        }
        let mut request = PiRunRequest::new(
            "too_deep",
            "workspace",
            TrustedWorkspace::new(&workspace_root).unwrap(),
            "pi",
            "hello",
        );
        request.parent_run_id = Some("parent".into());
        request.delegation_depth = MAX_DELEGATION_DEPTH + 1;
        assert_eq!(
            supervisor.start(request).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn persisted_stderr_is_redacted() {
        let root = temp_directory("stderr");
        let artifacts = RunArtifacts::new(root.clone());
        let line = redact_stderr("Authorization: Bearer secret");
        {
            let mut log = append_file(&artifacts.stderr).unwrap();
            writeln!(log, "{line}").unwrap();
            log.flush().unwrap();
        }
        let persisted = fs::read_to_string(&artifacts.stderr).unwrap();
        assert!(persisted.contains("[redacted diagnostic"));
        assert!(!persisted.contains("secret"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rpc_events_update_state_and_iterations() {
        let mut record = RunRecord::queued("run", "workspace", None, 0, None);
        apply_rpc_record(&mut record, &json!({"type": "agent_start"}));
        apply_rpc_record(&mut record, &json!({"type": "turn_start"}));
        apply_rpc_record(
            &mut record,
            &json!({"type": "agent_settled", "aborted": false}),
        );
        assert_eq!(record.iteration, 1);
        assert_eq!(record.state, RunState::Completed);
    }

    #[test]
    fn credential_like_stderr_is_redacted_in_ledger() {
        assert_eq!(
            redact_stderr("Authorization: Bearer secret"),
            "[redacted diagnostic containing credential-like data]"
        );
        assert_eq!(redact_stderr("ordinary diagnostic"), "ordinary diagnostic");
    }

    #[test]
    fn goals_and_dependent_tasks_persist_and_block_completion() {
        let root = temp_directory("goals");
        let store = GoalTaskStore::new(&root).unwrap();
        let goal = GoalRecord::new(
            "goal_1",
            "workspace",
            "Prove P2",
            vec!["All tests pass".into()],
            1,
        );
        store.create_goal(goal).unwrap();
        let first = TaskRecord::new(
            "task_1",
            "goal_1",
            "First",
            "First task",
            Vec::new(),
            1,
            aarvak_core::TaskAssignee::Bernard,
            2,
        );
        store.create_task(first).unwrap();
        let second = TaskRecord::new(
            "task_2",
            "goal_1",
            "Second",
            "Depends on first",
            vec!["task_1".into()],
            2,
            aarvak_core::TaskAssignee::Worker,
            3,
        );
        store.create_task(second).unwrap();

        assert_eq!(
            store
                .set_task_state("task_2", TaskState::Running, 4)
                .unwrap_err()
                .kind(),
            io::ErrorKind::WouldBlock
        );
        assert!(store
            .set_task_state("task_1", TaskState::Completed, 5)
            .is_err());
        store
            .add_task_evidence(
                "task_1",
                EvidenceReference {
                    kind: "test".into(),
                    reference: "artifact://first".into(),
                    recorded_at_ms: 5,
                },
                5,
            )
            .unwrap();
        store
            .set_task_state("task_1", TaskState::Completed, 6)
            .unwrap();
        store
            .set_task_state("task_2", TaskState::Running, 7)
            .unwrap();
        store
            .add_task_evidence(
                "task_2",
                EvidenceReference {
                    kind: "test".into(),
                    reference: "artifact://second".into(),
                    recorded_at_ms: 8,
                },
                8,
            )
            .unwrap();
        store
            .set_task_state("task_2", TaskState::Completed, 9)
            .unwrap();
        assert!(store
            .set_goal_state("goal_1", GoalState::Completed, 10)
            .is_err());
        store
            .add_goal_evidence(
                "goal_1",
                EvidenceReference {
                    kind: "acceptance".into(),
                    reference: "artifact://goal".into(),
                    recorded_at_ms: 10,
                },
                10,
            )
            .unwrap();
        store
            .set_goal_state("goal_1", GoalState::Completed, 11)
            .unwrap();

        let reopened = GoalTaskStore::new(&root).unwrap();
        assert_eq!(
            reopened.load_goal("goal_1").unwrap().state,
            GoalState::Completed
        );
        assert_eq!(reopened.list_tasks("goal_1").unwrap().len(), 2);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn schedules_deduplicate_ticks_and_skip_stale_occurrences() {
        let root = temp_directory("schedules");
        let store = AutomationStore::new(&root).unwrap();
        store
            .create_schedule(ScheduleRecord {
                id: "daily_1".into(),
                workspace_id: "workspace".into(),
                prompt: "Summarise tasks".into(),
                timezone: "Asia/Colombo".into(),
                recurrence: ScheduleRecurrence::Daily,
                next_due_utc_ms: 1_000,
                enabled: true,
                model: None,
                last_outcome: None,
                last_run_id: None,
                created_at_ms: 1,
                updated_at_ms: 1,
                version: 1,
            })
            .unwrap();
        assert_eq!(store.claim_due(1_000, 10_000).unwrap().len(), 1);
        assert!(store.claim_due(1_000, 10_000).unwrap().is_empty());
        let advanced = store.load_schedule("daily_1").unwrap();
        assert_eq!(advanced.next_due_utc_ms, 1_000 + 24 * 60 * 60 * 1000);

        store
            .create_schedule(ScheduleRecord {
                id: "stale_1".into(),
                workspace_id: "workspace".into(),
                prompt: "Check status".into(),
                timezone: "Asia/Colombo".into(),
                recurrence: ScheduleRecurrence::Once,
                next_due_utc_ms: 1,
                enabled: true,
                model: None,
                last_outcome: None,
                last_run_id: None,
                created_at_ms: 1,
                updated_at_ms: 1,
                version: 1,
            })
            .unwrap();
        let stale = store.claim_due(20_000, 10_000).unwrap();
        assert_eq!(stale[0].state, OccurrenceState::Missed);
        assert!(!store.load_schedule("stale_1").unwrap().enabled);
        assert_eq!(store.list_occurrences(Some("stale_1")).unwrap().len(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn recurrence_preserves_local_time_and_applies_weekday() {
        let daily_due = Utc
            .with_ymd_and_hms(2026, 3, 7, 14, 0, 0)
            .single()
            .unwrap()
            .timestamp_millis() as u64;
        let next =
            next_due_utc_ms_in_timezone(&ScheduleRecurrence::Daily, daily_due, "America/New_York")
                .unwrap();
        let next_local = DateTime::<Utc>::from_timestamp_millis(next as i64)
            .unwrap()
            .with_timezone(&"America/New_York".parse::<Tz>().unwrap());
        assert_eq!((next_local.hour(), next_local.minute()), (9, 0));
        assert_eq!(next_local.date_naive().to_string(), "2026-03-08");

        let weekly = next_due_utc_ms_in_timezone(
            &ScheduleRecurrence::Weekly { weekday: 1 },
            daily_due,
            "Asia/Colombo",
        )
        .unwrap();
        let weekly_local = DateTime::<Utc>::from_timestamp_millis(weekly as i64)
            .unwrap()
            .with_timezone(&"Asia/Colombo".parse::<Tz>().unwrap());
        assert_eq!(weekly_local.weekday().number_from_monday(), 1);
    }

    #[test]
    fn manual_run_does_not_advance_schedule_and_expired_claim_reclaims() {
        let root = temp_directory("run-now");
        let store = AutomationStore::new(&root).unwrap();
        store
            .create_schedule(ScheduleRecord {
                id: "daily_1".into(),
                workspace_id: "workspace".into(),
                prompt: "Summarise tasks".into(),
                timezone: "Asia/Colombo".into(),
                recurrence: ScheduleRecurrence::Daily,
                next_due_utc_ms: 100_000,
                enabled: true,
                model: None,
                last_outcome: None,
                last_run_id: None,
                created_at_ms: 1,
                updated_at_ms: 1,
                version: 1,
            })
            .unwrap();
        let manual = store.create_run_now("daily_1", 10).unwrap();
        assert!(manual.manual);
        assert_eq!(
            store.load_schedule("daily_1").unwrap().next_due_utc_ms,
            100_000
        );
        let reclaimed = store.reclaim_expired(70_000, 60_000).unwrap();
        assert_eq!(reclaimed.len(), 1);
        assert_eq!(reclaimed[0].attempt, 2);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn competing_claims_yield_one_occurrence_without_error() {
        let root = temp_directory("competing-tick");
        let store = AutomationStore::new(&root).unwrap();
        store
            .create_schedule(ScheduleRecord {
                id: "once_1".into(),
                workspace_id: "workspace".into(),
                prompt: "Check status".into(),
                timezone: "Asia/Colombo".into(),
                recurrence: ScheduleRecurrence::Once,
                next_due_utc_ms: 1_000,
                enabled: true,
                model: None,
                last_outcome: None,
                last_run_id: None,
                created_at_ms: 1,
                updated_at_ms: 1,
                version: 1,
            })
            .unwrap();
        let first = store.clone();
        let second = store.clone();
        let a = thread::spawn(move || first.claim_due(1_000, 10_000).unwrap().len());
        let b = thread::spawn(move || second.claim_due(1_000, 10_000).unwrap().len());
        assert_eq!(a.join().unwrap() + b.join().unwrap(), 1);
        assert_eq!(store.list_occurrences(Some("once_1")).unwrap().len(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn revoked_or_mismatched_approvals_cannot_be_consumed() {
        let root = temp_directory("approvals");
        let store = ApprovalStore::new(&root).unwrap();
        store
            .create(ApprovalRecord {
                id: "approval_1".into(),
                action: "push branch".into(),
                action_hash: "hash-a".into(),
                scope: "repo-a".into(),
                actor: "owner".into(),
                nonce: "nonce-a".into(),
                state: ApprovalState::Pending,
                created_at_ms: 1,
                expires_at_ms: 100,
                updated_at_ms: 1,
            })
            .unwrap();
        store
            .decide("approval_1", ApprovalState::Approved, 2)
            .unwrap();
        assert!(store
            .consume("approval_1", "wrong", "repo-a", "nonce-a", 3)
            .is_err());
        store
            .decide("approval_1", ApprovalState::Revoked, 4)
            .unwrap();
        assert!(store
            .consume("approval_1", "hash-a", "repo-a", "nonce-a", 5)
            .is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cancelled_tasks_do_not_reactivate() {
        let root = temp_directory("task-cancel");
        let store = GoalTaskStore::new(&root).unwrap();
        store
            .create_goal(GoalRecord::new(
                "goal_1",
                "workspace",
                "Cancel test",
                vec!["Cancelled stays cancelled".into()],
                1,
            ))
            .unwrap();
        store
            .create_task(TaskRecord::new(
                "task_1",
                "goal_1",
                "Task",
                "Task",
                Vec::new(),
                1,
                aarvak_core::TaskAssignee::Owner,
                2,
            ))
            .unwrap();
        store
            .set_task_state("task_1", TaskState::Cancelled, 3)
            .unwrap();
        assert!(store.set_task_state("task_1", TaskState::Ready, 4).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
