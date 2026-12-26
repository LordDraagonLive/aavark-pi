//! Bounded local Pi RPC worker primitives.
//!
//! This crate deliberately does not grant authority. The caller owns workspace
//! and provider policy; this module only frames JSONL requests and tracks the
//! worker lifecycle.

use aarvak_core::{RunRecord, RunState};
use serde_json::{Value, json};

pub const MAX_ITERATIONS: u32 = 20;
pub const MAX_REVIEW_CYCLES: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerEvent {
    Accepted,
    AgentStarted,
    AgentEnded,
    AgentSettled,
    Aborted,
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
        WorkerEvent::Accepted => RunState::Running,
        WorkerEvent::AgentStarted => RunState::Running,
        WorkerEvent::AgentEnded => RunState::Waiting,
        WorkerEvent::AgentSettled => RunState::Completed,
        WorkerEvent::Aborted => RunState::Cancelled,
        WorkerEvent::ChildExited => RunState::Failed,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_are_jsonl_compatible() {
        assert_eq!(prompt_request("p1", "hello")["type"], "prompt");
        assert_eq!(abort_request("a1")["type"], "abort");
    }

    #[test]
    fn limits_are_enforced_before_dispatch() {
        let mut run = aarvak_core::RunRecord {
            id: "r1".into(), workspace_id: "w1".into(), state: RunState::Queued,
            model: None, iteration: MAX_ITERATIONS, review_cycles: MAX_REVIEW_CYCLES,
        };
        assert!(!can_continue(&run));
        transition(&mut run, WorkerEvent::Aborted);
        assert_eq!(run.state, RunState::Cancelled);
    }
}
