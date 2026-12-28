# Q01 / E00 Repository Assessment and MVP Gap Analysis

**Assessment date:** 26 December 2026  
**Repository:** `C:/Projects/Aarvak-Pi`  
**Branch / HEAD:** `feature/mvp-worker` / `ba812afa9a42736d9bcd451f700e365b6f93631a`  
**Assessment status:** HISTORICAL POINT-IN-TIME ASSESSMENT. The inventory and command results below describe the repository on 26 December 2026 and must not be used as current completion evidence. Current implementation and test evidence is tracked in `P3-automations-release-progress.md` and later acceptance records.

> **Current-status note:** Since this assessment, desktop/core/worker metadata was aligned to `0.1.0`; the Bernard profile and owner-facing Work, Automations and Research workflows were added; schedule-to-worker dispatch, timezone recurrence, Run now, occurrence history and terminal reconciliation were implemented; PR/release workflow definitions were expanded; and unsigned automatic installation was disabled. Approval enforcement, native Git management, enforced offline/network policy, research/MCP/browser proof, hardened cancellation/lock ownership, packaged platform verification, update/rollback and end-to-end acceptance remain open.

## 1. Preservation and repository state

- Origin: `https://github.com/LordDraagonLive/aavark-pi.git`.
- Upstream reference: `pi-gpui-upstream=https://github.com/bytesbay/pi-gpui.git`.
- Default branch: `master`; active implementation branch: `feature/mvp-worker`.
- Open PR: `#12 P2: durable goals, tasks, and supervised Pi worker`, targeting `master`, merge state reported clean, no checks currently reported.
- Legacy migration reference exists locally: `legacy/warp-foundation-20261226`.
- Published GitHub releases exist: `v0.1.0-1` and `v0.1.0-2`.
- One worktree is registered: this checkout. No overlapping local worktree was found.
- The new enhancement specification is untracked. Six implementation files contain uncommitted changes created before this assessment. No changes were discarded or reset.
- A secret-free patch snapshot of the implementation changes was written to ignored local artifact `target/q01-preassessment-working.diff` before further assessment.

### Important preservation finding

The checked-in provenance records are incomplete: `docs/verification/P0-dependency-decision.md` and `pi-gpui/AARVAK_FORK.md` contain blank backslash placeholders. Git evidence shows the original import used upstream tag `v0.3.2` / commit `cc430da3afe5676114ec9415fa466f79e2a3eee5`, but this must be corrected in a documentation-only change rather than inferred forever from history.

## 2. Verified runtime and build inventory

| Item | Actual evidence | Assessment |
|---|---|---|
| Pi runtime | `@earendil-works/pi-coding-agent` 1.12.0; MIT; Node `>=22.19.0`; installed `pi --version` = 1.12.0 | Compatible primary runtime; retain |
| Node/npm | Node 26.15.0; npm 12.2.3 | Meets Pi minimum; release pin still needed |
| Rust/Cargo in shell | 1.100.1 | Development shell differs from pinned GPUI toolchain |
| Pi GPUI toolchain | `pi-gpui/rust-toolchain.toml` = Rust 1.90.0 | Retain pin; CI currently uses an inconsistent 1.86.0 |
| Pi GPUI application manifest | package `aarvak`, version 0.3.2, GPUI 0.2.2 | Historical finding; desktop metadata is now aligned to AARVAK `0.1.0` |
| AARVAK core/worker manifests | workspace version 0.1.0 | Historical mismatch is resolved; desktop/core/worker are aligned to `0.1.0` |
| Pi GPUI provenance | upstream tag v0.3.2, commit `cc430da3...`, MIT | Historical evidence found; checked-in ADR placeholders must be repaired |
| Built-in MCP | Pi 1.12.0 includes stdio + Streamable HTTP MCP, diagnostics, OAuth, exposure controls and process cleanup | Prefer built-in; no third-party MCP adapter now |
| Existing PTY | `pi-gpui/src/pty.rs` implements Unix PTY and Windows ConPTY for auth login | Reuse/adapt before adding terminal dependency |
| CI/release | only cleanup workflow and Windows release-on-master workflow | Missing PR build and Linux release; publication trigger is too broad |

### Historical baseline command results

These counts are retained only as assessment evidence and are superseded by current verification records.

- `cargo test --workspace --locked`: **PASSED**, 16 tests at the assessment point, 0 failed, including then-uncommitted schedule/approval additions.
- `cargo check --manifest-path pi-gpui/Cargo.toml --locked`: **FAILED** in the current uncommitted native-panel changes because two new `Div` values call unsupported `overflow_y_scroll`; two pre-existing deprecated `try_next` warnings also remain.
- `git diff --check`: **PASSED** apart from line-ending warnings.

The committed PR head previously had recorded Windows build and real Pi RPC evidence in `docs/verification/P2-windows-acceptance.md`; the current uncommitted changes are not yet integrated-build clean and must not be represented as complete.

## 3. Existing implementation by original MVP requirement

| Requirement | Actual paths | Status | Evidence and remaining gap |
|---|---|---:|---|
| M01 Pi GPUI migration | `pi-gpui/`, `docs/verification/P0-inventory.md`, legacy tag | PARTIAL | Migration and fork are present; archive/backup restore proof and accurate provenance docs remain incomplete. |
| M02 branding/Bernard | `pi-gpui/src/main.rs`, packaging scripts, isolated profile paths | PARTIAL | AARVAK name/package/profile works; no versioned Bernard canonical profile was found. Some upstream names/URLs and updater assumptions remain. |
| M03 Pi/models/providers | `pi-gpui/src/pi.rs`, `chat.rs`, `pi_auth.rs`, `setups.rs`, worker RPC | PARTIAL | Native model/provider UI, Pi Setups, auth PTY and real local RPC exist. Explicit offline-mode policy, account alias switching, effective identity and no-fallback acceptance remain. |
| M04 workspace/Git | `file_tree.rs`, `file_view.rs`, `diff.rs`, `hub.rs`, existing Pi tools | PARTIAL | Trusted workspace, file tree, exact current diff and local Git tools exist. Native branch/upstream status, stage/unstage/commit/fetch/pull/push and remote-write approval UI are missing. |
| M05 goals/tasks | `aarvak-core`, `aarvak-worker::GoalTaskStore`, worker CLI | PARTIAL | Durable records, dependencies, evidence gating and recovery tests exist. Native editing/lifecycle panels and pi-tl decision/integration are missing. |
| M06 worker/subagents | `aarvak-worker`, `pi-gpui/src/worker.rs`, P2 evidence | PARTIAL | Detached supervised Pi RPC, limits, redaction, cancellation/deadline and Windows evidence exist. GPUI reconnect/cancel path, subagent integration and enforceable unattended OS isolation remain. |
| M07 schedules | Historical baseline: draft `ScheduleRecord` / `AutomationStore` only | ADVANCED PARTIAL now | Dispatch, timezone recurrence/preview, Run now, enable/disable, occurrence history and terminal reconciliation are now implemented. Controlled fake-Pi dispatch/crash tests, process-aware locking and packaged Windows/Linux verification remain. |
| M08 skills/MCP/research | Pi plugins; Pi 1.12 built-in MCP; owner-facing Research query workflow | PARTIAL | Research is no longer a placeholder, but remains orchestration. No accepted synthetic MCP test, approved search/fetch execution, structured fetched-source proof, browser screenshot acceptance or enforced offline denial exists yet. |
| M09 build/test/review | worker artifacts, existing terminal tool output, Git diff | PARTIAL | Commands and output can be executed and worker artifacts persisted. Exact receipt contract, release-block gate and independent two-cycle review UI are incomplete. |
| M10 Actions/release | `.github/workflows/release.yml` | PARTIAL / unsafe for final MVP | Windows bundle and checksum publication exist, but every master push auto-tags/releases; no PR build, Linux package, version/tag validation or protected owner-approved production tag gate. |
| M11 version/update | desktop updater, scripts, releases | PARTIAL | Manual bundles/releases exist. Versions conflict (`0.1.0` core vs `0.3.2` desktop); upstream updater/signing channel remains present and rollback/data preservation is not proven. |
| M12 safeguards/data | trusted workspace, env allowlist, redaction, app-specific paths; current uncommitted approval store | PARTIAL | Several deterministic controls exist. Authenticated local IPC, exact-action approval integration, endpoint allowlist/offline denial, export/restore and Windows unattended isolation remain missing. |

## 4. Incremental amendment gap analysis (Q01-Q12)

| Requirement | Current status | Recommended disposition |
|---|---:|---|
| Q01 preserve current development | COMPLETE for assessment | Keep PR #12 and current fork; do not restart migration. Commit this report before feature expansion. |
| Q02 registry evaluation | MISSING | Documentation-only inventory/ADR process in V0.1.0; scheduled discovery after scheduler is stable. No installs. |
| Q03 multi-account + continuity | PARTIAL | Pi Setups already provide isolated agent/auth directories and are the safest fallback. Evaluate `pi-accounts` separately; do not install until package identity/source and shared-auth races are verified. |
| Q04 complete native Git | PARTIAL | Highest-value safe enhancement after P2: add deterministic local/upstream status and branch listing first. Remote writes remain owner-gated. |
| Q05 interactive terminal | PARTIAL backend | Existing cross-platform PTY is a strong internal reuse seam. First extend it in a PoC; compare `pi-interactive-shell` only after exact source/license/native-binary audit. Full terminal UI belongs in V0.2.0 unless the internal PoC is exceptionally small. |
| Q06 research/browser | PARTIAL user workflow | A bounded owner-facing Bernard query workflow exists. Actual approved cited search/fetch, synthetic MCP, cancellation/output caps, offline denial and browser screenshot evidence remain required. |
| Q07 voice | MISSING | `@earendil-works/pi-voice` needs isolated source/license/model/Windows/RPC evaluation. Optional for V0.1.0; defer if it risks release stability. VoiceStudio remains later TTS only. |
| Q08 Pi-native automation | ADVANCED PARTIAL internal scheduler | Internal dispatch and reconciliation now work. Complete fake-Pi crash/platform verification and process-aware locking before evaluating Pi Loops; never enable a second dispatcher concurrently. |
| Q09 Pi Durable | MISSING / intentionally deferred | Documentation assessment only; no V0.1.0 runtime or data migration. |
| Q10 package UI rejected | NOT APPLICABLE | Do not build package catalog/installer/update UI. Existing plugin settings are not to be expanded into a marketplace. |
| Q11 GPUI integration strategy | PARTIAL | Existing plugins, structured RPC and native panels support the approved mixed strategy. Finish small native views and use transcript fallback honestly. |
| Q12 controlled dependencies | PARTIAL | Cargo locks exist, but provenance docs, exact Pi pin/checksum, notices, CI toolchain consistency and rollback records need repair before new dependencies. |

## 5. Dependency recommendations

### Retain now

1. **Pi GPUI fork** at the established upstream v0.3.2 base. No UI replacement.
2. **Official Pi 1.12.0** through subprocess RPC. Pin its exact npm package/version and release integrity in release metadata.
3. **Built-in Pi MCP**. It already supports required transports, diagnostics, OAuth, exposure controls, resource access and process-group cleanup. Do not add `pi-mcp-adapter` unless a specific tested gap is found.
4. **Existing AARVAK worker and JSON-file stores** for the MVP. They are already tested and avoid a disruptive database migration. Add versioned export/restore and atomic/CAS improvements incrementally.
5. **Existing `pi-gpui/src/pty.rs` backend** as the first terminal prototype. It already supports Windows ConPTY and Unix PTY and has no additional dependency.
6. **Git CLI + `gh`** with argv-based parsers. Reuse existing `diff.rs` helpers; do not import a terminal Git UI wholesale.

### Evaluate in isolated spikes; no installation yet

- `pi-accounts`: only if maintained package identity, Pi 1.12 RPC support, credential ownership and per-session isolation are verified. Pi Setups remain fallback.
- `pi-interactive-shell`: compare its stable session/lifecycle concepts with the existing PTY. Reject if it adds unmanaged binaries, TUI-only coupling or duplicate process supervision.
- `pi-web-access`: candidate for one search/fetch path after egress/privacy review; otherwise use an official existing Pi skill.
- `@earendil-works/pi-voice`: optional local STT PoC after model license, microphone privacy and Windows native tests.
- `@alphacoder-v0/pi-loops`: comparison only after the internal scheduler is complete; never run both dispatchers.
- `pi-tl`, `pi-goal`, `pi-subagents`: retain as candidates, but current internal goal/task/worker code already covers substantial semantics. Adopt only a nonduplicative seam with central caps.

### Defer/reject for V0.1.0

- Pi Durable production runtime, full terminal tabs/emulator, embedded browser, advanced Git graph/worktree/PR UI, VoiceStudio TTS, package marketplace, Activepieces and a new canonical database.
- Any automatic quota rotation/fallback package or package that installs/updates itself outside reviewed lockfiles.

## 6. Safe V0.1.0 enhancement filter result

Recommended additions that are bounded and compatible:

1. **Finish P2 integration without changing dependencies:** build-clean native Runs/Goals/Tasks views, reconnect/refresh, controlled cancellation, approval record wiring and truthful isolation status.
2. **Complete the lightweight scheduler:** one-time/daily/weekly records, deterministic UTC due instants with Asia/Colombo default, one dispatcher, dedup/lease, stale skip, history and Run now. Keep current JSON store for MVP.
3. **Add Git status/branch foundation:** current branch, upstream, ahead/behind, last fetch state, local/remote branch list and read-only comparison. Stage/commit/fetch/pull/push only after approval binding.
4. **Basic research:** approved single search/fetch route, visible source URLs/excerpts/timestamps, cancel/errors/offline denial and external-browser action. No embedded engine.
5. **Built-in MCP smoke integration:** synthetic local read-only server, explicit configuration and one manager only.
6. **Compact CI correction:** PR Windows/Linux build/test candidate artifacts; official release only from owner-approved tag/master, with version checks and checksums.
7. **Version/provenance repair:** align AARVAK v0.1.0 metadata, fix blank provenance docs, disable unsigned upstream automatic installation, retain manual update.

Optional only if isolated PoCs are green and do not delay release: manual account switch continuity and local speech input. A general interactive terminal should remain V0.2.0 unless adapting the existing PTY proves small and stable.

## 7. Prioritised development plan

### PR 0 — Assessment and provenance repair

- Add the incremental amendment and this report.
- Correct Pi/Pi GPUI version, source, commit, toolchain and license records.
- Document the existing uncommitted patch and avoid mixing it with unrelated dependency work.
- No runtime dependency changes.

Acceptance: E-T01 and documentation portion of E-T02.

### PR 1 — Finish current P2 worker UI and approvals

- Repair the current native-panel compile failure.
- Keep stores and worker interfaces stable; add translations instead of raw UI strings.
- Wire exact-action approval records to consequential run cancellation/remote operations where applicable.
- Re-run committed P2 Windows lifecycle evidence through GPUI.

Acceptance: T09-T13, E-T20, E-T23, E-T26.

### PR 2 — Lightweight scheduler, no Pi Loops

- Complete internal single-dispatcher scheduling and deterministic clock tests.
- Add preview, enable/disable, run-now, missed history and persisted occurrence state.
- Do not add Pi Loops yet; write a comparison ADR afterward.

Acceptance: T14-T15, E-T17-E-T19.

### PR 3 — Native Git branch/upstream status

- Add read-only repository summary and deterministic parsers first.
- Then add local mutations; bind remote writes to approval and never switch an active dirty worktree.

Acceptance: E-T06, E-T07, E-T09 plus original T07-T08.

### PR 4 — Built-in MCP and basic research

- Configure one synthetic MCP server through Pi built-in MCP.
- Add one approved search/fetch adapter and useful structured source display.
- Preserve offline denial and no private-query fan-out.

Acceptance: T16-T19, E-T12, E-T13, E-T21, E-T26.

### PR 5 — CI/release/version correction

- Add compact PR build workflow for Windows/Linux candidate artifacts.
- Gate official release on owner-approved tag/master and aligned v0.1.0 metadata.
- Disable unsigned AARVAK automatic install; document manual update/rollback.

Acceptance: T21-T23, E-T27-E-T28.

### Separate optional spikes, not on the release critical path

1. Account switching (`pi-accounts` versus isolated Pi Setups).
2. Terminal (`pi-interactive-shell` versus extending current PTY).
3. Local STT (`@earendil-works/pi-voice`).
4. Pi Loops comparison after the internal scheduler passes.
5. Pi Durable documentation/fixture in V0.2.0 or later.

## 8. Owner decisions required before dependency changes

1. Approve or reject each candidate package after an exact source/version/license/security card; this assessment does **not** approve installation.
2. Confirm whether account switching and local dictation are release-critical or optional V0.1.0 enhancements.
3. Confirm release policy: recommended official production releases only from an owner-approved version tag on verified `master`; PRs produce candidate artifacts only.
4. Confirm whether current JSON durable metadata remains the V0.1.0 store. Recommendation: **retain it** and defer SQLite/PostgreSQL migration.
5. Confirm whether unsigned auto-update must be fully disabled in the UI for v0.1.0. Recommendation: **disable automatic installation and retain manual release download instructions**.

No structural replacement or new dependency should begin before these decisions and the current P2 branch are reconciled.
