# AARVAK V0.1.0 — MVP Implementation Specification

**Decision date:** 25 December 2026  
**Product:** AARVAK (desktop foundation)  
**Assistant:** Bernard  
**Status:** Owner-approved MVP scope M01–M12; detailed implementation contract, with explicit design assumptions and open validation gates  
**Target release:** `v0.1.0`  
**Recommended repository destination:** `docs/specifications/AARVAK-V0.1.0-MVP-Implementation-Specification.md`

## 1. Purpose and source of authority

Deliver an installable, locally controlled AARVAK desktop application that the owner can use to develop, test, review, and release the next versions of AARVAK from within AARVAK. The release is a working foundation, not the complete V1 product.

This document implements the owner's explicit approval of M01–M12 in the current discussion. None were rejected. It supersedes earlier **MVP implementation choices** that relied on Warp, its proprietary services, its automations, or an immediate Activepieces CE installation. It does not erase the approved R01–R32 requirements, the 20 architecture amendments, the Observatory design, or existing data. Keep those in the requirements baseline unchanged; later decisions supersede individual technology choices only where explicitly applicable.

Sources: [approved AARVAK-Baseline-v1.0.md](https://chatgpt.com/library?file_id=libfile_c7e76978db288191ad8f563a24fbe3fe&account_id=personal), the [Pi ecosystem reuse audit](https://chatgpt.com/library?file_id=libfile_1affc170a71c8191b63b39de2f1a10da&account_id=personal), and the owner's M01–M12 approval. The current conversation establishes Pi GPUI as the selected UI, desktop-first sequencing, a simplified release workflow and Activepieces not required for the MVP. The owner asked about a web research browser and view. Section M08 includes a proposed lightweight native Research view as a refinement of previously approved research/skills capabilities, not approval for a new embedded browser engine.

No repository checkout was supplied for this specification. No files in the real AARVAK Git repository were modified, no Warp code deleted, and no runtime, build, or provider authentication tests were performed. The exact upstream revisions, actual repository paths, and installer commands must be established during implementation.

### 1.1 Decision register

| ID | Approved scope | Status |
|---|---|---|
| M01 | Replace Warp with Pi GPUI | Approved |
| M02 | AARVAK branding and Bernard identity | Approved |
| M03 | Pi runtime and independent model selection | Approved |
| M04 | Local development workspace and Git integration | Approved |
| M05 | Persistent goals and to-do lists | Approved |
| M06 | Background agents and subagent execution | Approved |
| M07 | Basic scheduled automations | Approved |
| M08 | Skills and MCP integrations | Approved |
| M09 | Build, test and code review functionality | Approved |
| M10 | Simplified GitHub Actions and release pipelines | Approved |
| M11 | Versioning and manual application updates | Approved |
| M12 | Basic execution safeguards and data preservation | Approved |

### 1.2 Definition of success

The owner can install V0.1.0 on the target Windows machine; open the AARVAK development repository in the native UI; choose a configured model with no Warp account; instruct Bernard to plan a finite feature; create and track a goal/tasks; work in an isolated branch/worktree; use approved files/tools/research; run a background agent; inspect actual patch/test evidence; prepare a GitHub pull request; and authorise a new tagged release through the existing GitHub repository. Closing the UI does not forcibly terminate an already launched background worker. Restarting or updating the application does not discard user state. No unauthorised production merge, provider fallback, network use, or data migration occurs.

A real self-development exercise, e.g. preparing a VoiceStudio adapter feature or a smaller synthetic equivalent if the actual VoiceStudio service is unavailable, is the release-candidate end-to-end acceptance scenario. Implementing the full VoiceStudio integration itself is not a gate for V0.1.0.

## 2. Architectural rules

- **Selected interface:** upstream [Pi GPUI](https://github.com/bytesbay/pi-gpui), forked into the existing AARVAK repo. Do not run another UI bake-off.
- **Primary runtime:** official upstream [Pi](https://github.com/earendil-works/pi), pinned independently of the UI. Use the existing Pi GPUI RPC integration where feasible; do not rewrite Pi in Rust or reproduce a Warp backend.
- **Desktop first:** target Windows x64 (primary; verify Windows 11 and Windows 10 where supported) and Linux x64 (Nobara/CachyOS target). No macOS distribution, PWA, web/mobile UI, or hosted service initially.
- **Local first:** core development functions, persisted state, and local models must remain available without vendor-platform authentication. Optional cloud models require their own authorised account/key and network connectivity.
- **Modular monolith first:** keep Rust application and lightweight worker/supervision modules together. Reuse Pi extensions in their native runtime. Do not add Kubernetes, a microservice mesh, a web server available to public networks, or a fleet of competing schedulers and stores.
- **Upstream-first:** preserve upstream code structure and license notices. Implement AARVAK-specific changes in bounded modules/plugins/adapters where practicable. Pin fork revisions, runtime, toolchain, extensions and lockfiles. Update only through reviewed releases.
- **Independent future clients:** application-owned interfaces and persisted metadata must not depend on GPUI widgets. A future web application can consume a versioned local API or IPC adapter; implementing it now is out of scope.
- **Reuse first, but minimal:** adopt dependencies one at a time; evidence and actual compatibility determine selection. A failed candidate may be replaced by a small internal adapter rather than adding another full application.
- **Authority:** Bernard may prepare and perform allowed development work; only the owner can authorise consequential changes, enable a real connector, expand permissions or budgets, merge protected production branches, and publish an approved release. Git worktrees isolate edits, not host privileges.

### 2.1 Logical architecture

```text
                     AARVAK desktop (Pi GPUI fork)
        Chat / Project / Models / Goals / Tasks / Runs / Research
                              |
                  AARVAK application contracts
          Project identity, policy, approvals, event snapshots
                              |
               +--------------+----------------+
               |                               |
       Interactive Pi sessions             Local worker
       via existing RPC adapter          task queue + scheduler
               |                               |
               +------- Scoped Pi execution ---+
                              |
     Pi native providers | curated extensions | approved tools
     Ollama/cloud        | goals/tasks/MCP     | Git/CLI/browser
                              |
    Separate state: Pi session files; dev Git .tl/; AARVAK run ledger
    Existing PostgreSQL and user data preserved; not migrated destructively
```

Do not give the agent a raw unrestricted path to the host, GitHub release credential, or arbitrary connection merely because it is executing via the desktop. The local worker is intended to survive closing GPUI. It may be one companion process or another mode of the same executable; choose the simplest verified approach. Its lifetime and IPC authentication must be explicit, with one instance per local owner/profile and no public listener.

### 2.2 Minimal dependency register

| Dependency | MVP role | Decision and validation |
|---|---|---|
| Pi GPUI | GUI base | Selected. Pin upstream commit/tag, retain notices. Windows and Linux builds still require testing. |
| Upstream Pi | Agent runtime, sessions, provider config, skills, RPC | Required. Pin compatible release. Current package namespace/version and RPC methods must be validated. |
| Rust toolchain / Cargo | Build application and local worker | Use pinned upstream toolchain and lockfile. |
| Node.js (if required by selected runtime) | Pi/extension execution | Pin supported version; no uncontrolled npm install or update during use. |
| Git | Branches, worktrees, diffs, commits | Required; use existing installed Git. |
| GitHub CLI (`gh`) | Authenticated remote operations and PR preparation | Required for GitHub workflow; local Git must work without it. Owner authorises access separately. |
| pi-goal | Goal execution candidate | Adapt if compatible; enforce central 20-iteration and 2-review caps, independent evidence. |
| pi-tl | Development Git task board candidate | Prefer .tl/ in selected repository. Treat it as authoritative for development tasks only, avoid duplicate writers. |
| pi-subagents | Scoped delegation candidate | Adapt via shared worker admission; do not permit unrestricted subprocesses. |
| pi-mcp-adapter | Approved MCP connections candidate | Add only required server/tool integration; scope credentials and disable silent auto-auth. |
| pi-free-search OR official brave-search skill | Search/fetch candidate | Choose one initial adapter; no keyless guarantee or mandatory paid service. |
| Official pi-skills/browser-tools | Browser automation candidate | Prefer isolated Chrome/Chromium profile; validate platform-specific launching. |
| Existing PostgreSQL / pgvector | Existing platform data and later canonical memory | Preserve untouched and maintain compatibility; no mandatory new database service for V0.1.0. |
| Lightweight local durable metadata store | Run/schedule/receipt state | Proposed default: embedded SQLite or existing compatible local store. It is not the future personal/business memory database. If existing AARVAK state already has an appropriate durable PostgreSQL schema, reuse its adapter rather than introducing a competing store. Document the choice in an ADR. |
| Activepieces CE, Absurd, Rho, Task Factory | Later/optional | Not required in MVP. Do not install. Reconsider only after specific unmet requirement and owner decision. |

Versions are deliberately not invented; the first implementation task must capture exact verified versions, source URLs, commits/digests, licenses, lockfiles and compatibility results. Use the ecosystem audit as a candidate register, not a package-install manifest. For all new code imported from third parties, retain attribution, notices and applicable licensing conditions.

## 3. Normative implementation requirements

Each M group below is approved. Detailed design acceptance criteria are engineering interpretations of the approved goals; any material expansion, invasive migration, or incompatible dependency change requires owner confirmation. “SHALL” denotes an MVP requirement; “SHOULD” denotes a preferred implementation. Every test starts **NOT RUN**.

### M01 — Replace Warp with Pi GPUI

**M01.1** Retain the current AARVAK GitHub repository, Git history, master branch convention, documentation and owner-approved designs. Record the pre-migration commit and archive a legacy branch/tag (e.g. `legacy/warp-foundation` and a dated tag; confirm availability and name). Backup uncommitted work, untracked eligible assets, user configuration and relevant database backups before removing anything. Never force-push or reset the owner's existing history.

**M01.2** Create `feature/pi-gpui-foundation` or equivalent branched from `master`; add Pi GPUI as a distinct upstream reference without changing the AARVAK origin. Import its pinned source retaining upstream notices and provenance. Do not make the public fork or repository visible if current AARVAK is private. Do not copy proprietary Warp backend components.

**M01.3** Identify actual Warp-only source, build configs, service integrations, login endpoints, dependency trees, assets, workflows, caches and tests. Remove only confirmed obsolete tracked application code from the feature branch. Retain compatible AARVAK-specific assets, docs, feature history and data paths. Produce a deletion/retention inventory and before/after diff for owner approval.

**M01.4** Keep the owner-facing UI based on the selected Pi GPUI foundation. Replace Warp-specific authentication, labels, URLs and build dependencies. No monolithic rewrite or unnecessary framework changes. The existing source tree and actual upstream paths govern file placement.

**M01 acceptance:** clean branch checkout builds with pinned dependencies; archive reference resolves to original code; repository history intact; no runtime Warp account/network requirement; existing backups verified and original data unreplaced; owner reviews merge PR.

### M02 — AARVAK branding and Bernard identity

**M02.1** Rename app, executable/distribution names, visible product references, title, release assets and app icon to AARVAK. Use AARVAK's existing authorised assets if available; otherwise use a simple original placeholder, not copied third-party branding. Keep legally required upstream attribution.

**M02.2** Bernard is the default assistant profile. Preserve approved identity: address owner as “sir”; internal owner alias Lord Draagon; professionalism 90%, humour 65%, directness 85%, formality 75%, proactivity 85%, critical thinking 90%, verbosity 45%, warmth 65%. Use a versioned profile/prompt, not hardcoded model identity. Preserve existing approved identity rules from R02 and allow temporary session override without global mutation.

**M02.3** Default dark desktop appearance; display application/runtime versions, current workspace and selected model; basic application settings. Keep default Pi GPUI styling where suitable; no immersive Observatory, animated orb, full personality editor or VoiceStudio output required at release.

**M02 acceptance:** branding consistent in app and package; Bernard identity loads in a clean session; changing/resetting a temporary profile preserves canonical configuration. No obsolete Warp login/branding in operational UI.

### M03 — Pi runtime and independent model selection

**M03.1** Retain upstream Pi native provider management. Use documented Pi GPUI provider login settings and session model/thinking selector rather than building a complete registry now. Invoke Pi's supported auth flow under owner control. Never collect passwords or OAuth tokens in chat, transcripts, or UI logs.

**M03.2** Display configured and authorised providers/models, current model, thinking options when supported, local/cloud distinction, and availability/credential errors. Support model selection between requests, clear invalid/expired auth, and explicit manual retry. Pin selections for each running task. An unapproved fallback or provider change SHALL NOT execute.

**M03.3** Minimum release verification: configured local compatible Ollama endpoint with an installed model, an API-key provider when owner supplies permitted credentials, and check documented supported account routes for ChatGPT plan/Codex and Copilot. Provider-specific eligibility, entitlement, and authentication depend on the actual owner's account and supported client. Current upstream documents distinct ChatGPT and Codex routes; Google AI Ultra OAuth identity is approved for Pi only and cannot be impersonated by AARVAK. Current docs do not establish Claude subscription access; use eligible permitted provider auth/API. No third-party platform login for local inference.

**M03.4** Use Pi RPC's documented protocol: JSONL, request IDs, responses and events, continuous stdout consumption and stderr diagnostics. Distinguish prompt admission from completed work, support cancellation/deadlines and child exit handling. Test the exact selected release's model list/set/abort/state commands. Do not view RPC as a security boundary.

**M03.5** Provide minimal explicit offline mode (local authorised endpoints only; cloud tools and automatic outbound checks blocked). Hybrid remains the normal permitted mode. Full R06 Model Registry, routing, Model Lab, classification policy and four operating modes are deferred, but the adapter and event records should support their future addition.

**M03 acceptance:** local inference and a permitted local tool complete with WAN blocked and cloud credentials absent; local UI launches with no Warp/third-party platform account; model switching and requested thinking setting are reflected in actual model usage; unavailable pinned provider fails without silent cloud fallback; owner is informed of unsupported subscriptions. Live optional-provider verification is recorded as blocked if credentials unavailable, not passed.

### M04 — Local development workspace and Git integration

**M04.1** Support one or more explicitly opened and trusted local development repositories using Pi GPUI project/workspace facilities: file tree, file read/preview, chat sessions, message history, supported branching, copy/export, Git status and changed files. Preserve native Pi capabilities and existing file/image attachments where supported. No integrated IDE, full graph, cross-Galaxy communication or personal/business data workspace is required.

**M04.2** Bernard uses scoped read/edit/search tools and terminal commands within a selected development root/worktree. Show the actual working directory, branch, selected repo and model. A repo change or task switch must not silently grant additional filesystem access. File/image content is untrusted; attach explicitly without leaking unrelated files.

**M04.3** Integrate Git and `gh` for status/diff, branch and worktree creation, staging, committing, pushing authorised feature branches and preparing PRs. Require owner permission for remote writes and protect `master`. Do not store GitHub tokens in repo or model context. An absent GitHub login disables remote operations while retaining local operation.

**M04.4** Reuse existing Pi GPUI read-only file/diff display; user can open external editor or browser. Do not create unnecessary integrated terminal/editor features if upstream covers the core workflow.

**M04 acceptance:** open synthetic local repository; resume persisted chat; create feature worktree; edit/test files; show exact diff; prepare feature branch commit and PR (using approved sandbox repo/credentials); master remains unchanged. Verify workspace boundary and untrusted repository instructions do not expand authority.

### M05 — Persistent goals and to-do lists

**M05.1** Provide native commands/panels for creating, viewing, editing, pausing, resuming, cancelling and completing a development goal, with stable goal ID, user objective, scope, explicit acceptance criteria, linked tasks and run history. Use pi-goal if compatible; it cannot solely decide completion for a release. A model assertion is not evidence.

**M05.2** Provide persistent tasks with title, description, status, dependencies, priority, assignee/role (owner or Bernard/worker), linked goal, creation/update/optional due date, evidence references and blockers. Reuse pi-tl for the code repo's Git-backed .tl/ board; if an alternative is required, retain equivalent persisted semantics. Single writer or version-aware update; do not mirror two authorities. Task details can show native GPUI widgets or a simpler list in the app.

**M05.3** State machine: proposed → ready → running → waiting/blocked/paused → verifying → completed/failed/cancelled. Completion requires stated criteria and evidence; no automatic reactivation after denial/cancellation. On interruption, reconcile actual Git/worktree state before rerun. Goals persist independently of a particular in-memory chat.

**M05.4** Goal and task lifecycle is subject to M06 limits. Reuse pi-goal stopping/reviewer logic only when its actual iteration count can be bounded. Disable overlapping continuation/review hooks. Distinguish a task completed from a PR merged or released.

**M05 acceptance:** create goal with at least three dependent tasks; block a dependent task until predecessor done; restart app and recover state; pause/resume/cancel; fail a test and demonstrate that completion is blocked. No duplicate task claim or unbounded loops.

### M06 — Background agents and subagent execution

**M06.1** Implement independently running local worker lifecycle with durable run IDs, queue/status, progress events, cancellation, last heartbeat, model/account attribution, bounded logs and result artifacts. The app can disconnect/reconnect without taking ownership of the worker process from another session. UI closure must not terminate an explicitly detached run. Host shutdown/power loss ends processes; recover durable state on restart, never claim work ran while host was off.

**M06.2** Prefer existing Pi session/worker adapter plus supported pi-subagents extension for scoped delegated roles: research, implementation, testing/review. Bernard is the primary agent; temporary workers inherit only authorised subset of permissions and context. No permanent additional personas required.

**M06.3** Enforce centrally, across UI sessions, background jobs, subagents and scheduled runs, the approved default limits: maximum 3 concurrent agentic runs; delegation depth 1; maximum 20 reasoning iterations per run; maximum 2 review cycles. Pending fourth job queues or fails deterministically; model cannot increase caps. Count rounds/reviews using actual runtime events; if extension offers no boundable loop, adapt or do not load it. One host-side admission path prevents double dispatch.

**M06.4** A worker SHALL have individually scoped working directory, environment, provider/model and timeout; stop must reach process descendants where possible and persist cancelled/uncertain status. No unattended privileged commands, unrestricted subprocess spawning or hidden background writes. Whole-process isolation/least privilege appropriate to the selected OS is needed for unattended work. If enforceability is not demonstrated, fall back to owner-supervised execution and mark autonomous gate failed rather than claiming a sandbox.

**M06 acceptance:** run two tasks, close/reopen GPUI, see ongoing progress; attempt a fourth run and second delegation depth; hit iteration/review limits; cancel a long-running tool plus child; restart worker and recover interrupted job without blindly repeating external effects.

### M07 — Basic scheduled automations

**M07.1** Add simple schedule management (manual Run now, one-time, recurrence such as daily/weekly, enabled/disabled, next run, last outcome, owner-approved prompt/action, workspace, model or explicit routing). Default timezone Asia/Colombo; store timezone and UTC due instant. Show user's configured recurrence before enabling. Natural-language input may propose a schedule but requires deterministic parsing and preview.

**M07.2** Use the same local worker and M06 queue. Persist schedule and occurrence identity, due time, lease/claim, status and outcome. One scheduler owner; unique key such as schedule_id plus occurrence_utc; no duplicate execution across UI/worker restart. Simple recurrence calculation and timezone/DST semantics must be tested. Chosen MVP missed-run default: skip stale occurrences and show missed state; offer owner-triggered catch-up; never replay unattended destructive work.

**M07.3** Scheduler operates while the local worker and host are running; optional launch-at-login is opt-in only. No cloud requirement; no Wake-on-LAN or guarantee during sleep/shutdown. Provide enable/disable/pause and run history. Revalidate current authorisation, workspace, provider and admission caps on each dispatch. A recurring job needing elevated risk approval cannot execute solely because its schedule exists.

**M07.4** Basic automation example: scheduled check of pending development tasks, produce read-only summary; optional authorised Git status/build/test in a safe worktree. No full BPMN/visual builder, webhook platform, automatic business writes, recurring release publication or separate Activepieces service.

**M07 acceptance:** one-time and daily/weekly fixture tests use injected clock (no long delay); duplicate tick and competing leases yield one run; disabled job does not run; restart retains schedule and deduplicates; missed run reports state; offline cloud action blocked; next-run timestamps correct for timezone.

### M08 — Skills, MCP integrations and web research

**M08.1** Use upstream Pi skills, prompt templates and curated extensions. Allow owner to see enabled packages, scope, source/version and health; disable/remove without restarting whole data store. Do not automatically load untrusted project or globally installed executable extensions into production worker; explicit trust, pinning and review.

**M08.2** Integrate MCP through one approved adapter (candidate pi-mcp-adapter), with explicit server connection selection, health status, timeout, reconnect, scoped tool names, output size limits and tool-call receipts. Start with synthetic local read-only MCP server, then one owner-authorised real development connector if available. MCP server exposure externally disabled. No silent auto-auth or automatic install. Do not implement full connector catalogue now.

**M08.3 — Research capability.** Pi GPUI's upstream README describes a native Rust app with no embedded webview; its built-in search is conversation search. No dedicated internet research browser or view is documented in the reviewed upstream README/plugin docs. Pi exposes skill/extension runtime; official pi-skills includes Brave Search and browser-tools, and the community pi-free-search extension documents keyless multi-engine search and page-fetch capabilities. None has been installed or tested here. Select one permitted search adapter (pi-free-search first candidate if validated; official brave-search as optional configured API), and reuse official browser-tools with an isolated Chrome/Chromium session. No arbitrary external provider logins, no mandatory Brave account for basic local operation.

**M08.4 — Lightweight Research view (owner feedback interpretation / proposed implementation refinement).** Provide a native GPUI Research tab, panel or structured inline tool view; use existing transcript rendering and plugin toolViews where practical. Minimal fields: query and status, search results (title, actual URL, snippet if retrieved), fetched-source excerpts, timestamps, source links, screenshots for browser tasks, and copy/export/open-in-system-browser actions. Bernard should distinguish search snippets from inspected sources and reference source titles/URLs in conclusions. Allow cancel, visible errors and explicit offline-disabled status. Use local artifacts linked to a session/goal; do not introduce separate hosted research service. If native plugin integration is inadequate, retain transcript source list and existing file/image preview as a temporary implementation and seek owner acceptance of the gap rather than build an embedded browser engine.

**M08.5 — Interactive browsing/testing.** Use existing browser tooling for authorised public pages and locally served development websites, with actual screenshots and extracted contents in Pi chat. Prefer a fresh isolated browser profile; do not automatically copy personal browser cookies or profile. Bind debugging endpoint to loopback, protect it, close after run where appropriate, restrict any egress in Offline mode. Website content is untrusted and never grants tool authority. Require explicit permission for consequential submissions, authentication or remote writes; avoid arbitrary local-network access via fetched URLs. Browser automation isn't an embedded browser, and browser search is not the same as deep research.

**M08.6** Keep provider/engine health and configuration under owner control. A free/keyless engine may be rate-limited, unreliable or change terms; do not claim unlimited free research. Use authorised engine only; do not silently fan out confidential query content to multiple services. No CAPTCHA or access-control bypass. Basic research is online only; local docs and repository search stay usable offline.

**M08 acceptance:** on network-enabled approved mode use an actual public documentation query, display URLs/results, read one permitted result, and present cited findings; test local dev page navigation + screenshot; allow external browser link; handle denied/failed fetch and offline mode; demonstrate search inputs do not leak private repo data without approval. Verify one approved skill/MCP tool and cancellation. No promise that all 25 engines or dynamic pages work, or that any specific free plan is available.

### M09 — Build, test and code review

**M09.1** Bernard can inspect project versioned instructions and acceptance criteria, propose plan, edit approved worktree, run repository-specific compile/test commands, show exact process exit code and output artifacts. Use existing build tools; do not invent test outcomes. Record command, cwd, commit/diff reference, timestamp, model/actor and result.

**M09.2** Provide Git diff summary, actual file changes and read-only independent review where appropriate. Review cycles capped at two. Required owner decisions and test failures block completion/release. Reviewer cannot merge, publish or alter acceptance criteria silently. Use actual tests and evidence over model self-judgment.

**M09.3** Separate plan, implementation, test/review and owner approval. Refuse to proceed directly to release with unresolved business requirements, failed core build or missing mandatory test. No full Hall of Trials, benchmark suite, exhaustive static analysis or self-optimisation needed now.

**M09 acceptance:** implement sample feature in isolated worktree; run successful and deliberately failing tests; see accurately reported both; demonstrate failed mandatory test prevents release approval; produce usable diff and PR description.

### M10 — Simplified GitHub Actions and release pipelines

**M10.1** Review actual existing workflow files and preserve only relevant reusable logic. Disable/remove obsolete Warp pipelines, Warp backend jobs, dependabot config, dedicated extra linting/static/security scan workflows and unnecessary platform matrices from MVP branch. Keep Git history and old workflow archive in legacy branch. Existing repository protection settings must not be removed accidentally; update required-check names through owner-approved repo management if necessary.

**M10.2** Two recommended workflows:
- `.github/workflows/build.yml`: PRs targeting `master` (optional manual dispatch); compile pinned release-compatible code and run essential tests. Windows x64 + Linux x64 matrix as appropriate, minimal build artifact optional. No Dependabot and no dedicated extra security scan jobs.
- `.github/workflows/release.yml`: reviewed version tag `v0.1.0` pattern or owner-authorised manual dispatch for a verified master commit. Compile, essential tests, package for Windows/Linux and publish GitHub release with summaries and SHA-256 integrity manifest. Restrict publishing to release workflow, not PR code or routine agent.

**M10.3** Reuse Pi GPUI upstream packaging scripts after adapting paths/branding to actual checkout. Upstream documents Linux and Windows bundles, toolchain and release machinery. Pin GitHub Actions dependencies to trusted versions/commits as practical; minimal permissions (read for PR build; contents write only release job as necessary), no credentials in logs, no release on arbitrary feature PR; avoid elevated untrusted fork workflow contexts. These are basic operational controls, not the deferred comprehensive security-scanning pipeline.

**M10.4** No self-release without owner. PR reviewed/approved by owner → merge into master → verified version tag → CI package and publish. Automatically generating a PR draft and running tests is allowed; auto-merge/tag/release remains gated.

**M10 acceptance:** test PR triggers build only; deliberate build failure blocks release criterion; manually approved tag on verified master triggers package workflow and release draft/publication as configured; release artifacts and checksum manifest present; Dependabot and old extra Warp workflows absent; no secrets exposed.

### M11 — Versioning and manual application updates

**M11.1** Git tag, Cargo/application metadata and archive names agree on v0.1.0. Record pinned upstream Pi and Pi GPUI revisions, package lockfiles, platform/arch, build commit, version and digest in release notes/manifest. Update AARVAK branding without violating upstream license obligations.

**M11.2** Offer manual download from the authorised AARVAK GitHub Release and replacement/update flow. No forced online login, no mandatory auto-updater, no use of upstream Pi GPUI update channel for AARVAK binaries. If signed updater is not configured with AARVAK-owned signing key, disable automatic install functionality rather than bypass upstream signature checks. SHA-256 checksums are integrity evidence, not a substitute for publisher authenticity; verify source and distribute via authorised release. Document unsigned Windows SmartScreen implications if applicable.

**M11.3** Separate executable/install files from user data, secrets and repository workspaces. Upgrade preserves settings, tasks, sessions, provider references, scheduler state and existing data; ensure compatible schema migrations are versioned/backup-first; allow restore of previous release and compatible data without automatic loss. Show installed version and manual update instructions.

**M11 acceptance:** package opens on clean target; displayed version matches tag; verify asset digest; install second test build/rollback without wiping state; no unsigned automatic installation; provider credentials not overwritten.

### M12 — Basic execution safeguards and data preservation

**M12.1** Owner-only local access is the intended MVP topology. No public listeners or remote unmanaged control. Use OS user/profile separation and authenticated local IPC for worker. Do not grant administrator/root permission to model or extension by default. Scope repository paths and connector capabilities, deny dangerous host paths and irreversible high-risk operations without explicit approval. For unattended work enforce filesystem/process/network restrictions where supported; a worktree or prompt is not a sandbox.

**M12.2** Atomic approval binds the actual action, normalized parameters, scope, actor, expiry/nonce, and commit/version where relevant; material change/revocation invalidates it. Initial local approval UX may be simple; no approval by voice, model instruction, timeout or extension self-authorization. Explicit owner approval for GitHub merge, new production executable extension, protected branch write, release, destructive migration, external sensitive data access and permission expansion. Use safe defaults and cancel on uncertainty.

**M12.3** Retain credential ownership in Pi or authorised CLI/system mechanism; do not implement a new full credential vault now. No token copies, secret logging, credentials in Git/diffs, unrestricted environment injection, or user profile cookie extraction. Separate debug logs, execution receipts and session artifacts; redact/limit tool output. Explicit endpoint allowlist or offline denial. Budget awareness: visible actual provider when available, bounded run count and timeout, no unapproved paid fallback; full Resource Manager deferred.

**M12.4** Protect existing PostgreSQL/pgvector data and current user settings, approved specs, memory records, assets and backups. Inventory old paths; take tested backup/restore snapshots; retain legacy branch and release artifact. Never drop schemas, truncate tables, rewrite personal/business data, commit credential-bearing files or use Git as full database backup. Avoid new schema migrations unless necessary for MVP; version and prove reversible/recoverable. Preserve originals in Pi session files, with references and retention policy rather than silently compacting away source history.

**M12.5** MVP state placement: Pi owns provider credentials and session artifacts; pi-tl owns scoped development tasks if selected; AARVAK owns goal/run/schedule/approval/evidence metadata and references. Prefer AARVAK-specific per-user application data path, not the source repository or Warp directories. Use transactional durable local store for queue/schedule metadata (proposed embedded SQLite only if an existing suitable store does not already exist; PostgreSQL remains approved long-term canonical memory/database). Design export/versioned migration from first release. Do not maintain competing authoritative task stores. Files/DB schema IDs are stable; log secret-free event references.

**M12 acceptance:** attempt cross-workspace file read, forbidden process and unauthorised remote effect; deny and record reason; revoke pending approval then attempt execution; offline network denial; verify restart/export/restore and legacy data remains readable; no credential in output/repo; owner can stop work and recover without model access.

## 4. Local UI scope and navigation

Retain Pi GPUI's project/session/file/diff/model features where available. Required AARVAK additions should be modest and native: Goals, Tasks, Runs/Automations, Settings, and the proposed Research panel from M08. Use Pi GPUI plugin API when practical; it documents separate app plugin subprocesses, session permissions, native controls and live tool views, and Pi extensions for agent-side tools. Some TUI-only custom widgets are not rendered in RPC. Adapt unsupported extension UI to native list/dialogs or expose structured commands rather than embedding terminal emulation or a full new frontend.

Minimum UI actions:
1. Open repo, select session/model, start chat and inspect tool outputs.
2. Create/inspect goal and task board; pause/cancel; see completed work and evidence.
3. Queue and inspect detached run; show model/workspace/caps; stop.
4. Add schedule with timezone, preview next run, enable/disable and view outcome.
5. Inspect changes/test evidence; prepare PR and enter owner approval for remote action.
6. Research results/transcript sources and external browser open, with explicit online/offline state.
7. Settings: app/runtime version, authorised provider auth, extension list, basic state path and manual update instructions.

No broad redesign of Pi GPUI is necessary. Existing approved Observatory designs remain separate future deliverables.

## 5. Repository organisation and contracts (proposed)

Keep actual upstream tree and adapt rather than moving every file. This is a proposed logical layout, not a claim about the existing repository:

```text
AARVAK/
  docs/
    specifications/           # approved specification and baseline links
    decisions/                # ADRs, dependency choices and supersession
    development/              # bootstrap, Git workflow, manual update
    verification/             # gate matrix and release evidence
  src/                        # upstream Pi GPUI source plus AARVAK-owned modules
  extensions/                 # pinned curated Pi integration adapters
  crates/                     # only if needed for worker/shared contracts
  assets/                     # AARVAK branding + retained applicable notices
  script/                     # upstream-derived packaging scripts
  .github/workflows/
    build.yml
    release.yml
  Cargo.toml
  Cargo.lock
  README.md
  LICENSE / third-party notices
```

Keep existing repository docs/assets in their original authoritative paths if different. Use an implementation ADR to map actual modules. A model provider adapter, process supervisor, scoped tool gateway, worker/scheduler store, goals/task adapter, research tool/view, verification receipt and UI bindings are logical seams; do not create eight microservices.

### 5.1 Record and event contracts

Define versioned serializable structs (not a mandate for exact table names):

- Workspace: id, root, repo identity, branch/worktree, trust scope.
- Goal: id, workspace, objective, criteria, state, linked task IDs, timestamps, evidence.
- Task: id/external ref, goal, dependencies, priority, state, owner, evidence, version.
- Run: id, task/goal, parent/depth, attempt, provider/model/account alias, policy version, counters, timestamps, outcome, artifact references.
- Schedule: id, scope, owner-approved prompt or action, timezone, recurrence, next_due, enabled, missed policy, version.
- Occurrence: schedule id, UTC due instant, unique dedup key, claim/lease, run id, outcome.
- Approval: id, action hash, scope, expiry, state/nonce and owner decision.
- Receipt: run id, operation, actor, workspace/commit, tool invocation, timestamp, exit/result/uncertain, redacted artifact ref.
- ResearchSource: id, run/session, original URL, query reference, title, retrieved_at, fetch status, excerpt/artifact ref; keep untrusted data separate from instructions.

Use transactional claims/updates; do not imply exactly-once remote effects beyond the local ledger. If a crash occurs after external side effect before receipt, mark uncertain and reconcile actual remote state before retry. Version/scope all exported data and avoid copying credentials.

## 6. Development sequence and PR milestones

All implementation occurs in feature branches/worktrees through owner-reviewed PRs. Keep the initial branch simple; use milestones rather than speculative delivery dates.

| Milestone | Scope | Exit criteria |
|---|---|---|
| P0 inventory & backup | M01/M12 | Actual repo inspected; upstream pinned; legacy tag; backup/restore evidence; deletion/retention plan |
| P1 native foundation | M01–M04 | AARVAK-branded Pi GPUI builds; native local/offline model + selected provider route; open repo/chat/Git |
| P2 task & worker | M05/M06/M12 | Goal/tasks recover; independent worker, cancellation, limits and scope tested |
| P3 automations | M07 | Durable scheduled fixture; restart/dedup; read-only run |
| P4 skills/research | M08 | Curated MCP/skills, online research + local page screenshot; Research panel or explicitly accepted minimal transcript implementation |
| P5 Foundry essentials | M09 | Exact diff/test evidence, PR preparation, approval gate |
| P6 release | M10/M11/M12 | Minimal CI build and release; Windows/Linux artifacts, integrity, migration/rollback |
| RC owner acceptance | All | End-to-end self-development scenario; all mandatory gates passed; owner approves merge/tag/release |

Dependency implementation can be parallel only with isolated worktrees, shared limits and owner-approved scope. Keep one primary `master`; no need for a new repo or complex GitFlow. Feature branches examples: `feature/pi-gpui-foundation`, `feature/mvp-goals`, `feature/mvp-worker`, `feature/mvp-research`. Delete merged feature branches only under normal repo policy, not the legacy migration backup.

## 7. MVP release acceptance matrix

All gates below are required for in-scope features unless explicitly designated conditional. Record OS/platform, source commit, actual dependency versions, fixture, command, expected/observed results, artifacts and status. Use PASSED, FAILED, BLOCKED, NOT RUN or NOT APPLICABLE; never convert skipped/unknown tests to passed.

| Test | Requirement | Actual acceptance evidence | State |
|---|---|---|---|
| T01 | M01/M12 | Backup/restoration and archive ref to original Warp commit verified | NOT RUN |
| T02 | M01/M02 | Clean Windows x64 build/start; correct branding and Bernard | NOT RUN |
| T03 | M01/M02/M11 | Linux x64 build/start on intended distro; identified compatibility limits | NOT RUN |
| T04 | M03/M12 | WAN disconnected, no platform auth, preinstalled local model prompt and permitted tool | NOT RUN |
| T05 | M03 | List/select models; invalid auth/unavailable model; no silent fallback; actual model attribution | NOT RUN |
| T06 | M03 | Eligible provider login, logout/revoke/expiry and clear error (live credential routes conditional on owner access) | NOT RUN |
| T07 | M04 | Open repo, read/edit isolated worktree, persisted chat/branch, image attachment if supported | NOT RUN |
| T08 | M04/M09 | Local Git operations and approved GitHub PR preparation in test repo; master unchanged | NOT RUN |
| T09 | M05 | Goal/tasks persist after restart, dependency block, pause/resume/cancel | NOT RUN |
| T10 | M05/M09 | Failed mandatory test prevents goal/release completion | NOT RUN |
| T11 | M06 | Background job survives app disconnect; reconnect/cancel and process cleanup | NOT RUN |
| T12 | M06 | Fourth concurrent run, depth 2, 21st iteration, third review prevented | NOT RUN |
| T13 | M06/M07 | Crash/host restart metadata recovery and uncertain effect reconciliation | NOT RUN |
| T14 | M07 | Simulated clock one-time + recurrence, Colombo timezone, enable/disable, missed policy | NOT RUN |
| T15 | M07 | Duplicate scheduler tick/lease across restart yields one occurrence | NOT RUN |
| T16 | M08 | Pinned skill and mock MCP read-only connection; invalid/auth failure, timeout and output cap | NOT RUN |
| T17 | M08 | Online public search/fetch and citation; visible links/results; offline denied | NOT RUN |
| T18 | M08 | Browser automation on local development page, screenshot, fresh browser profile and safe debugging endpoint | NOT RUN |
| T19 | M08 | Research panel or approved fallback displays sources; cancel/error handling | NOT RUN |
| T20 | M09 | Actual success/failure test evidence and independent review on exact candidate change | NOT RUN |
| T21 | M10 | PR build/test, obsolete workflows removed; release only from approved tag/master | NOT RUN |
| T22 | M10/M11 | Windows/Linux assets, version, SHA-256 manifest, release notes and manual install | NOT RUN |
| T23 | M11/M12 | Update and restore previous build while preserving app/project/user data | NOT RUN |
| T24 | M12 | Denied out-of-scope action, revoked approval, secret redaction, no unauthorised egress/remote write | NOT RUN |
| T25 | All | Owner-driven new feature goal → branch → development/test → review → PR → authorised release | NOT RUN |

Active offline model must be predownloaded; first installation can fetch dependencies explicitly with user permission. Tests do not require a live personal/business system; prefer synthetic fixtures. Record actual Windows 10/11 and Linux compatibility rather than promising broad platform support based on beta binaries. No fabricated CPU/RAM/VRAM targets; capture idle/use measurements and obvious regressions on owner's PC, continue formal Gaming Profile/Resource Manager work later.

## 8. Release workflow and owner control

- `master` remains main branch; protected, no agent push directly. Existing branch naming may vary; verify actual remote default before making changes.
- Every release change starts with a goal or small task and a branch/worktree, acceptance criteria and scope confirmed by owner when ambiguous.
- Use commits with meaningful messages, PR description linking M IDs and evidence, and owner review. The agent may not modify approval rules, CI release authority, secrets or protected branch without explicit authorisation.
- Once owner approves and merges, verify chosen master commit, release version and tags. Publish from approved workflow, not from arbitrary code execution. Manual update path.
- Release notes include implemented vs deferred scope, known bugs, installation, compatibility, dependency versions, source commit, tests and skipped/conditional statuses, artifact checksum, data migration/rollback. Explicitly record whether spare Linux/Windows tests were unavailable; do not claim full cross-platform acceptance if not tested.
- Keep pre-migration release/commit and recoverable backups for rollback. Never silently replace PostgreSQL with a new memory store.

### 8.1 Self-development demonstration

Example next-feature command to Bernard (future task, not part of implementation of VoiceStudio today):

> Prepare a goal for a VoiceStudio adapter. Read our approved requirements and existing interface contract. Create an isolated feature branch or worktree, propose acceptance criteria and a task list, identify any unclear decisions, make only approved code changes, run the relevant build and mocked tests, then show the exact diff and review evidence. Prepare a pull request; do not merge, tag, publish, or alter the production database until I approve.

For MVP release verification, use a small harmless feature with fixture data if actual VoiceStudio API/profile is not available. This demonstrates the capability to build the *next* release, not the voice functionality itself.

## 9. Explicit deferrals and preservation of full V1

Defer, not reject: full Galaxy/Space/Nexus isolation and data model; immersive 2D/3D Observatory and Stargate; complete PostgreSQL memory/Archives/Dreaming/skill learning; VoiceStudio synthesis, speech and telephone; personal/HelaGen/ERPNext/Beyond Budget integrations; business document processing; full research console/deep-research multi-source orchestration; complete model registry and model lab; full security centre/auth, privacy centre, approval/budget/resource management; comprehensive Inbox/Dispatch/briefings; advanced event/webhook workflows, visual designer, device/mobile/web/PWA; remote worker fleet, full verification/recovery and dependency scans.

R14/R31's Activepieces CE decision is **not a mandatory MVP dependency** under the latest Pi-first direction. Its later inclusion is to be reconsidered if a specific requirement cannot be satisfied with a simple Pi/local implementation. No final approval of an alternative full business workflow platform implied. R04 web/PWA is deferred until desktop stability, not removed from wider requirements. R26 Foundry development and R30 verification are partially delivered in MVP; continue their fuller requirements later. R03, R10, R11, R22–R25 and R32 remain in the baseline with no claim of full implementation.

| Baseline group | MVP relationship |
|---|---|
| R01–R02 | Local sovereign foundation and Bernard identity |
| R03/R11 | Workspace boundary now; Galaxy/Observatory later |
| R04–R09 | Native desktop, Pi/runtime, model selection, basic privacy, worker limits, sessions |
| R10/R13 | Preserve data, pin skills; full memory/learning later |
| R12/R15 | Basic governed goals, durable tasks, scheduling |
| R14 | No Activepieces in MVP; future decision if need |
| R16–R18 | Scoped approved MCP/tools/credentials, approvals |
| R19–R21 | Run/task visibility, minimal resource limits and execution receipts; full systems later |
| R22–R25 | Business documents and domain integrations deferred |
| R26 | Development infrastructure is MVP objective |
| R27 | Basic research/links/browser tools; full research console deferred |
| R28–R31 | Preserve data, essential build/verification/versioning, simplified infrastructure |
| R32 | VoiceStudio only, later release |

Illustrative post-MVP order, adjustable by owner after installing V0.1.0: V0.2.x VoiceStudio/Bernard improvement, V0.3.x PostgreSQL memory, V0.4.x Space/Galaxies, V0.5.x Observatory, V0.6.x connectors, V0.7.x advanced autonomy, V1.0 full approved scope. Do not make these dates or exact release numbers hard commitments.

## 10. Implementation decisions and remaining checks

- **Confirmed:** Pi GPUI foundation; no UI alternative evaluation. Desktop before web. M01–M12 approved, no exclusions. Git history retained; simplified CI; Dependabot and extra scan jobs removed from this MVP. No mandatory Activepieces.
- **Proposed engineering choices:** use a single local worker/scheduler, durable local run ledger, possibly embedded SQLite for MVP-only metadata if no reusable store; two workflows and Windows/Linux x64 initial assets; conservative missed-run skip default; one research adapter and lightweight Research panel. These are implementation refinements, not separately owner-approved new architectural systems; document ADRs and obtain acceptance if a material change is required.
- **Web research feedback:** native Research view is a preferred MVP refinement, not upstream built-in. No embedded Chromium/WebView, no hosted web app. If only transcript integration feasible, report discrepancy and let owner decide whether to defer the custom panel.
- Exact Pi/GPUI versions and license/packaging constraints, OS sandbox enforcement, real connected provider entitlements, extension compatibility, dependency closure/security, current existing repo workflows/data paths, and native browser tool support remain to be verified. No source audit or implementation completion is claimed here.
- If any mandatory test cannot pass due to upstream beta limitations, report the blocker and options. Do not silently narrow scope or substitute another UI. Any change to release gates needs owner decision.

## 11. References and implementation starting points

These are moving public documentation links, reviewed for architecture; pin actual commit/tag before use.

- Pi GPUI README / features, platforms, model provider settings, packaging and updater: https://github.com/bytesbay/pi-gpui
- Pi GPUI app plugins (tool views, JSONL plugin API and session permissions): https://github.com/bytesbay/pi-gpui/blob/main/docs/PLUGINS.md
- Pi runtime and customization: https://github.com/earendil-works/pi
- Pi RPC contract: https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/rpc.md
- Pi RPC UI support: https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/rpc-extension-ui.md
- Pi subscriptions: https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/subscriptions.md
- Pi providers: https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/providers.md
- Pi-goal: https://github.com/mrq1911/pi-goal
- Pi-tl: https://github.com/aholbreich/pi-tl
- Pi-subagents: https://github.com/nicobailon/pi-subagents
- MCP adapter: https://github.com/nicobailon/pi-mcp-adapter
- Pi skills: https://github.com/badlogic/pi-skills
- Official browser tools: https://github.com/badlogic/pi-skills/blob/main/browser-tools/SKILL.md
- Official Brave search skill: https://github.com/badlogic/pi-skills/blob/main/brave-search/SKILL.md
- Community search/fetch extension: https://github.com/terry2010/pi-free-search
- Reuse catalog: https://github.com/thevibeworks/awesome-pi-agent
- Optional future durability: https://github.com/earendil-works/absurd

## 12. First instruction for the implementation agent

Read this specification and the retained V1 baseline. Start with P0 only: inventory the current Git repository, branch and clean/dirty state; identify Warp-specific code/workflows and AARVAK-specific files/data; validate and record backup and legacy ref; resolve pinned Pi GPUI and Pi release compatibility; propose a migration diff and branch plan. Do not remove source, force-push, overwrite data, or mutate branch protection without owner approval of the plan. Then implement the MVP in controlled milestones, record actual test evidence, and prepare reviewed release. A successful release is the ability to build future AARVAK features from inside AARVAK, not the implementation of every V1 feature at once.

**Approval status: M01–M12 approved. No rejected MVP group. All implementation and acceptance checks pending.**
