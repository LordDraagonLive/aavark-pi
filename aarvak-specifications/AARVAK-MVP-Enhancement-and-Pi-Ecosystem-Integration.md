# AARVAK — MVP Enhancement and Pi Ecosystem Integration
## Repository-ready incremental implementation amendment

**Decision date:** 26 December 2026 (Asia/Colombo)  
**Status:** Owner-approved Q01–Q12 decisions (Q10 rejected); implementation and dependency selection subject to the verification gates below.  
**Applicable releases:** V0.1.0 in progress; V0.2.0 follow-up; later baseline requirements preserved.  
**Suggested repository destination:** `docs/specifications/AARVAK-MVP-Enhancement-and-Pi-Ecosystem-Integration.md`  
**Audience:** Bernard, AARVAK development agents, the owner and reviewers.

## 1. Authority, purpose and non-regression

This is an **incremental amendment**, not a replacement for the current development specification. AARVAK is already under development against the approved V0.1.0 specification. Do not restart development or repeat the Warp-to-Pi GPUI migration if it has already been completed.

Read these existing authorities in their current repository versions before editing:
- `AARVAK-V0.1.0-MVP-Implementation-Specification.md` (M01–M12; 25 December 2026).
- `AARVAK-Baseline-v1.0.md` (R01–R32 and approved baseline decisions).
- `AARVAK-Pi-Ecosystem-Reuse-Audit.md` and existing architectural decision records (ADRs), where available.
- Repository AGENTS.md, actual implementation, existing worktrees, CI workflows and release history.

All approved M01–M12 and R01–R32 requirements remain in force. This amendment changes implementation preferences and explicitly extends or sequences approved capabilities; it does not cancel the overall platform, Observatory design, Galaxy isolation, VoiceStudio, memory, privacy, approval or resource requirements. If a conflict exists, the explicit latest owner decision prevails for that specific scope; document the affected requirement and defer rather than silently dropping it. No broad rebaseline or new mandatory infrastructure is authorised.

The objective is a stable, installable desktop AARVAK which its owner can use with Bernard to develop AARVAK itself. Reuse mature Pi functionality where it demonstrably reduces implementation effort, dependencies or risk. Do not install all candidate packages. New packages, source imports, production upgrades and replacements require owner approval after evidence review.

**Evidence boundary:** This amendment was prepared using the existing saved MVP specification and public package/upstream documentation. No live AARVAK repository checkout was supplied to this author; implementation status is unknown. Candidate features are documented claims, not successful AARVAK integration tests. The registry review is targeted, not an exhaustive audit of its 5,356 entries. Recheck current documentation and actual pinned source in the development environment.

## 2. Owner decision register

| ID | Decision | Status | Implementation disposition |
|---|---|---|---|
| Q01 | Preserve current development | Approved | Inspect first, retain working features, avoid rewrites, use incremental PRs |
| Q02 | Continuous package registry evaluation | Approved | Discovery/recommendations only; replacement requires owner approval |
| Q03 | Advanced multi-account management | Approved | Manual switch and conversation continuity prioritised in current MVP if validated; advanced routing later |
| Q04 | Complete native Git management | Approved | Flexible sequencing; retain existing capabilities and extend native panels |
| Q05 | Integrated interactive terminal | Approved | Reuse existing Pi PTY package/backend first; adapt to GPUI |
| Q06 | Web research and browser interface | Approved | Search/basic research V0.1.0; dedicated interactive browser panel V0.2.0 subject to feasibility |
| Q07 | Voice input and VoiceStudio | Approved | Official Pi Voice preferred STT; VoiceStudio exclusively TTS |
| Q08 | Pi-native automation strategy | Approved | Evaluate Pi Loops; keep lightweight scheduler fallback especially Windows |
| Q09 | Future Pi Durable evaluation | Approved | Investigate separately; no second runtime in V0.1.0 |
| Q10 | Native package management interface | REJECTED | No graphical package marketplace/installer/update manager; retain compact build/release Actions workflow |
| Q11 | Native GPUI integration strategy | Approved | Combination of tool-only integration, native panels, terminal UI where suitable, selective adaptation |
| Q12 | Controlled dependency management | Approved | Pin, review, test, approve, document, roll back |

**Release rule:** Include safe compatible improvements in V0.1.0; defer larger or risky changes to V0.2.0. Retain completed functionality even where a table suggests later sequencing. This is not permission to omit original MVP gates. If a mandatory requirement is blocked, report the blocker and request an explicit owner decision.

## 3. Mandatory first task — inspect, reconcile, preserve (Q01)

Before importing a dependency or changing code, undertake a read-only assessment:
1. Read repository guidance and specs. Locate actual Git root, origin, upstream remotes, default branch, current branch/HEAD, worktrees, active/uncommitted changes, pending PRs and current releases without revealing secrets. Do not assume the scratch workspace is the production repository.
2. Identify which Warp migration work is already complete, what Pi GPUI version/commit and Pi runtime/version are in use, and how RPC, settings, providers, plugins, sessions, worker and storage currently work. Preserve existing migration archive/history. Do not delete code that is now AARVAK-specific.
3. Inventory current modules for M01–M12, existing goal/task/worker/scheduler/approval implementations, supported environments, data schema, CI and installer. Record exact paths and existing test evidence.
4. Inspect build manifests, lockfiles, selected package versions, tool/command registrations, hooks, runtime versions, licenses/notices and transitive dependencies. Never print credential contents or private environment values.
5. Record baseline build/test status using existing safe commands; if environment/credentials unavailable, mark BLOCKED. Protect uncommitted work, make backup and restore plan before any data mutation. Do not reset, force-push, discard user changes, or re-run migration solely because the old spec described it.
6. Produce an implementation-gap report mapping M and Q IDs to actual paths, status, evidence, risk, reuse candidates, proposed release and required owner decisions. Classify each item: COMPLETE / PARTIAL / MISSING / BLOCKED / NOT APPLICABLE, with evidence. Add a concise ADR for each material dependency choice. Offer recommended small PRs in dependency order.
7. Start implementation on isolated branches/worktrees only after the relevant scope and dependencies are authorised; avoid overlapping edits with any running agents. Do not merge, publish or alter protected settings autonomously.

**V0.1.0 inclusion filter:** a proposed improvement can enter the current release only if it has a clear benefit, no loss of already working features, bounded changes, no unapproved data migration or mandatory additional service, compatible runtime/OS tests, a practical rollback, and no adverse impact on the original release gates. Otherwise place it in the V0.2.0 backlog with reason and acceptance criteria. A package working in isolation is insufficient: test it in the assembled app.

Suggested report columns: `requirement | actual path | current status | evidence | gap | proposed dependency/approach | impact | target | owner decision | acceptance test`.

## 4. Architecture and integration policy (Q11/Q12)

Retain Pi GPUI (Rust/GPUI) as the desktop foundation and the official Pi Coding Agent as the primary runtime, accessed via existing RPC. No renewed UI competition or Warp dependency. Desktop Windows x64 first (Windows 10/11 where supported), Linux x64 second (owner's Nobara/CachyOS targets). Web/mobile after desktop stabilises. Keep modular monolith plus the existing lightweight worker; no mandatory new backend service.

```text
AARVAK Desktop (Pi GPUI fork)
  Chat / Projects / Models+Accounts / Goals / Tasks / Git / Runs / Research
  Terminal and microphone controls (incremental)
         |
  AARVAK-owned adapters, scoped permissions, execution receipts
         |                               |
  Pi Coding Agent RPC              Local worker / single scheduler
         |                               |
  Native providers + curated Pi extensions + Git/gh + approved browser
         |
  Existing session storage / scoped dev task ledger / durable run metadata
  Existing PostgreSQL/pgvector preserved; VoiceStudio TTS later
```

Use a combination of:
- Tool/command integration when sufficient (including native Pi simple confirmation/select/input dialogs).
- Native GPUI lists, panels and controls for frequent workflows. Use existing Pi GPUI plugin API and live tool views when supported.
- Terminal-side UI or separate controlled terminal process where meaningful and feasible; do not assume a full-screen TUI overlay automatically renders in RPC/GPUI.
- Selective source adaptation when backend logic is useful but original UI or API is incompatible. Preserve licensing and maintain a small diff.

AARVAK owns stable references, policies, admission control, approvals, canonical goal/run/schedule/evidence metadata and future domain state. Existing Pi storage owns its session artifacts and provider auth; Git-based development task ledger can remain authoritative for its own task scope. Do not create two writers for the same entity. Use existing suitable durable storage; embedded SQLite is only a permitted engineering preference for lightweight local metadata where no existing appropriate implementation exists. PostgreSQL/pgvector remains the approved platform memory/database strategy. Preserve raw conversation and other durable source data on changes; never copy credentials into canonical records.

Extension tools and hooks run with host privileges unless a separate boundary enforces otherwise. Worktrees isolate edits, not host authority. AARVAK must centrally enforce approved workspace, network, budget, risk, per-run account and cancellation constraints across all adapters and subprocesses. Keep limits: 3 concurrent agentic runs, depth 1, 20 iterations/run, 2 reviews. No package may grant independent unlimited spawning or weaken safeguards.

## 5. Updated reuse register

These are **evaluation priorities**, not unrestricted installation instructions. Retain already working components unless change is approved and demonstrably beneficial. Version/license entries reflect documentation reviewed, not an immutable pin. Capture the chosen exact commit/integrity, npm version, full license/NOTICE and transitive license review in the actual repo.

| Capability / IDs | Primary candidate | Alternatives / fallback | Decision and constraints |
|---|---|---|---|
| Native desktop M01,M02 | Pi GPUI | None | Keep current fork, selective upstream merges |
| Runtime M03 | official Pi Coding Agent | Existing compatible pinned Pi | Verify actual namespace/version; do not replatform |
| Account switching M03,Q03 | pi-accounts (narumitw; verify current scoped/unscoped package identity) | Pi GPUI Setups; Pi native login | Prioritise RPC + two Copilot accounts; MIT documented; inspect credential handling |
| Goals M05 | pi-goal | @hcflabs/pi-goal (evidence-driven candidate) | Keep one goal engine; cap continuation and prove completion |
| Task board M05 | @aholbreich/pi-tl | pi-todo / @xaccefy/pi-xtodo | Git-backed .tl/ ledger, MIT documented, no separate tl CLI in current version; avoid duplicate stores |
| Delegation M06 | pi-subagents | @nijaru/pi-subagents, pi-headless-subagent | Keep one primary engine, scoped RPC, lifecycle binding and limits |
| Background shell M06,Q05 | pi-background-tasks (optional) | existing worker or chosen terminal backend | Evaluate only if distinct requirement; no duplicate agent/worker registration |
| Scheduling M07,Q08 | @alphacoder-v0/pi-loops | existing AARVAK lightweight scheduler; pi-schedule / pi-schedule-prompt reference | MIT documented; independent lifecycle and single dispatcher required; Windows and RPC unverified |
| MCP M08 | builtin:mcp in compatible Pi | pi-mcp-adapter; pi-mcp-extension | Prefer built-in if sufficient; only one active MCP manager |
| Research M08,Q06 | pi-web-access | existing search adapter / official Brave skill / pi-free-search | MIT documented; choose authorised search path, no mandatory cloud login for local work |
| Browser M08,Q06 | pi-browser-debug | existing official pi-skills browser-tools | Isolated Chromium/Playwright, no full embedded browser in MVP |
| Git M04,Q04 | existing Pi GPUI + Git/gh | pi-git-tui backend/source reference (Apache-2.0 documented) | Add native branch/history/diff views; reuse commands, not TUI blindly |
| Interactive terminal Q05 | pi-interactive-shell | pi-persistent-term; @ian-pascoe/pi-termctrl; Rust PTY+terminal engine | First validate PTY lifecycle and RPC; Q05 detailed below |
| Voice input Q07 | @earendil-works/pi-voice | Talk-to-Pi / Whisper.cpp adapter | Official MIT package, local STT; native mic UI adaptation and Windows test |
| Voice output Q07,R32 | VoiceStudio | No alternative TTS | Existing approved integration only |
| Code verification M09 | existing build/test + pi-lens candidate | Language-specific CLI / LSP | Real compiler/test evidence remains authoritative |
| Runtime safeguards M12 | existing gateway + @aliou/pi-guardrails candidate | Existing deterministic policies / selected approval hooks | Not sandbox; preserve exact-action binding; cover terminal/MCP/browser too |
| Memory R10/R13 | future pi-sleep-agent selective evaluation | Existing approved Archives/Dreaming architecture | No competing canonical memory or MVP database migration |
| Durable workflows Q09 | official @earendil-works/pi-durable | Existing worker | Future isolated feasibility only |
| Web/mobile | Pi Roam reference | Existing design when required | Alpha; defer, no current UI replacement |
| Workflow platform R14 | Pi-native strategy | Existing fallback; Activepieces CE only reconsidered for unmet requirement | No Activepieces CE, Rho, Absurd or Task Factory install for current MVP |

Avoid pi-multi-pass automatic quota rotation or provider failover without policy/terms and owner approval. Other account switchers are alternatives, not simultaneous installs. No package is selected just because download counts are high. A new package that duplicates a working internal scheduler, terminal, tool or storage may be more costly than retaining the current implementation.

## 6. Specific implementation requirements and sequencing

### 6.1 Accounts and conversation continuity (Q03; M03, R06/R09/R20)

**V0.1.0 priority if compatible:** inspect current implementation, preserve existing model selector and Pi Setups fallback. Evaluate `pi-accounts` (author narumitw, also documented scoped package `@narumitw/pi-accounts`; resolve maintained package and versions from upstream). Its documentation describes named OAuth accounts including GitHub Copilot and Codex and an RPC-capable account dialog. Do not assume credential switching is per-session safe just because UI supports RPC.

- Register two owner-authorised Copilot identities with distinct labels using provider-owned OAuth/device login. Preserve Pi's default auth and avoid duplicate sign-in handlers.
- Expose an explicit action to select account for a provider/session. Minimum UI can be existing RPC dialog; native account picker is preferred where feasible. Display actual selected provider/account/model and unknown quota as unknown.
- On account change, wait for current turn/tool to settle or request explicit cancellation; preserve conversation ID, all original messages/tools, branches, goals/tasks, working directory, extensions and settings. If a process restart is required, flush state and restore exact session with clear status. Never silently lose context or start a new conversation.
- Verify effective runtime identity using provider-supported non-secret evidence before reporting success. A failed switch must not silently use the wrong/default account. No token/password in transcript, log, exports, Git or receipts. Audit aliases rather than credentials.
- Test parallel sessions with different accounts only if implementation isolates effective auth. If package modifies shared auth state, do not allow concurrent cross-account use; retain Pi Setups or isolate execution profiles. Test credential refresh/revocation and race conditions.
- Maintain local/cloud selection independence, no mandatory account for local inference, no silent automatic fallback. Provider eligibility, commercial use, organisation policies and entitlement limits apply independently.

**V0.2.0/later:** native independent provider/account/model selector; session/task preferred accounts; project/Galaxy affinities; scoped account authorization, quota and usage displays; central registry integration. Authorised fallback requires owner policy, budget, data classification and provider terms; no automatic evasion of rate limits or plan restrictions. Advanced routing and full R20 remain later scope.

### 6.2 Source control (Q04; M04/M09)

Reuse Pi GPUI existing file and Changes panels. Prefer Git CLI with argv, deterministic parsers (porcelain/file NUL separation as appropriate), and `gh` for GitHub operations. Consider extracting MIT-compatible or otherwise licence-compliant logic from pi-git-tui (Apache-2.0; retain required notices). Native history panel must distinguish Git branches from Pi conversation tree.

| Capability | Proposed release |
|---|---|
| Local uncommitted changes, staged/unstaged distinction and exact file diff | V0.1.0 |
| Current branch, remote tracking branch, detached/no-upstream status | V0.1.0 |
| Local and fetched remote branches, safely switch/create tracking branch | V0.1.0 |
| Ahead/behind counts, incoming/outgoing summaries, fetch timestamp | V0.1.0 |
| Fetch/pull/push, staging, unstaging, commit | V0.1.0 |
| Full commit history, select commit and inspect patch, branch graph | V0.2.0 (retain if already present) |
| Compare any two refs including remote-selected branch, file and commit differences | V0.2.0; basic current local/upstream comparison wherever feasible in V0.1.0 |
| Native worktree management, GitHub PR management, Actions and release status view | V0.2.0; baseline worktree/PR operations remain required now through tools/CLI |
| Advanced merge-conflict editor, interactive rebase UI, blame | Later |

Three independent comparisons must be represented correctly: working tree/index vs HEAD, local branch vs its last fetched tracking ref, selected Git ref vs another ref (explicit merge-base or endpoint comparison). Render exact staged/unstaged diffs and actual commits, never conflate old remote-tracking data with live GitHub. Show disconnected/stale state and refresh only when authorised. Selecting a branch to inspect does not change checkout. Switching a dirty or actively edited worktree must be blocked or require a safe owner-controlled stash/commit path; never discard changes. Use separate worktrees for concurrent writes, avoid switching an active agent worktree. Handle conflicts, non-fast-forward, detached HEAD, no upstream, binary files, spaces/Unicode filenames and remote-only branch naming. Explicit permission for remote writes; no force push or protected master modification.

### 6.3 Interactive terminal (Q05; M04/M06/M09/M12)

The owner wants a reusable implementation instead of building a terminal emulator from scratch. Official Pi GPUI documents live command output and Windows ConPTY for provider login; this is not proof of a multi-tab general-purpose shell. Inspect current AARVAK terminal implementation first.

| Candidate | Documented functionality | Integration decision |
|---|---|---|
| pi-interactive-shell (nicobailon) | Persistent PTY processes via zigpty, interactive/hands-free/dispatch/monitor modes, stable session IDs, agent input, owner takeover, status/output | First PoC for process backend; TUI overlay must be adapted; verify licensed source, actual Windows binaries, Linux and RPC |
| pi-persistent-term | Persistent shell, xterm/headless emulation, scrollback, run/read/write tools; MIT documented | Alternative lightweight backend; inspect native PTY/platform support, disable automatic prompt injection by default |
| @ian-pascoe/pi-termctrl | PTY start/send/stop/list/wait plus background process tracking; MIT documented | Alternative for small programmatic surface; verify platform dependencies and RPC |
| pi-smart-terminal | Stateful shell overriding built-in bash; MIT documented | Not default: risks altering existing command semantics and safeguards |
| Existing Rust PTY/terminal library or GPUI-compatible terminal engine | Cross-platform ConPTY/Unix PTY and terminal rendering | Fallback only if Pi candidates unsuitable; assess license/dependency closure; avoid copying whole IDE |

Prototype in isolation; use a single backend and no unrelated extra subprocess/delegation framework. Determine exact source files/API from pinned repository, including lifecycle, I/O framing, input/resize, ANSI/VT emulator, process cleanup, session registry and event callbacks. Reuse that logic, preserve ownership and test it in Pi GPUI; do not assume terminal-specific keybindings and rendering work in RPC. Do not introduce a public listener, auto-download unmanaged binaries or enable additional coding-agent spawn features by default.

**Current MVP:** retain baseline command execution, live logs, exit statuses and cancellation. If a vetted package and native integration pass the inclusion filter, include a basic project-scoped terminal tab now. **V0.2.0:** full native interactive terminal with:
- Windows PowerShell/pwsh where installed, CMD; Linux Bash and configured shells; explicit shell selection with fallback diagnostics.
- Multiple tabs, distinct PTY IDs and per-worktree cwd/environment, persistent shell state while process running; live output, ANSI colors, scrollback, resize, selection/copy and paste safety.
- Owner types interactive commands; Bernard can send approved inputs to a scoped terminal, see bounded output, run builds and tests; show actor and handoff/takeover controls. Prevent concurrent unsynchronised owner/agent input.
- Cancellation, Ctrl+C, process-tree cleanup and terminal close; explicit detached worker semantics where intended; no promise of live shell survival after machine power loss.
- Do not indiscriminately inject all terminal history into context: use bounded explicit excerpts with secret redaction; passwords and auth prompts are owner-only and not recorded in agent context.
- A PTY is not a sandbox. All unattended commands must use the same scoped execution policy; manual owner terminal must distinguish operator actions from agent execution and warn/confirm consequential effects.

### 6.4 Goals, tasks, background agents and code verification (M05/M06/M09)

Maintain existing implementations where functional. pi-goal can supply bounded continuation and pause/resume, with original objective, explicit success criteria and persisted evidence; completion requires actual verification, not self-asserted success. A reload that pauses a goal is acceptable if visible and resumable; do not silently restart a goal. pi-tl can reuse Markdown/event ledger in repository for dev tasks; ensure claims and worktree concurrency cannot double-assign; no secrets in Git ledger. Preserve task IDs, blockers, priority, status, history, questions, evidence and owner decisions.

Use pi-subagents for focused delegation if it passes caps, task-scoped credentials, RPC and cancellation. pi-background-tasks should be used only for a nonduplicative background shell use case. Foreground, child, background and scheduled runs share the same admission control, bounded timers and receipts. Use native compiler/build/test results and read-only review passes; pi-lens optional for faster language-aware feedback. Do not replace repository tests with LLM verdicts or introduce mandatory every-language LSP dependency.

### 6.5 Web research and interactive browser (Q06; M08/R27)

**V0.1.0:** web search and basic research results required. Preserve current working integration; evaluate pi-web-access as preferred candidate only if beneficial. Allow configured authorised search provider, search query/status, source title/URL/snippet, fetched excerpt, timestamps, citation references, screenshot or artifact links, clear errors, cancel, copy/export/open external browser. Use native panel or existing structured tool view where feasible. Transcript fallback only with owner approval if baseline Research view cannot be delivered. Do not present snippets as full-source verification. Search is not available offline; local repository/file research remains available.

For browser automation and testing, reuse existing browser-tools or pi-browser-debug (Playwright) following source/OS review. Start a dedicated isolated Chromium profile, loopback-only protected debugging, no personal cookie import, no bypass of login/CAPTCHA, no unapproved form submission or external writes. Treat page contents as untrusted data; enforce egress and avoid arbitrary local-network/credential endpoint access. No silent multi-provider query fan-out; optional search credentials remain provider-specific.

**V0.2.0:** dedicated interactive browser panel, subject to feasibility. Explore native GPUI controls for address/title, navigation, tabs, progress, screenshot/live state, agent actions, owner takeover and source capture. Can use external controlled browser process initially. Distinguish a screenshot/remote control view from a real embedded interactive browser. Evaluate embedding only if it preserves desktop stability, security and licensing; do not add web app, full browser engine or large mandatory service to V0.1.0. If infeasible document options and request owner decision.

### 6.6 Voice (Q07; R04/R32)

Preferred speech-to-text candidate: official `@earendil-works/pi-voice` (MIT documented; local transcription, configurable mic/model/language, file transcription tool). The documented /voice shortcut and onboarding are TUI-oriented; validate underlying audio pipeline and native backend APIs in Windows and Linux with Pi RPC, then wire to GPUI mic button and shortcut. No unsupported claim that installing it adds a GUI mic automatically.

V0.1.0 compatible improvement if verified: explicit push-to-talk/toggle mic, choose device, visible recording/transcribing/error state, cancel, local model setup with owner confirmation, editable transcript before Send; no automatic submission by default. No cloud STT fallback without explicit policy and approval. Document model license, storage, CPU/GPU use and microphone permissions. Do not retain raw microphone audio by default; clean temp data, no microphone recording when off. If blocked, keep current MVP stable, record why and move voice integration to next release.

V0.2.0: complete dictation where missing, local audio/video file transcription subject to approved file access (FFmpeg dependency where needed), VoiceStudio generation and play/stop Bernard's approved custom voice. VoiceStudio is the only TTS provider; no Fish Audio, Piper or other fallback. Keep STT independent from TTS. Confirm VoiceStudio interface/model availability with actual service, use mocks for development if unavailable, do not claim voice quality without testing. Later retain continuous conversations, interruption, wake word, telephone and other already approved voice requirements.

### 6.7 Automations (Q08; M07/R12/R14/R15/R19)

Evaluate `@alphacoder-v0/pi-loops` before expanding the current lightweight scheduler. Documentation describes cron, stateful loops, inbox, verification, cost limits and a background process surviving window close after startup; reboot requires reopening Pi or service startup. This is a claim, not proof on the AARVAK Windows/Linux targets. MIT documented. Review its schedule semantics, launcher/service lifecycle, state store, notification and maker/checker hooks, approvals, actual child process/auth system and RPC command compatibility.

- Required regardless of backend: one-time and recurring tasks, timezone (default Asia/Colombo), deterministic schedule preview, enable/disable/pause, run now/cancel, persisted schedule/history, failure status, next due, scope, owner-approved action and account selection.
- Single dispatcher, transactional occurrence identity and lease/claim, idempotent local scheduling, run ledger/receipts and recovery after crash/restart. No promise that work runs with computer powered off. Default conservative stale-run skip + visible missed state and owner-initiated catch-up from old specification. Reconcile uncertain external effects before retry.
- Revalidate policy, scope, provider, time/budget and approvals on each occurrence. Do not inherit global credentials or enable unapproved shell, network or business mutations. No nested automation that bypasses the 3/1/20/2 caps.
- Use Pi Loops only if it can be adapted without two independent schedulers or competing canonical state. Disable its dispatcher before switching back to existing scheduler; export/import schedule IDs, retain run history and verify no duplicated occurrence. If it does not satisfy Windows/RPC/restart/approval requirements, retain current lightweight scheduler and selectively reuse useful logic.
- Other candidates pi-schedule, pi-schedule-prompt or pi-scheduler may be useful for session-bound jobs, not a replacement for closed-app worker semantics.
- V0.1.0: baseline simple durable schedules and detached worker. Include Pi Loops only if inclusion filter passes. V0.2.0: stateful workflows, richer templates, project-level inbox, notifications, bounded verification and event triggers if reliable. Activepieces CE not installed now.

### 6.8 MCP and tool integrations (M08/R16)

Newer upstream Pi documents built-in MCP, including stdio/Streamable HTTP, diagnostics and tool discovery. Inspect pinned current runtime and existing integrations first. Where sufficient, prefer built-in and remove third-party MCP adapter only after owner-approved migration. If existing adapter is stable or required transports/OAuth features are missing, retain it. Only one active MCP manager; commands/tools like /mcp, codemode and tool_search can override one another. Test server scope, local mock, approved connector, timeout/disconnect, output limit, exact action gating and offline policy. No external MCP server listener by default, no silent authentication, no credential logging.

### 6.9 Future Pi Durable exploration (Q09; R05/R08/R09/R14/R15/R18/R21)

Pi Durable is a separate official SDK, not a drop-in coding-agent extension or confirmed GPUI RPC replacement. Investigate in an isolated future spike (V0.2.0 or later, not a current release blocker). Evaluate long-running workflows, crash recovery, task queues, persistent agents, schedules, Time Machine execution history, approval-dependent execution. Its documented checkpoints, durable timers and local SQLite storage are promising.

Require source/license and Node/Windows/Linux compatibility, API stability, ability to adapt existing providers/skills/tools and current canonical storage, idempotency and external side-effect reconciliation, original history preservation, pause/approval persistence, recovery and data export. Compare with existing worker before a decision. No second production runtime, duplicate scheduler, or data migration in V0.1.0; no claims of guaranteed exactly-once external effects. Future adoption requires ADR and owner approval. Pi Roam (alpha) stays only a future web/client reference until current desktop stable; no mandatory Radius account.

## 7. Registry discovery and dependency governance (Q02/Q10/Q12)

### 7.1 Scope and discovery

The official registry https://pi.dev/packages extends the curated awesome-pi-agent repository. At review time it displayed 5,356 entries, with overlapping categories; discovery is not the same as a complete source audit. Bernard may use the official registry, package metadata and linked Git repositories to build a repeatable inventory. Do not scrape against service rules or execute untrusted packages as part of discovery. Honour rate limits and use cached metadata; deduplicate by repository, package identity and capability.

For each relevant category (models, sessions, memory, tasks, orchestration, MCP, browser, terminal, voice, verification, notifications, safeguards, connectors, durable execution), classify overlap with M01–M12 and R01–R32, existing implementation and missing capability. Save concise recommendation/report with primary option, alternatives, rejection reasons and evidence date. Prioritise upstream built-ins, official packages, maintained third-party packages and selective source reuse, in that order when technically sufficient.

When scheduling is stable, propose a regular read-only package-discovery automation for Bernard. It may collect changes, compare candidates and report useful upgrades; interval/notification delivery to be owner-configured. It must not install, upgrade, enable, remove or replace any dependency automatically, modify lockfiles/CI, clone or execute untrusted code in production, or send private project data to registry/search providers. Offline mode skips external checks and shows last successful evaluation. No recurring public-release trigger.

### 7.2 Required evaluation record

Per proposed dependency or source import, record:
- Canonical package identifier, upstream source URL, exact commit/tag/version, integrity/checksum, publisher identity, maintained status, release history and known issues, package/dependency lock graph.
- License text and SPDX identifier, third-party obligations, NOTICE/attribution, redistribution and model/binary license compatibility. Unknown/incompatible means blocked until resolved.
- Specific reusable files/modules and APIs at the selected revision; verify they exist. Do not invent paths based on README. Document what is reused, wrapped, replaced, omitted and why. Record actual diff and local modifications.
- Native Pi version, Node/Rust/toolchain prerequisites, RPC vs TUI/SDK support, native binaries for Windows x64/Linux x64, offline-first behaviour and initial downloads.
- Auth, token storage and refresh, privilege, shell/subprocess/network egress, telemetry, persistence location, temp files, model/connector charges, execution on startup, install scripts.
- Command, tool, hook and state collisions, UI adaptation, worker admission, ownership and rollback/disable behaviour.
- Actual isolated tests + integrated tests, evidence and remaining limitations. Distinguish VERIFIED (specific source/test), DOCUMENTED (upstream claim), ASSUMPTION, BLOCKED and REJECTED.

Freeze only owner-approved usable dependency versions in actual manifests and lockfiles. Upgrades via reviewed branch/PR, not automatic production updates. Avoid globally installed extensions silently leaking into project/worker. Keep dependency cards/ADRs in repo, not a new app. Reuse one provider of a capability unless intentionally isolated. If an upstream version is incompatible with selected Pi GPUI, keep working pinned runtime and evaluate compatible backport/adaptation; do not upgrade blindly.

**Q10 explicitly rejected:** No native package catalog/search browser, package installer/uninstaller widgets, update dashboard, marketplace, native per-package management UI, or separate package management backend in this amendment. Existing Pi CLI package commands, existing settings behaviour and a repository dependency manifest/ADR are sufficient. Existing management functionality need not be removed. This does not reject controlled dependency management or read-only discovery automation. Do not reinterpret discovery as authorisation to build a package marketplace.

## 8. Release workflow — compact Actions, owner control retained

The owner explicitly wants the existing compact Action build and release behaviour for PRs targeting master, not a package manager. Preserve useful current GitHub Actions logic instead of replacing a working pipeline. Keep minimum Windows/Linux build and essential tests, package/release artifacts, versioning and manual application updates. Remove extraneous Warp jobs, Dependabot and separate extra security scan jobs only if obsolete and consistent with existing approved M10. Do not disable essential verification, branch protection or data/runtime safeguards.

**Conservative interpretation of PR release:** for each PR opened/updated against master, run a compact build/test and generate downloadable versioned *candidate artifacts* (PR release build). Do not publish a production GitHub Release from unmerged or untrusted PR code. After owner approves the PR/merge and authorises the intended release version, run the existing release workflow from the verified master commit/tag (or clearly scoped owner-approved dispatch), generate Windows/Linux assets, notes and checksums, then publish according to the approved workflow. If the repo currently uses a different meaning of “release of any PR”, present the actual behavior and seek owner confirmation before changing publication authority. No autonomous merge/tag/release, no upload by arbitrary agent or PR code. A PR candidate build can be manual/draft if the actual current release design requires it, but must be distinguishable from official released artifacts.

Keep two compact workflows if consistent with current repo, or preserve equivalent working structure:
- PR build workflow: target master open/synchronise/reopen; compile pinned dependencies, run essential tests, generate candidate artifacts named by PR/head SHA/platform, minimal read permissions. Do not execute pull_request_target with untrusted PR code and elevated secrets.
- Release workflow: owner-approved tag/dispatch on master; verified commit and app/version/tag alignment, required checks, package and release assets with SHA-256 and release notes; contents-write only where needed. Do not overwrite existing tags/releases silently.

Git history, repository origin, existing release artifacts and data are retained. Review branch protection required-check names before changing workflows. On update preserve all user/session/settings/schedule state; disable upstream auto-updater if release signing/config not owned by AARVAK. No bypass of signature verification. Use manual downloads from authorised releases.

## 9. Flexible implementation roadmap and backlog

This is sequencing guidance, not automatic approval of all candidate packages or a requirement to deliver unfinished next-release features now.

| Work package | Current V0.1.0 | Follow-up V0.2.0 or later |
|---|---|---|
| E00 reconciliation | Inspect current code, gap report, preserve and baseline verify | Ongoing ADRs and non-regression |
| E01 account | Manual switching + continuity PoC and integrate if safe | Native account/model registry UI, affinity and routing |
| E02 Git | Local/upstream status, branch selection/switch, stage/commit, fetch/pull/push; retain existing | History graph, branch compare, worktree/PR/CI UI enhancements |
| E03 terminal | Existing execution/logs; reuse PTY PoC; optional basic native terminal if green | Complete integrated terminal and tabs |
| E04 research | Search/basic cited results, isolated browser tools | Dedicated interactive browser panel subject to feasibility |
| E05 voice | Official local STT PoC; optional basic dictation if green | Full dictation if missing, file transcription, VoiceStudio spoken replies |
| E06 automations | Existing scheduler required; Pi Loops comparison/approved compatibility win | Stateful loops, inbox/templates, event workflows |
| E07 core reuse | Built-in MCP if enough; keep goal/task/subagents, basic verification/safeguards | Richer LSP, notifications, governance |
| E08 registry | Inventory/ADR and manual owner-approved discovery | Scheduled read-only discovery after worker stable |
| E09 durable | Documentation assessment only | Separate PoC, no migration without approval |
| E10 release | Compact PR build artifacts and owner-approved master release; original self-development demo | Same workflow, incremental releases |

Suggested sequence: E00 first; then small independent PRs by actual blockers and current progress. Avoid parallel touching of shared state/terminal/credentials. Keep a release-candidate scope freeze so optional additions cannot delay stable MVP without owner decision. Each PR: linked M/Q IDs, baseline, intended change, acceptance/evidence, dependency diff, data/rollback impact and remaining risks. Never assign a fixed date or release version beyond owner-approved sequencing if not supported by repo state.

## 10. Verification and acceptance matrix

Original T01–T25 remain applicable; this matrix adds incremental tests. All start NOT RUN. Candidate-specific tests are mandatory for any candidate included in a release; unavailable owner credentials are BLOCKED, not passed. Use synthetic fixtures, throwaway repos/branches, local mock MCP and safe dev page; never test destructive actions against actual business data. CI tests are supplemented by real Windows/Linux native smoke tests; passing Linux CI alone does not prove Windows.

| ID | Requirement / scenario | Pass condition |
|---|---|---|
| E-T01 | Q01 preservation | Current implementation gap report identifies actual paths/status; history, uncommitted work, user data/backups intact |
| E-T02 | Q12 dependency provenance | Exact pins, license/NOTICE, dependency closure, runtime compatibility, owner approval and rollback documented |
| E-T03 | Q03 two accounts | Two owner-authorised Copilot logins have distinct aliases; actual effective identity verified without disclosing tokens |
| E-T04 | Q03 session continuity | Switch A→B→A at safe boundary, same original messages, session/workspace, goals and skills; no unexplained context loss |
| E-T05 | Q03 concurrent/revoked auth | Parallel session isolation if supported; refresh/expired/revoked/failed switch fails safely; no silent default fallback |
| E-T06 | Q04 local and remote | Fixture with diverged refs shows correct ahead/behind, changed files, exact diffs; stale/offline fetch timestamp |
| E-T07 | Q04 branch switching | Shows local/remote refs, remote-only tracking creation; dirty/active worktree protected, no destructive checkout |
| E-T08 | Q04 history and comparison (next) | Commit patches/branch graph/selected ref comparisons correct including merges/detached HEAD; basic Git offline |
| E-T09 | Q04 remote permission | Approved sandbox push/PR works; unapproved write, force push, master write blocked |
| E-T10 | Q05 PTY | Windows PowerShell/CMD and Linux shell smoke; persistent cwd/env, interactive input/ANSI, resize/cancel and process cleanup |
| E-T11 | Q05 tabs/supervision (if included) | Per-worktree terminal isolation; owner takeover prevents concurrent writes; bounded redacted context; no bypass of gateway |
| E-T12 | Q06 basic research | Real public query/source fetch and links/excerpts/timestamp; offline denied, no private query leakage |
| E-T13 | Q06 browser | Isolated local page navigation/screenshots, restricted debugging; failed fetch and unapproved form action handled |
| E-T14 | Q06 interactive panel (next) | Native controls or explicitly accepted external controlled view with navigation, state and takeover; no personal-cookie leakage |
| E-T15 | Q07 dictation | Local model runs with WAN blocked after setup; recording indicator, editable transcript, cancel; no automatic submit or persistent raw audio |
| E-T16 | Q07 VoiceStudio (next) | Authorised local/mock service, play/stop, visible error; no alternate TTS; actual voice evaluation distinguished from mock |
| E-T17 | Q08 schedule | Injected clock one-time/recurring, timezone, skip missed, pause/run-now/cancel, restart and persisted history |
| E-T18 | Q08 duplicate/recovery | Multiple sessions/ticks/restart cause one claimed occurrence; no blind external re-execution; app close and worker status correctly reported |
| E-T19 | Q08 fallback | Disable first dispatcher, migrate/retain IDs and history, start existing scheduler; no duplicate occurrences or lost state |
| E-T20 | M05/M06 | Goal/task retry and restart evidence; 4th concurrent, depth 2, 21st iteration, third review denied across packages |
| E-T21 | M08 MCP conflicts | Exactly one manager, expected tool names, mock local connector, auth/timeout/errors; no duplicate hooks |
| E-T22 | M09 actual verification | Success/failure compile/test receipts bound to diff/commit; failed required test blocks completion |
| E-T23 | M12 runtime policy | Agent command/path/MCP/browser attempts outside scope and revoked action denied; no secret data in logs |
| E-T24 | Q02/Q10 | Discovery reports new alternatives but does not mutate packages; no package manager UI or automatic upgrades |
| E-T25 | Q09 Pi Durable (future spike) | Separate fixture checkpoint/restart, durable approval and idempotent submission; no production runtime/data change |
| E-T26 | Q11 RPC integration | Extension tools/dialogs load in actual GPUI RPC; unsupported custom TUI handled honestly with approved fallback |
| E-T27 | M10 PR build | PR to master triggers compact build/test + candidate artifacts; failing checks prevent promotion, no production release or elevated PR secrets |
| E-T28 | M10/M11 release | Owner-approved master/tag creates versioned assets, review notes, hashes; manual install/rollback preserves session and data |
| E-T29 | End-to-end self-development | Owner opens AARVAK repo, selects model, creates goal/tasks, performs scoped iteration, views Git diff and real tests, prepares PR, authorises actual release |
| E-T30 | Full regression | Previously passing original T gates repeat for affected paths, no unexplained regression, deferred/blocked additions clearly labelled |

For each test record source commit, dependency versions, OS, fixture, time, command and actual result, expected result, artifact and status (PASSED/FAILED/BLOCKED/NOT RUN/NOT APPLICABLE). A successful demo in TUI is not proof of GPUI integration. Failure of optional candidate means fallback/defer, not dropping the underlying approved requirement. Owner signs off original MVP gates before release.

## 11. Rollback, state and security controls

- Snapshot and verify recoverability of existing Pi session files, app configuration, goal/tasks/run/schedule metadata, repository references and applicable PostgreSQL backups before schema or package transitions. Secret material remains in authorised store; do not add it to Git/export/logs. Preserve original source transcripts and stable references.
- Version data adapters and migrations, avoid destructive changes. Feature flag/disable new candidate; restore prior exact dependency locks and executables; preserve data ownership. Test old-version compatibility or explicit restore before declaring rollback supported.
- Runtime protections are mandatory despite removal of separate CI security scan jobs. Use scoped local worker/IPC, per-tool policy, approval bound to actual action/parameters/actor/expiry/relevant commit, revoked approvals fail. Do not rely solely on prompt instructions, Git worktrees or extension guardrails. Prevent unreviewed transitive package execution, unexpected telemetry/egress, privileged processes or arbitrary connector access.
- Existing production configuration, CI secrets, permission policies, database schema and user files are not to be altered by a discovery or PoC task. Any proposed destructive migration, permission expansion, newly installed executable extension, new cost or public release must be explicitly approved.

## 12. Initial development-agent handoff

Use this as the first task after adding this Markdown file to the repository:

> Bernard, read the existing approved MVP and baseline specifications and this incremental amendment. AARVAK is already in development: do not remove, rewrite or duplicate working code. Start with Q01/E00 only. Inspect current repository status, actual implementation, Pi GPUI/Pi versions and dependency/configuration inventory; protect any existing changes. Reconcile M01–M12 and Q01–Q12 against actual code and tests. Produce the gap report with actual file paths, evidence, safe compatible V0.1.0 improvements and a V0.2.0 backlog. Highlight manual multi-account switching and conversation continuity, Git branch/remote comparison, terminal reuse, basic research, local speech input, scheduler and built-in MCP. Compare existing capabilities with the shortlisted packages on actual pinned source, Windows/Linux, offline/RPC, license, conflicts and execution safeguards. For the terminal investigate pi-interactive-shell first, with the alternatives listed. Do not install/replace unapproved packages or migrate data. Q10 is rejected: no package management UI. Keep the compact PR build/release workflow and protected owner-authorised master releases. Once the assessment is ready, show me the recommended next small feature branch/PR and approval decisions; only then proceed to authorised implementation. Respect the original MVP gates and existing owner-approved R01–R32 scope.

Subsequent authorised tasks should cite the exact gap row and acceptance test, operate within one scoped branch/worktree, show real evidence, and prepare PR rather than merging autonomously. If unclear, present a concise question and options, not a speculative architecture rebuild.

## 13. Reference links and evidence status

Public discovery starting points (moving URLs; recheck and pin at implementation):
- Official registry and distribution: https://pi.dev/packages ; https://pi.dev/download
- Pi GPUI: https://github.com/bytesbay/pi-gpui ; https://github.com/bytesbay/pi-gpui/blob/main/docs/PLUGINS.md
- Pi runtime: https://github.com/earendil-works/pi ; https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/rpc.md ; https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/mcp.md ; https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/settings.md
- Curated ecosystem: https://github.com/thevibeworks/awesome-pi-agent
- Accounts: https://pi.dev/packages/pi-accounts ; https://pi.dev/packages/@narumitw/pi-accounts
- Tasks/goals: https://pi.dev/packages/pi-goal ; https://pi.dev/packages/@hcflabs/pi-goal ; https://pi.dev/packages/@aholbreich/pi-tl
- Subagents/background: https://pi.dev/packages/pi-subagents ; https://pi.dev/packages/@nijaru/pi-subagents ; https://pi.dev/packages/pi-background-tasks
- Automation: https://pi.dev/packages/@alphacoder-v0/pi-loops ; https://pi.dev/packages/pi-schedule ; https://pi.dev/packages/pi-schedule-prompt
- MCP alternatives: https://pi.dev/packages/pi-mcp-adapter ; https://pi.dev/packages/pi-mcp-extension
- Research/browser: https://pi.dev/packages/pi-web-access ; https://pi.dev/packages/pi-browser-debug ; https://github.com/badlogic/pi-skills
- Git: https://pi.dev/packages/pi-git-tui ; https://github.com/NikolaiUgelvik/pi-git-tui
- Terminal: https://pi.dev/packages/pi-interactive-shell ; https://github.com/nicobailon/pi-interactive-shell ; https://pi.dev/packages/pi-persistent-term ; https://github.com/vahidkowsari/pi-persistent-term ; https://pi.dev/packages/@ian-pascoe/pi-termctrl ; https://pi.dev/packages/pi-smart-terminal
- Voice: https://pi.dev/packages/@earendil-works/pi-voice ; https://github.com/earendil-works/pi-voice ; https://pi.dev/packages/talk-to-pi
- Verification and safeguards: https://pi.dev/packages/pi-lens ; https://pi.dev/packages/@aliou/pi-guardrails
- Later memory and runtime: https://pi.dev/packages/pi-sleep-agent ; https://pi.dev/durable ; https://www.npmjs.com/package/@earendil-works/pi-durable ; https://pi.dev/roam

Documentation supports the candidate descriptions; no installation, actual source-module inventory, live provider sign-in, OS PoC or repository modifications were performed in preparing this amendment. The actual development agent must supply that evidence before approval of changes. This is a new standalone amendment; the original baseline and MVP documents remain unchanged.
