//! Local worker boundary placeholder. Process supervision and RPC integration
//! will be added only after pinned Pi/Pi GPUI compatibility is recorded.

use aarvak_core::{RunRecord, RunState};

pub fn queue_run(id: impl Into<String>, workspace_id: impl Into<String>) -> RunRecord {
    RunRecord {
        id: id.into(),
        workspace_id: workspace_id.into(),
        state: RunState::Queued,
        model: None,
        iteration: 0,
        review_cycles: 0,
    }
}
