# P3/P6 MVP Progress Evidence

**Branch:** `feature/mvp-worker`  
**Scope:** M02, M07, M10, M11, Q08/Q12 follow-up  
**Status:** PARTIAL — initial occurrence-to-run dispatch and UI history are implemented; robust recovery, native package smoke, GitHub Actions execution and owner-approved release remain NOT RUN.

## Implemented

- Added and loaded the versioned Bernard profile for local, remote and detached worker Pi sessions.
- Repaired GPUI compile, formatting and interface-scale failures in the owner-facing Work, Automations and Research panels.
- Added durable schedule and occurrence contracts with one-time, daily and weekly record types.
- Added due claiming, duplicate occurrence prevention, stale occurrence skipping and automatic disablement of completed one-time schedules.
- Implemented initial occurrence-to-run dispatch through the same detached AARVAK worker entry point used by background runs.
- Persisted occurrence → run linkage, dispatch failures and owner-visible occurrence history.
- Added reconciliation when AARVAK reloads schedule history: terminal run states are copied to occurrences as Completed, Failed, Cancelled or Uncertain.
- Added native Automations controls for schedule creation, enable/disable, dispatch and history inspection.
- Added a native Research query view that prepares a bounded, citation-oriented request in the active Bernard session without silently choosing or installing a provider.
- Preserved one internal scheduler/store; Pi Loops is not installed or running as a competing dispatcher.
- Added compact PR validation for Windows/Linux, desktop tests, formatting and Windows/Linux candidate packages.
- Changed official release authority from every master push to a tag that points exactly at current `origin/master`, plus a protected `production-release` environment.
- Added Windows/Linux release packages, version checks, checksums and refusal to overwrite an existing release.
- Aligned desktop/core/worker metadata to `0.1.0` and repaired Pi/Pi GPUI provenance.
- Disabled automatic installation until AARVAK-owned signing exists; manual GitHub Release downloads remain the V0.1.0 update path.
- Replaced silent AARVAK state-load defaults with visible errors in owner-facing views.

## Verification results

| Command | Result |
|---|---|
| `cargo test --workspace --locked` | PASSED — 19 total: 4 `aarvak-core` + 15 `aarvak-worker` |
| `cargo test --manifest-path pi-gpui/Cargo.toml --workspace --locked` | PASSED — 262 total: 253 desktop + 9 host; 2 desktop tests intentionally ignored |
| `cargo fmt --check --all` | PASSED |
| `cargo fmt --manifest-path pi-gpui/Cargo.toml --check --all` | PASSED |
| `git diff --check` | PASSED — line-ending conversion warnings only |

The desktop suite still reports non-failing warnings for deprecated `try_next`, an unnecessary test `mut`, an unused host dependency and future incompatibility in `proc-macro-error2`.

## Scheduler limitations

Initial dispatch and terminal-state reconciliation are implemented, but M07/Q08 remain PARTIAL:

- Scheduled worker companions now receive the occurrence identity and persist the final Completed/Failed/Cancelled/Uncertain state immediately when the run exits. Refresh/startup reconciliation remains as a fallback.
- A cross-process scheduler lock, stale-lock recovery, claim leases, expired-claim reclaim, competing-tick handling and occurrence rollback on schedule-save failure are implemented.
- The JSON store cannot provide a filesystem-level atomic transaction across two independent files. The scheduler lock serializes AARVAK writers and rollback repairs pre-dispatch failures; a future SQLite/Pi Loops migration remains the path to stronger transactional guarantees if integrated testing demonstrates the need.
- Daily and weekly recurrence now preserve local wall-clock time through IANA timezone rules. The current proposed DST policy advances nonexistent local times to the next valid local minute and chooses the earlier instant for ambiguous times; this policy still requires explicit owner/product approval.
- Weekly weekday is applied and validated as Monday=1 through Sunday=7.
- Independent Run now occurrences preserve the recurring schedule's next due time.
- Deterministic preview is implemented and shown in the Automations UI as local date/time with timezone abbreviation.
- Store-level scheduler tests are present, but M07 is not complete until a controlled fake-Pi integration test covers schedule creation, claim, detached launch, Pi RPC, terminal run persistence, occurrence reconciliation and forced-interruption recovery on Windows/Linux.
- The scheduler lock is age-reclaimed after 120 seconds. It does not yet verify PID/process-start/host identity or heartbeat, so a valid long operation could theoretically have its lock stolen; owner-liveness verification is required before treating locking as fully hardened.
- More packaged Windows/Linux detached-process and forced-crash tests are still required on CI/target machines.

## Research limitation

The Research panel is owner-accessible orchestration, not proof of a configured search stack. A synthetic built-in MCP server, approved search/fetch tool, output caps, offline denial and isolated browser screenshot acceptance still require integrated verification.

## Remaining release gates

- Add scheduler dispatch/reconciliation, crash-recovery and concurrent tick tests.
- Validate timezone/local recurrence, deterministic preview, independent Run now and lease recovery through integrated Windows/Linux worker tests.
- Add synthetic built-in MCP and cited search/fetch/browser acceptance evidence.
- Add native Git branch/upstream/ahead-behind status and approved mutation flows.
- Connect ApprovalStore to real consequential actions.
- Harden cancellation against PID reuse and Unix child-process survival.
- Implement central offline/network enforcement.
- Run workflows in GitHub and verify Windows/Linux candidate packages.
- Perform clean-machine install, packaged-app smoke, state-preserving update and rollback tests.
- Run the end-to-end self-development acceptance scenario.
