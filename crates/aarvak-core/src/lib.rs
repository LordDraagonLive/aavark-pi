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
    Running,
    Waiting,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RunRecord {
    pub id: String,
    pub workspace_id: String,
    pub state: RunState,
    pub model: Option<String>,
    pub iteration: u32,
    pub review_cycles: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_record_starts_queued_with_zero_counters() {
        let record = RunRecord {
            id: "run-1".into(),
            workspace_id: "workspace-1".into(),
            state: RunState::Queued,
            model: None,
            iteration: 0,
            review_cycles: 0,
        };
        assert_eq!(record.state, RunState::Queued);
        assert_eq!(record.iteration, 0);
        assert_eq!(record.review_cycles, 0);
    }
}
