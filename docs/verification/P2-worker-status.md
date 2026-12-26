# P2 Worker Status

Status: IN PROGRESS — NOT YET P2 ACCEPTED

## Implemented

- AARVAK-owned worker crate with Pi RPC JSONL request framing.
- Windows-first installed-Pi discovery and `pi --mode rpc` process spawning.
- Continuous, independent stdout JSONL and stderr readers so neither pipe can stall the child.
- Explicit lifecycle handling for prompt acceptance, agent start/end/settled, cancellation, timeout, process exit, and restart interruption.
- Cooperative RPC abort followed by Windows process-tree termination after a bounded grace period.
- Durable per-run records with stable run ID, PID, timestamps, deadlines, heartbeats, status detail, exit code, counters, and artifact references.
- Per-run `stdout.jsonl`, redacted `stderr.log`, and `events.jsonl` artifacts. Credential-like diagnostics are redacted before any worker-owned persistence or UI event delivery.
- Recovery pass that marks formerly active runs interrupted rather than claiming continued execution after worker restart.
- Canonical trusted-workspace checks, parent-traversal rejection, scoped session paths, and conservative default disabling of project resources.
- Environment-variable allowlisting for supervised child processes.
- Central admission limits: 3 concurrent active runs and delegation depth 1.
- Central continuation limits: 20 iterations and 2 review cycles.
- Durable goals and dependent tasks with lifecycle states, evidence references, restart persistence, dependency blocking, terminal-state protection, and evidence-gated completion.
- A non-GPUI companion mode in the installed AARVAK executable (`--worker`) for detached run launch and durable run/goal/task listing. The detached Windows process is not owned by the GPUI window lifetime.
- Unit tests for request framing, admission/continuation limits, event transitions, durable recovery, workspace boundaries, diagnostic redaction, dependent tasks, restart persistence, and completion blocking.

## Remaining P2 work

- Add the native Runs/Goals/Tasks panels over the companion adapters; the companion CLI and detached launch path now exist, but the owner-facing GPUI panels are not complete.
- Prove UI-close survival and reconnection against a real detached run.
- Prove cancellation against a real long-running Pi tool invocation and record Windows process-descendant cleanup evidence.
- Add owner approval records and stronger unattended OS isolation policy.
- Windows acceptance evidence for a real Pi RPC run, detached launcher survival, deadline cancellation plus descendant cleanup, restart recovery, fourth-run rejection, and delegation-depth rejection is recorded in [`P2-windows-acceptance.md`](P2-windows-acceptance.md).
- Commit and push the implementation and open the owner-reviewed P2 PR.

P2 must not be marked PASSED until the integrated desktop/companion lifecycle and Windows acceptance tests are complete.

Linux validation is deferred by owner request. Windows remains the primary acceptance platform for this phase.
