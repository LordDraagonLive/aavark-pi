# P2 Windows Acceptance Evidence

Status: PARTIAL PASS — native Runs/Goals/Tasks panels and owner approval/isolation work remain.

Date: 26 December 2026  
Platform: Windows x64  
Branch: `feature/mvp-worker`

## Build and unit verification

```text
cargo test --workspace --locked
13 passed; 0 failed

cargo check --manifest-path pi-gpui/Cargo.toml --locked
PASSED (two pre-existing deprecated `try_next` warnings)

cargo build --manifest-path pi-gpui/Cargo.toml --locked --offline
PASSED
```

## Real installed Pi RPC run

The built AARVAK executable ran its companion mode against the installed `pi.cmd` using RPC JSONL. The local Ollama model returned `P2_RPC_OK` and the durable record settled as:

```json
{
  "id": "real_rpc_ok",
  "state": "Completed",
  "iteration": 1,
  "exit_code": 0,
  "status_detail": null
}
```

Evidence is retained locally under ignored `target/p2-acceptance/runs2/real_rpc_ok/`.

## Detached/UI-close lifetime path

`aarvak.exe --worker start` launched a separate detached process and the initiating process exited immediately. The companion completed independently:

```json
{
  "id": "detached_survival",
  "state": "Completed",
  "iteration": 1,
  "exit_code": 0,
  "status_detail": null
}
```

This proves launcher-process closure does not own the worker lifetime. A native GPUI panel still needs to invoke and reconnect to this path before full UI acceptance.

## Deadline cancellation and descendant cleanup

A Pi run was instructed to launch a long-running PowerShell command that launched another PowerShell descendant. A 12-second deadline triggered RPC abort followed by Windows `taskkill /T /F`:

```text
SUCCESS: The process with PID 13016 (child process of PID 14376) has been terminated.
SUCCESS: The process with PID 21948 (child process of PID 14376) has been terminated.
SUCCESS: The process with PID 14376 (child process of PID 18692) has been terminated.
```

Durable result:

```json
{
  "id": "deadline_cancel",
  "state": "TimedOut",
  "iteration": 1,
  "exit_code": 1,
  "status_detail": "deadline exceeded"
}
```

## Restart recovery

A persisted active run fixture was processed through `aarvak.exe --worker recover-runs`:

```json
{
  "id": "stale",
  "state": "Interrupted",
  "process_id": null,
  "status_detail": "worker restarted while run was active"
}
```

The ledger does not claim execution continued while the worker was absent.

## Admission limits

Three detached active runs were admitted. A fourth run was rejected:

```text
aarvak-worker: maximum of 3 concurrent runs reached
exit code: 1
```

A depth-two delegated run was rejected:

```text
aarvak-worker: delegation depth 2 exceeds the maximum of 1
exit code: 1
```

Unit tests also cover both admission rules deterministically.

## Durable goals and tasks

Unit tests create a goal with dependent tasks, prove the dependent task is blocked, require evidence before task and goal completion, reopen the store, and verify persisted completed state. Cancelled tasks cannot be automatically reactivated.

## Remaining before P2 PASSED

- Add native GPUI Runs, Goals, and Tasks panels over the implemented companion/store adapters.
- Exercise detached launch, reconnect, and cancellation through those panels.
- Add owner approval records and stronger unattended Windows isolation policy.
- Obtain owner review through the P2 pull request.

Linux validation remains deferred by owner request.
