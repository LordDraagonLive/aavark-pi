//! AARVAK-owned application contracts. Runtime/UI integrations must depend on
//! these stable data contracts rather than GPUI widgets or Warp code.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Workspace {
    pub id: String,
    pub root: String,
    pub branch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RunState {
    Queued,
    Starting,
    Running,
    Waiting,
    Completed,
    Failed,
    Cancelled,
    TimedOut,
    Interrupted,
}

impl RunState {
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Failed | Self::Cancelled | Self::TimedOut | Self::Interrupted
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArtifactReference {
    pub kind: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RunRecord {
    pub id: String,
    pub workspace_id: String,
    pub state: RunState,
    pub model: Option<String>,
    #[serde(default)]
    pub parent_run_id: Option<String>,
    #[serde(default)]
    pub delegation_depth: u8,
    pub iteration: u32,
    pub review_cycles: u32,
    #[serde(default)]
    pub created_at_ms: u64,
    #[serde(default)]
    pub updated_at_ms: u64,
    #[serde(default)]
    pub started_at_ms: Option<u64>,
    #[serde(default)]
    pub ended_at_ms: Option<u64>,
    #[serde(default)]
    pub last_heartbeat_ms: Option<u64>,
    #[serde(default)]
    pub deadline_ms: Option<u64>,
    #[serde(default)]
    pub process_id: Option<u32>,
    #[serde(default)]
    pub exit_code: Option<i32>,
    #[serde(default)]
    pub status_detail: Option<String>,
    #[serde(default)]
    pub artifacts: Vec<ArtifactReference>,
}

impl RunRecord {
    pub fn queued(
        id: impl Into<String>,
        workspace_id: impl Into<String>,
        model: Option<String>,
        now_ms: u64,
        deadline_ms: Option<u64>,
    ) -> Self {
        Self {
            id: id.into(),
            workspace_id: workspace_id.into(),
            state: RunState::Queued,
            model,
            parent_run_id: None,
            delegation_depth: 0,
            iteration: 0,
            review_cycles: 0,
            created_at_ms: now_ms,
            updated_at_ms: now_ms,
            started_at_ms: None,
            ended_at_ms: None,
            last_heartbeat_ms: None,
            deadline_ms,
            process_id: None,
            exit_code: None,
            status_detail: None,
            artifacts: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum GoalState {
    Proposed,
    Ready,
    Running,
    Blocked,
    Paused,
    Verifying,
    Completed,
    Failed,
    Cancelled,
}

impl GoalState {
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TaskState {
    Proposed,
    Ready,
    Running,
    Waiting,
    Blocked,
    Paused,
    Verifying,
    Completed,
    Failed,
    Cancelled,
}

impl TaskState {
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TaskAssignee {
    Owner,
    Bernard,
    Worker,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EvidenceReference {
    pub kind: String,
    pub reference: String,
    pub recorded_at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GoalRecord {
    pub id: String,
    pub workspace_id: String,
    pub objective: String,
    pub acceptance_criteria: Vec<String>,
    pub state: GoalState,
    #[serde(default)]
    pub task_ids: Vec<String>,
    #[serde(default)]
    pub run_ids: Vec<String>,
    #[serde(default)]
    pub evidence: Vec<EvidenceReference>,
    #[serde(default)]
    pub blocker: Option<String>,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
    #[serde(default)]
    pub completed_at_ms: Option<u64>,
}

impl GoalRecord {
    pub fn new(
        id: impl Into<String>,
        workspace_id: impl Into<String>,
        objective: impl Into<String>,
        acceptance_criteria: Vec<String>,
        now_ms: u64,
    ) -> Self {
        Self {
            id: id.into(),
            workspace_id: workspace_id.into(),
            objective: objective.into(),
            acceptance_criteria,
            state: GoalState::Proposed,
            task_ids: Vec::new(),
            run_ids: Vec::new(),
            evidence: Vec::new(),
            blocker: None,
            created_at_ms: now_ms,
            updated_at_ms: now_ms,
            completed_at_ms: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TaskRecord {
    pub id: String,
    pub goal_id: String,
    pub title: String,
    pub description: String,
    pub state: TaskState,
    #[serde(default)]
    pub dependencies: Vec<String>,
    pub priority: u8,
    pub assignee: TaskAssignee,
    #[serde(default)]
    pub due_at_ms: Option<u64>,
    #[serde(default)]
    pub evidence: Vec<EvidenceReference>,
    #[serde(default)]
    pub blocker: Option<String>,
    #[serde(default)]
    pub run_ids: Vec<String>,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
    #[serde(default)]
    pub completed_at_ms: Option<u64>,
    #[serde(default = "initial_version")]
    pub version: u64,
}

fn initial_version() -> u64 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ScheduleRecurrence {
    Once,
    Daily,
    Weekly { weekday: u8 },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScheduleRecord {
    pub id: String,
    pub workspace_id: String,
    pub prompt: String,
    pub timezone: String,
    pub recurrence: ScheduleRecurrence,
    pub next_due_utc_ms: u64,
    pub enabled: bool,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub last_outcome: Option<String>,
    #[serde(default)]
    pub last_run_id: Option<String>,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
    #[serde(default = "initial_version")]
    pub version: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum OccurrenceState {
    Claimed,
    Dispatched,
    Completed,
    Failed,
    Cancelled,
    Uncertain,
    Missed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OccurrenceRecord {
    pub schedule_id: String,
    pub due_utc_ms: u64,
    pub state: OccurrenceState,
    #[serde(default)]
    pub run_id: Option<String>,
    pub claimed_at_ms: u64,
    #[serde(default)]
    pub lease_expires_at_ms: Option<u64>,
    #[serde(default)]
    pub claim_token: Option<String>,
    #[serde(default)]
    pub manual: bool,
    #[serde(default)]
    pub attempt: u32,
    #[serde(default)]
    pub outcome: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ApprovalState {
    Pending,
    Approved,
    Denied,
    Revoked,
    Consumed,
    Expired,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApprovalRecord {
    pub id: String,
    pub action: String,
    pub action_hash: String,
    pub scope: String,
    pub actor: String,
    pub nonce: String,
    pub state: ApprovalState,
    pub created_at_ms: u64,
    pub expires_at_ms: u64,
    pub updated_at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResearchSource {
    pub id: String,
    pub query: String,
    pub title: String,
    pub url: String,
    pub retrieved_at_ms: u64,
    pub fetch_status: String,
    #[serde(default)]
    pub excerpt: Option<String>,
    #[serde(default)]
    pub artifact: Option<ArtifactReference>,
}

impl TaskRecord {
    pub fn new(
        id: impl Into<String>,
        goal_id: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
        dependencies: Vec<String>,
        priority: u8,
        assignee: TaskAssignee,
        now_ms: u64,
    ) -> Self {
        Self {
            id: id.into(),
            goal_id: goal_id.into(),
            title: title.into(),
            description: description.into(),
            state: TaskState::Proposed,
            dependencies,
            priority,
            assignee,
            due_at_ms: None,
            evidence: Vec::new(),
            blocker: None,
            run_ids: Vec::new(),
            created_at_ms: now_ms,
            updated_at_ms: now_ms,
            completed_at_ms: None,
            version: 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_record_starts_queued_with_zero_counters() {
        let record = RunRecord::queued("run-1", "workspace-1", None, 10, Some(20));
        assert_eq!(record.state, RunState::Queued);
        assert_eq!(record.iteration, 0);
        assert_eq!(record.review_cycles, 0);
        assert_eq!(record.delegation_depth, 0);
        assert_eq!(record.created_at_ms, 10);
        assert_eq!(record.deadline_ms, Some(20));
    }

    #[test]
    fn terminal_state_detection_is_explicit() {
        assert!(RunState::TimedOut.is_terminal());
        assert!(RunState::Interrupted.is_terminal());
        assert!(!RunState::Waiting.is_terminal());
        assert!(GoalState::Cancelled.is_terminal());
        assert!(TaskState::Completed.is_terminal());
    }

    #[test]
    fn goal_and_task_records_start_proposed() {
        let goal = GoalRecord::new(
            "goal-1",
            "workspace",
            "Ship P2",
            vec!["Tests pass".into()],
            10,
        );
        let task = TaskRecord::new(
            "task-1",
            &goal.id,
            "Implement",
            "Implement worker",
            Vec::new(),
            1,
            TaskAssignee::Bernard,
            11,
        );
        assert_eq!(goal.state, GoalState::Proposed);
        assert_eq!(task.state, TaskState::Proposed);
        assert_eq!(task.version, 1);
    }

    #[test]
    fn schedule_and_approval_contracts_are_versioned() {
        let schedule = ScheduleRecord {
            id: "schedule-1".into(),
            workspace_id: "workspace".into(),
            prompt: "Summarise tasks".into(),
            timezone: "Asia/Colombo".into(),
            recurrence: ScheduleRecurrence::Daily,
            next_due_utc_ms: 100,
            enabled: true,
            model: None,
            last_outcome: None,
            last_run_id: None,
            created_at_ms: 1,
            updated_at_ms: 1,
            version: 1,
        };
        assert_eq!(schedule.version, 1);
        assert_eq!(ApprovalState::Revoked, ApprovalState::Revoked);
    }
}
