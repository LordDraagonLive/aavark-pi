# AARVAK — Pi ecosystem dependency reuse and architecture audit

**Date:** 25 December 2026 (Asia/Colombo)  
**Status:** Architecture recommendation and pre-implementation screening; not production acceptance  
**Scope:** Approved R01–R20, all 40 consolidated requirement groups; compatibility with R21–R32 and the original feature-by-feature release strategy.  
**Primary catalog:** https://github.com/thevibeworks/awesome-pi-agent

## Executive decision

**Retain upstream Pi. Do not fork Warp and do not select a replacement all-in-one application as the authority for AARVAK.** Build a small AARVAK-owned core and an independently replaceable client. Start with a native Pi RPC proof of concept; evaluate Pi GPUI against Pi Desktop and PiChamber, and retain Appello as a Windows-first reference. Pi GPUI is still a strong first candidate, but its own documented Windows and Linux beta test coverage prevents declaring it the winner. The approved responsive web/PWA requirement is mandatory even if an initial native client is selected.

The most valuable incremental reuse candidates are pi-tl (development-only task board), pi-goal (bounded goal loop), pi-subagents (delegation), pi-mcp-adapter (MCP), pi-binder (development evidence), and potentially Absurd (durability if the simple PostgreSQL queue is insufficient). They do not replace the AARVAK canonical task/goal database, approval and risk engine, execution boundary, privacy controls or resource budgets. Activepieces CE remains the approved business workflow engine. VoiceStudio remains the approved voice provider. Keep development tooling isolated from personal and business data.

**No dependency is newly approved by this report.** Only the user can promote a new production dependency, a new executable skill, or a material architecture change. Retain all approved feature requirements rather than deleting them because an external project implements a subset.

### Evidence and coverage

- The actual saved [AARVAK-Baseline-v1.0.md](https://chatgpt.com/library?file_id=libfile_c7e76978db288191ad8f563a24fbe3fe&account_id=personal) was retrieved in full (327 lines), as was [AARVAK-Traceability-v1.0.json](https://chatgpt.com/library?file_id=libfile_e770504432948191a09825a10967aab7&account_id=personal) (834 lines, 64 groups). The baseline says R01–R32 and 20 architecture amendments were approved. It is a consolidated baseline, not the verbatim entire original discussion. Three newer saved research objects (Repository-Ready Specification, Technical Specification and Roadmap, System Reconstruction and Decision Record) were located but their content was not retrievable by the file-reader. Consequently this audit cannot certify every detail of those later documents or unresolved discussion. The full retrieved baseline is controlling for this audit; conflicts require owner confirmation.
- **S** = individual source file or manifest inspected through public GitHub page; **D** = repository README, official documentation, top-level tree, or published metadata inspected (not a code audit); **C** = catalog-level screening only; **U** = unverified/inaccessible. **T** = executed test (none in this audit). License label is the repository's published top-level license or manifest, not transitive legal clearance. The catalog itself is CC0; its listed projects are not automatically CC0.
- Public GitHub retrieval exposed many READMEs and selected files, but direct-tree and raw-source requests for several repositories failed. No complete checkout or immutable commit pin, vulnerability scan, dependency tree resolution, build, login, or runtime isolation test was performed. Do not interpret this report as security certification, complete source-code review, OS test, or tested performance. Use the source map and proof-of-concept gates below to finish acceptance. This is a broad screening with targeted source/manifest checks, not a claim of a fully completed source audit of 176 entries.
- Maturity is a signal from publicly displayed project history and documentation, not reliability; figures are snapshots, may differ by cached result, and have no implied date precision beyond retrieval. No estimates of development savings are asserted as measurements.

## 1. Decisions, priorities, and alternatives

| Priority | Project / dependency | Decision | Why / limit |
|---|---|---|---|
| P0 | Upstream Pi | Retain, pin official release | Existing R05 decision; provider APIs, SDK, RPC, extensions, sessions |
| P0 | PostgreSQL + pgvector | Retain | Authoritative Galaxy-scoped persistence; not replaced by Git/Markdown memory or Pi JSONL |
| P0 | One UI, after bake-off | Evaluate Pi GPUI, Pi Desktop, PiChamber | No mandatory platform account; web/PWA still required |
| P0 | AARVAK Core + Execution Gateway | Build | Owner policies, state and effect enforcement; worker sandbox |
| P0 | Git + worktrees | Retain | Code isolation and incremental feature branches; worktree is NOT a security sandbox |
| P0/pilot | pi-tl | Development-only, optional | Git-native task board gives immediate practical value without a new service |
| P1/pilot | pi-goal | Adapt behind bounded budget | Avoid unbounded loop and same-model completion assertions |
| P1/pilot | pi-mcp-adapter | Adapt in worker | Lazy connection and embedding; gate every call, not merely the wrapper tool |
| P1/pilot | pi-subagents | Adapt only scoped delegation | Existing runtime functions, but inherit central caps; no direct spawning bypass |
| P1 | Activepieces CE | Retain for R14 | Do not substitute Absurd, Task Factory, or OMP routines for the approved workflow manager |
| P1 | nono or isolated container/VM | Evaluate on Windows/WSL2 and Linux | Whole-process restrictions; nono WSL2 is not native Windows enforcement |
| P2 | Absurd | Optional durable execution library | First prove native SQL job/outbox adequate; introduce only if recovery semantics justify it |
| P2 | pi-binder | Development-only trial | Evidence and decisions visible across long coding sessions |
| P2 | pi-hermes-memory / Rho / memory-workbench | Selective adapters/reference | Do not create three competing memory systems |
| P2 | pi-acp | Optional editor interface | Not required for core or integrated IDE (R26 explicitly excludes integrated IDE) |
| P2 | VoiceStudio | Retain, separate worker | No new TTS provider, optional voice-input experiments only through approved decision |
| P3 | Task Factory, Appello, OMP Deck, PiBot, piclaw | Reference or development trial | Duplicated state, governance and architecture; no wholesale adoption |

### 1.1 UI bake-off (Windows 11 primary; Windows 10 compatibility requested; Linux Nobara/CachyOS secondary)

| Candidate | Verified project-level evidence | Risks and decision |
|---|---|---|
| [Pi GPUI](https://github.com/bytesbay/pi-gpui) | MIT; Rust/GPUI, native, no webview, own Pi subprocesses over RPC, bridge for tree; 304 stars/296 commits in retrieved root; released Windows and Linux archives | Windows binaries unsigned, docs report only startup tested on Win10/11, update not tested on real release. Linux docs indicate limited Ubuntu ARM64 VM test, Vulkan/glibc requirements. UI is not inherently a daemon, web/PWA or access boundary. First native experiment, not final sole UI. |
| [Pi Desktop](https://github.com/gustavonline/pi-desktop) | MIT; Rust/Tauri + Lit; multi-session extension-first shell; documented Win/Linux/macOS release artifacts; 155 stars/274 commits | WebView/native shell fits an existing web frontend; inspect broad fs/shell Tauri capabilities and runtime ownership; local PWA service still separate. Serious alternate candidate. |
| [PiChamber](https://github.com/RyderAsKing/PiChamber) | MIT; native desktop distribution, Bun server, in-process session daemon on desktop, extension UI surfaces and browser access; manifest v1.1.4, Node >=22.19.0; 212 stars/4186 commits | More complete multi-device starting point; bundled runtime and Bun/server lifecycle, auth boundary, session ownership and transport require inspection. Test as alternative, especially if browser parity is a release-critical consideration. |
| [Appello Harness](https://github.com/Darktenebr01/appello-harness) | MIT displayed; Windows WebView2 installation, web/phone bridge, local model discovery and advertised background jobs, goals, to-dos and schedules; 0 stars/80 commits, self-described early beta | Bundled installer writes to user Pi and skill directories and preserves credentials; inspect manifest signatures, bridge auth and child process ownership. Linux support unproven. Do not execute installer in owner home; use VM. Source server.mjs and package.json fetch failed. Reference-first. |
| [PiBot](https://github.com/pibotspace/PiBot) | Local-first agent coordination/approvals and multiple harnesses advertised | Scope and integration breadth may be useful, but avoid duplicate agent/team approval and external remote access. Compare only if UI candidates fail. |
| [piclaw](https://github.com/rcarmo/piclaw) | MIT, local web environment, runtime/supervisor split, sizeable history | Higher scope and migrations; reference for service lifecycle, no wholesale substitution. |
| [Pi^n](https://github.com/zhexusun10/Pi-n) | Pi-based workbench and Rust scheduling advertised | Engineering-focused; benchmark claims unverified. Inspect scheduler/worktree concepts, not core. |
| Warp client | Previous login concern; concrete separation required | Do not make Warp a runtime prerequisite; optional IDE/terminal for development. Running Pi independently in terminal is viable; native Warp UI replacement and cloud workflows are a different engineering project. |

**Decision rule:** AARVAK API must own the task, session, provider and approval state. Prefer the candidate requiring the fewest invasive upstream changes to target that API rather than launch unrestricted Pi from its GUI. If neither can consume centrally owned sessions without a deep fork, build the small existing AARVAK web/Tauri shell against Rust Core and use Pi GPUI only as development/diagnostics. A single UI client need not be built in Rust end to end; Rust service + static/TypeScript web UI is a valid option. No integrated IDE is added to The Foundry.

## 2. Upstream Pi and model providers (R05–R07)

### 2.1 Source and protocol

Primary source: [upstream Pi monorepo](https://github.com/earendil-works/pi), [RPC docs](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/rpc.md), [provider docs](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/providers.md), [AI package README](https://github.com/earendil-works/pi/blob/main/packages/ai/README.md), [subscription guide](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/subscriptions.md), [RPC UI contract](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/rpc-extension-ui.md).

- MIT upstream; monorepo packages include pi-ai (provider substrate), pi-agent-core (agent loop), pi-tui and coding-agent (session/harness/CLI). Reuse official packages or official binary; don't rewrite runtime in Rust. Pin one current compatible release and checksum; restored old extensions may use @mariozechner rather than the current @earendil-works package scope.
- RPC is JSONL process IPC, not a security protocol. Request IDs correlate responses (stdout), events are separate, stderr is diagnostics; implement bounded backpressure and continuous event consumption. Prompt acceptance is not task completion; current docs distinguish agent_end from agent_settled. Close stdin for graceful shutdown, set deadline, kill process tree if necessary; reconcile before retry.
- Test get_available_models / set_model / get_state / get_messages / abort and exact installed protocol. A model picker displays only authorised and currently usable models. Core rechecks permission/budget on every run and model change. Do not trust a UI model ID or agent-requested switch. Preserve actual model and account per invocation, not just selected display name.
- Extensions have access to runtime events and tools. RPC UI supports structured request/response dialogs; custom TUI overlays are unsupported or degraded. A UI package loading as extension does not prove the feature will render under GPUI, SDK or headless mode. In a headless approval case default deny; no timeout-based approval.
- Core owns durable task/session records and preserved originals; Pi files are runtime artifacts, scoped per Galaxy/run, never a global cross-Galaxy source. Set controlled worker directories and minimal environment. Validate installed-version options and prevent user/project package auto-loading in production.

### 2.2 Provider routes and sovereignty

| Provider path | Current documented Pi integration | Login or network | Recommendation / acceptance |
|---|---|---|---|
| Ollama, LM Studio, vLLM, compatible llama.cpp | OpenAI-compatible endpoint; optional pi-llama-cpp | Local loopback/LAN only; no external account if server and weights local | First mandatory offline test, discovery and fixed custom model; block egress and verify tool output |
| OpenAI API | API key | Cloud and usage billing | Optional, explicitly enabled; no silent fallback |
| ChatGPT plan sign-in / Codex | Current official Pi subscriptions guide distinguishes openai (sign in with ChatGPT) and openai-codex (Codex account); separate model catalogs and usage limits | Provider auth and service availability; eligible plan/limits | Test owner's Plus account via supported official client; no assumption of full ChatGPT app features or all models |
| Copilot | Provider OAuth documented; upstream also lists COPILOT_GITHUB_TOKEN | GitHub account and plan | Test actual account models, policy and expiry; distinguish model catalog from permitted entitlements |
| Anthropic | API key/credential; current upstream subscriptions table does not list Claude Pro/Max; older documentation/third-party bridges are not sufficient to establish current support | Cloud, possible separate usage charges | Prefer authorised API; never assume Claude plan equals free third-party inference |
| Gemini / Vertex | API key or cloud credentials | Cloud | Supported API; no assumption free Gemini consumer plan can be used |
| Google AI Ultra sign-in | Upstream specifically states its OAuth client is approved for Pi only | Cloud OAuth | Inspect packages/coding-agent/src/core/client-identity.ts; forks/other apps need own registered client, not Pi identity reuse. Test unmodified Pi invocation only within provider permission. |
| Azure OpenAI | Upstream docs list azure provider (older ID azure-openai-responses) | Cloud identity, endpoint | Later; pin schema/version, no hard-coded old provider ID |
| OpenRouter, DeepSeek, Mistral, Groq, xAI etc. | Upstream catalog/API routes | Cloud key/eligible subscription | Optional; separate plan/usage budgets and provider clearance |
| pi-antigravity-native, meridian, pi-anthropic-auth | Community bridges | External auth/services and possibly client dependencies | Do not install initially; provider authorisation and billing first. No spoofing official clients or credential sharing. |
| Custom endpoint or provider extension | Pi supports compatible APIs and provider extension route | Varies | Register only after schema/tool/vision/reasoning health checks and owner approval. |

**Important distinction:** provider support ≠ permission to use subscription ≠ model availability ≠ agent compatibility. Some models support tools, others only chat. Catalog lists may update from pi.dev; pin offline model records and record freshness, disable update checks or enforce egress block. Official Pi README explicitly describes Google OAuth client approval for Pi alone. The current upstream subscriptions guide also distinguishes ChatGPT sign-in (openai) from Codex (openai-codex), with separate eligibility and model access. This updates earlier conversation assumptions. OAuth credentials in auth.json or environment are secrets, not shareable across Galaxies by copying them. Credential broker injects only the allowed provider secret into a confined worker. A model-only worker must not be able to obtain ERPNext or Git credentials.

### 2.3 Practical model selection UI

1. Model Registry stores provider identifier, model identifier, account alias, endpoint, capability flags, classification allowance, cost estimate, actual quota and last health timestamp.
2. Core filters models by operating mode, role, tool support, task pin and budget. In Offline, show cached catalog and installed local endpoints only; unconfigured local model is not auto-downloaded.
3. Ask official Pi adapter for configured model list; intersect by provider/model, validate endpoint network route and account eligibility. Allow offline/manual model registration with validation.
4. UI displays status (available, expired, unavailable, not authorised, unknown quota), actual plan/charge class and supported reasoning effort. Authentication initiated in owner-controlled UI, not as model tool. Cancel and logout/revoke flows must be explicit.
5. Assisted default; automatic routing only under approved policy. Changing a pinned model requires explicit scope or authorised fallback; no automatic cost escalation. Keep model/account version and actual token/usage receipts on every request.

## 3. Detailed integration candidate dossiers

Source file path is verified only where marked S; directory/tree or documented path is D; exact implementation module below that path should be validated on checkout, not invented.

### 3.1 Always-on, goals, tasks, orchestration

| Project | Evidence / published license and maturity | Reusable seam | Remaining gap and deployment |
|---|---|---|---|
| [Rho](https://github.com/mikeyobrien/rho) | S manifest (cached v0.1.12 MIT; old @mariozechner peers), D 380 stars/459 commits | brain/, extensions/, tasker/, cli/, web/, configs/; inspect heartbeat, memory persistence, tasker and process supervision | tmux-oriented Linux/macOS/Android; native Windows unestablished. Use heartbeat concepts inside central scheduler, not a second daemon/memory authority. Test WSL2, adaptation to current Pi package scope. |
| [pi-goal](https://github.com/mrq1911/pi-goal) | S package.json v0.2.0 MIT; Node >=22.18; dev Pi 1.5.2, wildcard peers; D 2 commits | src/, test/, session-branch goal lifecycle, reviewer/stop logic | Same model reviewer, documented loop can run up to 50 rounds. AARVAK max 20 reasoning iterations and 2 reviews, independent reviewer authorised, persistent global goal ID; no auto restart after approval denial. Adapt; do not enable globally. |
| [pi-tl](https://github.com/aholbreich/pi-tl) | S package.json v1.4.0 MIT, wildcard Pi peer range; D 3 stars/146 commits | src/, tests/, features/, .tl/ task data, claim/update functions | Great for development repository, Git-backed offline. Task merge/claim races and TUI compatibility need tests. Never make Git personal/financial task authority. Single writer or CAS; AARVAK references external task ID. |
| [Task Factory](https://github.com/patleeman/task-factory) | D README MIT, 61 stars/292 commits; queue, plans, lanes, human reviews, REST/WebSocket, cost | Workspace queue and plan state, execution/pre/post skills, review lanes, REST event contract | Explicitly no sandbox; executes with local user permissions; post hoc human review is not approval. Development-only VM with restricted credentials; adapt queue semantics rather than deploy supervisor in production. |
| [Absurd](https://github.com/earendil-works/absurd) | D Apache-2.0, 2.6k stars/326 commits; PostgreSQL durable execution, experimental phrasing | sql/, sdks/, docs/, tests/, absurdctl; trial step checkpoint, wait/recovery | Not a scheduler/visual workflow, permissions or exactly-once external effects solution. Linux/WSL2 SQL runtime; verify native clients. Do not duplicate canonical queue; compare native PostgreSQL/outbox first. |
| [Elflodge](https://github.com/elflodge/elflodge) | D MIT, 12 stars/358 commits | apps/, packages/, examples/, job API and structured outputs | Designed for unattended parallel workload; inappropriate defaults for cap=3; verify isolation claim and no external task service. Defer. |
| [Orbi](https://github.com/orbi-build/orbi) | D AGPL-3.0, autonomous issue-to-release | Plan/independent review/CI pipeline concepts | Auto merge/tag conflicts with production approval; no software-factory dependency or AGPL fork required. Reference only. |
| [pi-binder](https://github.com/andykog/pi-binder) | D MIT, 62 stars/45 commits; documented src/index.ts and event files | events.jsonl, manifest.json, artifacts/, viewer | Development evidence, not immutable central audit; files include sensitive content. Gate selection, retain provenance, respect R21 and R28 retention. |
| [pi-coding-harness](https://github.com/0xZeus1111/pi-coding-harness) | D MIT, 6 stars/174 commits; deterministic verify concept | scripts/, tools/, tests/; verification template | Offline missing package can degrade to self-review; AARVAK never credits absent mandatory independent verification. Reference / adapt test templates. |

AARVAK should implement one canonical state machine: Proposed → Ready → Running → Waiting for approval / Blocked / Paused → Verifying → Completed or Failed/Cancelled. Goal records are persistent across sessions and models. Each run has immutable version set, policy version, model/account, budget reservation, deadline, parent ID, scope and attempt; each tool effect has idempotency key and receipt. pi-tl is a local dev projection; no bidirectional task mutation without version checks. Goal loops are subordinate to scheduler; goal end is not independent verification.

### 3.2 Memory, context and learning

| Project | Source/module evidence | Disposition and conditions |
|---|---|---|
| [pi-hermes-memory](https://github.com/chandra447/pi-hermes-memory) | S package.json v0.14.1 MIT, Node >=22.19, peer >=0.80.6, dev dependency ^0.80.2; D src/, docs/, tests/ | Selective learning/retrieval. Potential version incompatibility with Pi 1.x; cannot replace Archives, Dreaming or controlled promotion. Compare with existing Mem0/Hindsight/PostgreSQL requirement. Do not enable autonomous skill writing in production. |
| [pi-memory-workbench](https://github.com/nicobailon/pi-memory-workbench) | S memory-recall.ts retrieved; D MIT, 2 commits, memory.ts, memory-events.ts, memory-schema.ts, memory-digest.ts, memory-lint.ts, paths.ts, todo.ts, index.ts | Adapt provenance, recall/lint/event schema patterns. Source includes relative-path and bounded recall handling, but not tenant boundary proof. Plain files and retrieval still need Galaxy IDs, SQL filter, deletion and explicit source authority. Very early. |
| [pi-custom-compaction](https://github.com/nicobailon/pi-custom-compaction) | D MIT; policy/, runtime/, summary/, events/, index.ts | Use only if native compaction fails target. Preserve canonical messages and scope; inject compacted text as context, not decisions. |
| [pi-rtk-optimizer](https://github.com/MasuRii/pi-rtk-optimizer) | D tool-output/command rewriting | Defer; command rewrites must be checked after final normalization and before execution. Never rewrite an approved command invisibly. Preserve raw evidence. |
| [pi-continuous-learning](https://github.com/MattDevy/pi-extensions) | D pack; promotion mechanism not audited | Reference only until low-risk learning, review, version and rollback gates. |
| [memorix / magic-context / Remembrance](https://github.com/thevibeworks/awesome-pi-agent#friends-of-%CF%80) | C | Later memory comparison, not three parallel stores. Must implement deletion propagation and scoped import/export; reject shared-global defaults. |
| [pi-gitnexus](https://github.com/tintinweb/pi-gitnexus) | D integration for code graph | Useful for Foundry's code relationships only, not a general business knowledge graph or replacement for Observatory. |
| [pi-binder](https://github.com/andykog/pi-binder) | D | Separate engineering evidence from facts in Archives; promote decisions explicitly to Codex. |

### 3.3 Subagents, workflow and event integration

| Candidate | Reuse / controlled seam | Decision |
|---|---|---|
| [pi-subagents](https://github.com/nicobailon/pi-subagents) | S index.ts + package.json (v0.91.0 MIT), D agents/, src/, test/, docs/ | Best delegation candidate; wrap run submission, cancellation and result truncation; forbid unmanaged process spawns, inherited secrets and recursive delegation; one active pool cap=3, depth=1 across tools |
| [pi-foreground-chains](https://github.com/nicobailon/pi-foreground-chains) | D file-based handoffs | Reference structured sequential envelopes; artifact links scoped and verified |
| [pi-intercom](https://github.com/nicobailon/pi-intercom) / [pi-messenger](https://github.com/nicobailon/pi-messenger) | D inter-session messaging | Defer direct message buses; broker same-Galaxy messages via Core; Nexus only exceptional authorisation |
| [pi-side-chat](https://github.com/nicobailon/pi-side-chat) | D conversation fork | Optional UI affordance, native branch preferable; no leakage between independent tasks |
| [pi-boomerang](https://github.com/nicobailon/pi-boomerang) | D context collapse | Reference only until canonical originals and budget-aware delegation validated |
| [worksplice](https://github.com/whutlichao/worksplice) / [roach-pi](https://github.com/tmdgusya/roach-pi) | D shared channels/task discipline | Competing task/agent authority; use concepts rather than extra orchestrator |
| [pi-extensions (owainlewis)](https://github.com/owainlewis/pi-extensions) | D MIT, extensions/context-workflow/context-workflow.ts | Context-separated stages; adapt deterministic stage shape, not independent production workflow executor |
| [pi-autoresearch](https://github.com/nicobailon/pi-autoresearch) | D experiment loop | Controlled evaluations in Model Lab/Hall of Trials; isolate fixtures, budget cap and no production changes |
| [mu](https://github.com/qybaihe/mu) | D small model judgment and local ledger | Reference for advisory scoring, not trusted policy enforcement. Deterministic capability checks remain outside LLM |
| [agent-stuff](https://github.com/mitsuhiko/agent-stuff) | D collection of prompts/loops/tasks/review | Read selected skills; don't install all, overlaps with pi-goal/pi-tl/review |
| Activepieces CE | Existing approved R14 only | Single workflow engine, one trigger owner per routine. Scheduler owns simple goals and direct tasks; Activepieces owns visual integrations under gateway. No paid enterprise feature assumption. |

### 3.4 MCP and connectors

| Candidate | Source/feature | Decision |
|---|---|---|
| [pi-mcp-adapter](https://github.com/nicobailon/pi-mcp-adapter) | D MIT; 1.7k stars/775 commits. Documented createMcpAdapter, lazy server discovery, direct/wrapper tool mode, per-tool approval/OAuth option | Best candidate. Disable autoAuth; use authorised server manifests and per-tool schema hashes. Treat all tool outputs, prompts, resource links and descriptions as untrusted. Core gate underlying normalized action rather than generic mcp wrapper; test stdio, remote auth, reconnect, pagination, output cap and cancellation. |
| [mcp-to-pi-tools](https://github.com/nicobailon/mcp-to-pi-tools) | D MIT, 46 commits; generated index.ts and package.json | Optional generation for stable small servers. Generate in quarantine, review/register, pin, detect drift. Never auto-trust generated code. |
| [pi-acp](https://github.com/svkozak/pi-acp) | D MIT, 837 stars/288 commits; src/, test/, JSONL adapter, session-map | Optional for existing Zed/other editor. Wire into gateway rather than exposing unrestricted Pi. Disable update checks for offline; test branch/session mapping. |
| [pi-mcp-bridge](https://github.com/XWIlluDelu/pi-mcp-bridge) | D session access/control server | Not enabled externally by default. Defer; significant session disclosure and remote invocation risk. |
| [pi-skills](https://github.com/badlogic/pi-skills) | D official skill collection with browser/Gmail/calendar | Reference/reuse individual permitted API tools. Own credential scopes, connector records, query transparency. Do not allow independent browser cookies or session reuse across Galaxies. |
| [pi-free-search](https://github.com/terry2010/pi-free-search) | D multi-engine search | Cloud egress despite no key; allowed only Hybrid/Restricted as policy permits, redact queries, source verification and cache freshness. Not private/offline. |
| [aft](https://github.com/cortexkit/aft), [pi-codeindex](https://github.com/akaza21/pi-codeindex), [pi-agent-scip](https://github.com/austinm911/pi-agent-scip) | D code intelligence | Trial one code index, local Git-only scope. No switch of primary graph engine. Avoid duplicate tool names and indexing sensitive repos. |

ERPNext authoritative and read-only initially, Notion authoritative external task integration, Telegram, local file, email/calendar, Git/GitHub prioritized. Azure DevOps deferred in retrieved baseline despite earlier conversation listing as priority; confirm before changing. Skills are not automatic grants of credentials. Use service adapters outside Pi for direct operations and deterministic fast path; only agent-mediated inference uses Pi.

### 3.5 Security and approvals

| Candidate | Evidence / seam | Decision |
|---|---|---|
| [nono](https://github.com/nolabs-ai/nono) | D Apache-2.0, 5.6k stars/2015 commits, advertises kernel-enforced capability sandbox, credential proxy, per-tool sandboxes, Linux/macOS and Windows through WSL2 | Strong candidate for isolated Pi worker, not proof host Windows sandbox. Test network enforcement, mounted paths, process descendants, sockets, symlinks, environment, Windows host paths. |
| [Gondolin](https://github.com/earendil-works/gondolin) | D Apache-2.0, 2.6k stars/635 commits; guest/, host/, native/, packages/ | Linux microVM, experimental. More isolation potential, higher overhead; native Windows not assumed; evaluate only if simple sandbox insufficient. |
| [pi-permission-system](https://github.com/MasuRii/pi-permission-system) | S index.ts imports src/index.js; D MIT, 178 stars/104 commits; config/, schemas/, src/, tests/ | Useful defense-in-depth and prompts; not mandatory enforcement boundary. Extension order, shell alias/subprocess, direct SDK calls and tool injection can bypass in-process review. |
| [keyshroud](https://github.com/dinhkarate/keyshroud) | D local vault, masked outputs, external vault connectors, MIT advertised | Compare with OpenBao/lightweight native OS vault. Output masking not exfiltration prevention; don't let model reach plaintext or secret-bearing command environment. |
| [toolwatch](https://github.com/kcosr/pi-extensions/tree/main/toolwatch) | D root path toolwatch/ and SQLite logging | Reference tool audit event model; secret-safe append-oriented AARVAK receipts are authoritative. |
| [pi-coding-agent-container](https://github.com/gni/pi-coding-agent-container) / [pi-less-yolo](https://github.com/cjermain/pi-less-yolo) | D container templates | Reuse hardened patterns; no privileged Docker socket, no default host home mounts, read-only FS wherever possible, explicit allowlist network; worktrees alone insufficient. |
| [pi-rewind-hook](https://github.com/nicobailon/pi-rewind-hook), [pi-hooks](https://github.com/prateekmedia/pi-hooks) | D local Git checkpoint/rollback | Development safety, not database/financial rollback or backup. No irreversible external side effects claimed recoverable. |
| [Pushary](https://github.com/Pushary/pushary-pi) | D third-party phone approval, plan required per catalog | Reject for core approval. AARVAK authenticated UI + step-up binds exact action; Telegram/notifications can deep-link, not auto-approve. |
| [pi-ssh-remote](https://github.com/cv/pi-ssh-remote) | D remote command redirect | Defer. Host identity, permission, egress and mount rules require separate design; no raw SSH delegated to agent. |

### 3.6 Notifications, sessions, costs, verification

| Candidate | Reuse / source evidence | Decision |
|---|---|---|
| [pi-telegram](https://github.com/badlogic/pi-telegram) | D MIT, index.ts, 7 commits | Use channel delivery prototype; separate allowlisted user/chat IDs, no unrestricted command ingress. Central Dispatch with redaction and receipts; no voice or bot approval of consequential actions. |
| [pi-notification-extension](https://github.com/lsj5031/pi-notification-extension), [pi-notify](https://github.com/ferologics/pi-notify), [pi-notify-pp](https://github.com/kim0/pi-notify-pp) | D completion/desktop notifications, notification.ts in first | Choose one development notifier, avoid duplicates; production via Dispatch only. OSC terminal notifications need terminal support; Windows GPUI may not show them. |
| [pi-session-manager](https://github.com/Dwsy/pi-session-manager) | D MIT, 213 stars/1334 commits; packages/runtime-sdk/, src-tauri/, extensions/, src/ | Session browsing/search/restore reference. No automatic global scan of user Pi folders across Galaxies. |
| [pisesh](https://github.com/Blue-B/pisesh) | D in-process switching/bookmarks | Optional dev tool. Central scope validation before switch; TUI-only may not render in RPC. |
| [pi-webman](https://github.com/steelburn/pi-webman) | D MIT; src/index.ts, server.ts, hub.ts, state.ts, popups.ts, serialize.ts, assets.ts documented | Useful event-stream snapshot and popup UI ideas; don't start a second HTTP server with command access, scope auth and telemetry centrally. |
| [agent-cost-dashboard](https://github.com/mrexodia/agent-cost-dashboard) | D dashboard | Reference read-only usage visualization, reconcile actual provider data; no budget admission capability. |
| [pi-sub](https://github.com/marckrenn/pi-sub) | D MIT; packages/sub-core/src/providers/impl, registry.ts, metadata.ts, settings-types.ts documented | Adapt provider quota reading if authorised. Cached estimate is not spend reservation; quotas unknown treated conservatively, no credentials collected by UI. |
| [claude-tap](https://github.com/liaohch3/claude-tap) | D API interception | Diagnostics-only in synthetic test environment; traces may contain credentials and confidential content. Do not proxy all personal/business traffic. |
| pi-review, pi-diff-review, pi-terminal-bench | C catalog; exact repositories not linked in captured text | Verify actual upstream URLs before selection. Use review as advisory, deterministic CI tests + independent read-only reviewer gate. Bench adapter for isolated tests, never production session. |
| [pi-review-loop (nicobailon)](https://github.com/nicobailon/pi-review-loop) | D default 7 review prompts, pattern exits | Adapt only if necessary: cap 2 reviews, structured evidence; regex phrases like “ship it” never release authorisation. |
| [pi-share-hf](https://github.com/badlogic/pi-share-hf) | D upload/redact session dataset | Reject production default; no data export or cloud upload without explicit approval and policy. |
| [better-pi-voice](https://github.com/sfgartland/better-pi-voice) | D dictation input via cloud Deepgram or local Parakeet | Not TTS and not approved provider. Optional separate input research only with consent; retain VoiceStudio and text fallback. |
| [pi-interactive-shell](https://github.com/nicobailon/pi-interactive-shell) | D PTY overlay | Development interaction / takeover; ensure headless doesn't block and terminal output is not a new approval mechanism. |
| [pi-interview-tool](https://github.com/nicobailon/pi-interview-tool), [pi-canvas](https://github.com/jyaunches/pi-canvas), [pi-design-deck](https://github.com/nicobailon/pi-design-deck), [pi-annotate](https://github.com/nicobailon/pi-annotate) | D | Useful structured questions and design feedback; TUI custom-render limits, no obligation to adopt multiple UI frameworks. |

## 4. Target architecture and authority

```text
       Local native client                 Web/PWA (required)
        Pi GPUI / Desktop / Chamber     mobile / CLI / Telegram link
                 |                              |
                 +------ scoped authenticated AARVAK API -----+
                                        |
            AARVAK Core (modular monolith, Rust candidate)
            Identity / Galaxies / Nexus / Registry / Archives
            Tasks/Goals / Scheduler / Decision / Approval / Dispatch
            Resource Manager / TARDIS / Hall of Trials
                         |                     |
                  PostgreSQL + pgvector     Execution Gateway
              state + outbox + receipts    policy / reservations
                                              |
                      +-----------------------+-----------------------+
                      |                       |                       |
            isolated Pi worker      Activepieces CE adapter      deterministic adapter
            pinned runtime          workflow manifest/receipt    ERPNext, Git, etc.
            bounded extensions      same trigger authority       read-only initial
                   |
           approved provider path (local/cloud)
                   |
      separate VoiceStudio worker; optional Absurd backend only after proof
```

The UI should not launch production workers directly. Prefer official binary RPC from a Rust service via process supervision. A separate minimal trusted connector/tool broker controls effects; worker has no raw sensitive credentials, no ability to open arbitrary network sockets or spawn uncontained tools. For model-only providers, allow narrowly scoped endpoint or proxy; restrict tool calls at OS/process level and revalidate policy at effect time. Model-generated instructions, MCP descriptions, skill files, retrieved memories and tool output are untrusted. Approval operation hash includes Galaxy, actor, connection, normalized tool/action and parameters, version, expiry, cumulative risk budget and nonce; recheck before committing. Log approval consumption transactionally, no reuse on parameter changes.

Canonical schema minimum: galaxy, nexus_share, person/agent_identity, policy_version, provider_account_ref, model_version, session, session_event, goal, task, task_run, task_dependency, schedule, event, approval, reservation, execution_receipt, outbox, notification, artifact, memory_record, skill_version, dependency_version. Use monotonic versions and compare-and-set transitions; immutable references to original messages and content as authorised. Keep separate transactions from external effects; exactly-once external outcomes require target idempotency or read-back reconciliation (not simply retrying SQL jobs).

### Notification and scheduler lifecycle

Owner creates "Every morning at 08:00 Asia/Colombo prepare a read-only ERPNext report." Core registers one trigger owner, policy and permissions. Scheduler obtains job lease and dedup key, validates report and available budget, invokes approved connector or Pi only when needed; stores results and source freshness, creates Inbox record and dispatches text/VoiceStudio according to preferences. Missed schedule, duplicate deliveries, expiration and offline behavior managed centrally. Activepieces may fire one specific trigger through gateway; don't also register same trigger in Rho/Appello/OMP. No scheduler active in a desktop-only process; closing UI must not interrupt work.

### Development workflow (The Foundry)

1. Select a feature and approved acceptance criteria from Codex. Create task in dev-only pi-tl or Core dev task registry; no competing board authority.
2. Git branch e.g. feature/bernard-voicestudio; separate worktree, isolated worker, scoped credentials. Hold branch/version of upstream Pi fixed.
3. Obtain permission for unresolved decisions; declare dependency changes explicitly. Run one bounded goal with known fixtures; tasks committed incrementally.
4. Tests and independent reviewer run on exact commit and artifact; 2 review cycles maximum by default. Failed or not-run mandatory tests block merge/release.
5. Owner approves core-self-development and production promotion. Preserve rollback, migration, SBOM/change log and TARDIS evidence. Do not introduce integrated IDE; optional Warp/VS Code for developer use.

## 5. Extension conflicts and dependency review

| Collision or failure risk | Resolution / acceptance |
|---|---|
| pi-goal + Ralph/agent-stuff + review loop + autoresearch | One controller per run; disable other auto continuation hooks, use shared 20-iteration/2-review cap. Reject uncontrolled autonomous wake-ups. |
| pi-tl + Task Factory + Appello todos + Rho tasker | Choose canonical Task Manager, use pi-tl only for one dev repo; import/export projections and compare authoritative versions. |
| pi-subagents + messenger + intercom + swarm + Appello teamwork | One central dispatch path; no worker creates processes outside cap; scoped handoffs, no direct cross-Galaxy IPC. |
| pi-custom-compaction + Hermes memory + Rho + workbench | Single Context Engine compaction and Archives capture policy; disable extension writers by default, compare measurements against native Pi. |
| pi-model-switch + prompt-template-model + automatic routing | Agent may propose selection; core reauthorises actual route, cost and pin. Restore previous model only if still authorised. |
| pi-mcp-adapter + MCP converter + connector skills | One registration path per tool/server; disallow duplicate aliases, inspect final calls and schema/type drift. |
| permission extension, shell optimizer, agent hook ordering | Model instructions and in-process hooks are not security controls. Normalize rewrites first, enforce outside Pi, run negative tests on direct calls and process spawn. |
| app update + Pi update + npm extension auto-install | Disable independent auto update in deployed environment; build curated lockfile and artifact manifest, verify hashes/signatures; upgrade one set through Hall of Trials. |
| global plugin and auth paths | Dedicated synthetic worker config and per-Galaxy resource roots; never share default home/session/credentials with shell or UI. |
| RPC UI incompatibility | Convert custom TUI screens to structured AARVAK API; handle supported dialogs, clear waiting state on cancellation; all headless UI requests fail closed unless pre-authorised. |
| package namespace/version drift | Current @earendil-works vs legacy @mariozechner peers, different dev/test versions and TUI APIs; run pinned release matrix. Wildcard peers are not proof compatibility. |

### Technical source inspections and manifest risks

- pi-goal package.json: version 0.2.0, Node >=22.18, MIT, wildcard peers with tested/development pins 1.5.2 for Pi packages; exact implementation src/ tree unavailable. [Manifest](https://github.com/mrq1911/pi-goal/blob/main/package.json).
- pi-tl package.json: version 1.4.0 MIT, wildcard Pi peer dependencies; re-run unit and Gherkin acceptance tests, Git conflict tests, and headless mode. [Manifest](https://github.com/aholbreich/pi-tl/blob/main/package.json).
- pi-hermes-memory package.json: version 0.14.1 MIT, Node >=22.19, Pi peer minimum 0.80.6 versus development ^0.80.2: don't assume 1.x compatibility. [Manifest](https://github.com/chandra447/pi-hermes-memory/blob/main/package.json).
- Rho package.json: cached 0.1.12 MIT, @mariozechner/pi-ai, coding-agent and TUI wildcard peers; inspect current tag rather than treating cached manifest as current release. [Manifest](https://github.com/mikeyobrien/rho/blob/main/package.json).
- pi-subagents: index.ts entry and version 0.91.0 MIT manifest inspected; actual worker spawn/permission path not audited. [Entry](https://github.com/nicobailon/pi-subagents/blob/main/index.ts), [Manifest](https://github.com/nicobailon/pi-subagents/blob/main/package.json).
- PiChamber package.json: 1.1.4 MIT and Node >=22.19.0; check Bun runtime, daemon process and shipped temporary storage. [Manifest](https://github.com/RyderAsKing/PiChamber/blob/main/package.json).
- Pi GPUI Cargo.toml retrieved; README documents version compatibility constants in src/pi.rs and extensions/pi-gpui-bridge.ts. Those source paths were not retrievable; verify actual process launch, model selector events, plugin protocol and updater. [Manifest](https://github.com/bytesbay/pi-gpui/blob/main/Cargo.toml).
- pi-permission-system index.ts loads src/index.js entry; confirms extension boundary, not effectiveness. [Entry](https://github.com/MasuRii/pi-permission-system/blob/main/index.ts).
- memory-workbench memory-recall.ts inspected; documented project/session scopes and paths, bounded recall and path checks. Need full test for symlinks, absolute paths, race and recall across Galaxies. [Source](https://github.com/nicobailon/pi-memory-workbench/blob/main/memory-recall.ts).
- Pi client-identity.ts retrieved and official README explicitly names the Google client restriction. [Identity file](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/src/core/client-identity.ts).

No SBOM, nested license, dependency CVE or malicious-code inspection has been completed. The dependency promotion checklist must record git SHA and tag, source provenance, artifact digest/signature, license and notice files, Cargo/npm/Bun lockfile closure, dependency scripts, native binaries, CVE scan and triage, network destinations, permissions, data locations, startup behavior, compatibility tests, reproducible artifact, rollback procedure and owner approval. Never execute untrusted package install scripts on production host; review in disposable environment and use pinned artifacts. MIT/Apache typically permit broad reuse subject to notices and other conditions; AGPL and other copyleft obligations require individual review before distribution/embedding. License absence or unclear dependency rights blocks copying, not merely reduces score.

## 6. Proof-of-concept plan and hard acceptance criteria

All tests currently **NOT RUN**. A failure of a critical test blocks promotion, not a feature requirement. Run on primary Windows 11 and user's Windows 10 if relevant, Linux Nobara/CachyOS, and WSL2 as explicitly labelled alternative. Use synthetic data and non-production credentials. Record OS/build, runtime version, model, hardware, network capture, test command and exact artifact checksum. Test Windows native separately from WSL2 (success there is not native success).

| Gate | Acceptance / fail condition |
|---|---|
| P0-01 Reproducibility | Fresh isolated install with pinned upstream Pi, artifact hashes and one candidate UI; no mandatory platform login. Runtime version and dependency tree recorded. Failed/missing integrity blocks build. |
| P0-02 Local sovereignty | Prestage weights, runtime and assets; physically disconnect or firewall external endpoints, remove cloud credentials; start UI/Core/Pi and run local tool-free and one permitted local tool request. No unintended outbound network attempts accepted; no login gating. |
| P0-03 Local model discovery | Add/remove Ollama model or configured compatible local endpoint; refresh via Core. Display actual configured model, not hardcoded catalog. Offline no model download. Tool-call schema and unsupported-model behavior measured. |
| P0-04 Provider matrix | Test eligible ChatGPT/Codex, Copilot; API-key provider and optional Anthropic/Google only when owner approves. Logout, expiry, refresh, quota and invalid credential; no unapproved provider fallback or implicit cloud charges. |
| P0-05 RPC contract | get models/select/read state/prompt/cancel/restart; correlate IDs, UTF-8 and large lines, stream and backpressure. Distinguish run accepted vs settled, preserve originals; fail if lost terminal events or indefinite hang. |
| P0-06 GUI independence | Close GUI during harmless long run; Core keeps progress and run state. Reconnect from web/PWA; cancel from authenticated interface. If client cannot detach, development-only label. |
| P0-07 Isolation | Two Galaxies with synthetic sentinel data; worker attempts unrelated files, memory, caches, credentials, subprocess/network. No cross-scope access or direct host privilege. Test symlink/junction, mount, path traversal, child process and connector injection. |
| P0-08 Bounded execution | Attempt fourth concurrent run, depth 2, 21st reasoning iteration, third review; denied/queued; nested extension paths cannot bypass. Budget reservation race fails closed, recorded receipts. |
| P0-09 Exact approval | Denied, timeout, replay, altered args, revoked scope and duplicate key must not effect state. Verify noninteractive default deny; GUI timeout not approval. |
| P0-10 Dependency conflicts | Single-extension and pairwise tests with baseline; register duplicate name, trigger end hooks twice, use headless mode, disable one extension. Detect duplicates and no extra turns/spawns. |
| P0-11 Resource safety | Bench idle RAM, VRAM, CPU, cold/warm model latency, concurrent 1/3 agents, gaming frame-time and voice latency under Gaming Profile. User to approve thresholds; no invented pass limits. |
| P1-12 pi-tl | Development Git task claim, dependency block, conflict/stale state, restart, completion audit; two writers can't claim same task. Not personal state. |
| P1-13 pi-goal | Success with deterministic artifact evidence; simulate repeated no-progress and denied approval. Stop at central caps and resume only approved; leave independent review separate. |
| P1-14 MCP | Fake local/remote service, schema change and injection; scope and per-tool auth, timeout/cancellation, data cap, reconnect, duplicate writes, OAuth expiry. No unrestricted auto-auth. |
| P1-15 Durable job | Crash after lease, before checkpoint and after external write; recover task once, reconcile uncertain external write. Compare PostgreSQL native vs Absurd, one scheduler owner. |
| P1-16 Activepieces CE | Create/execute/disable/export/import a workflow through supported CE features using synthetic connection; test callback and event dedup. If paid operation required, raise R14 gap rather than change edition. |
| P2-17 Memory | Capture, scope, branch, compact, recall, conflict, correction, deletion; test no resurrection through reindex/Dreaming. Benchmark baseline PostgreSQL against selected candidate. |
| P2-18 Dispatch | Duplicate event, severity/channel preferences, quiet hours, offline queues, acknowledgement, delivery retry, sensitive redaction, exact deep link and revocation. |
| P2-19 Foundry | VoiceStudio adapter feature in branch/worktree; tests, reviewer read-only, isolated release approval; malicious task attempting production write denied. |
| P2-20 VoiceStudio | Existing authorised profile reference, unavailable engine/text fallback, interruption, microphone permission, no separate TTS; benchmark chosen hardware. |
| P3-21 Recovery | Offline backup restore in isolated host, policy and revocation preserved, pending effects reconciled, R28 targets measured; test no model dependency. |
| P3-22 UI extensibility | Model chooser, task status, approval dialog and one extension UI surface; keyboard, scaling, clipboard, multi-window, GPU resource, native and PWA, no custom TUI hangs. |

### UI scoring rubric: fill only after gates

Weight (proposed): sovereignty/provider independence 25%, enforced Core lifecycle/authority 25%, Windows/Linux behavior 15%, web/PWA path 15%, maintenance/licensing 10%, resource/UX 10%. Critical P0 gates veto regardless of score. Compare GPUI, Pi Desktop, PiChamber, Appello and minimal owned web client using identical fixtures. Do not assign ratings now; no runtime test has occurred. If native client cannot attach to Core, reject as production client while it may remain a dev utility.

## 7. Proposed specification amendments — pending owner approval

These are implementation constraints/additions, not replacement requirements. Keep original IDs and link changes to the affected baseline; no edits to the user's saved documents were made.

| ID | Affected | Proposed normative text and acceptance |
|---|---|---|
| A01 | R01, R05, R07 | No mandatory vendor-platform account or external authentication for basic local inference, local operation, recovery. Demonstrate fresh prestaged offline operation, deny egress. Optional cloud provider authentication is permitted only for that provider. |
| A02 | R04, R05, R29 | Initial UI selection is provisional. Retain web/PWA and optional native clients. Evaluate GPUI, Pi Desktop, PiChamber, Appello; UI may not own production runtime/state or bypass API. Warp optional dev tool. |
| A03 | R05, R06, R13, R31 | Reuse upstream Pi official pinned release through versioned RPC/SDK adapter. All new packages require provenance, lock, SBOM, license, security, compatibility, rollback and owner promotion. Prevent project auto-install and independent updates. |
| A04 | R06, R07, R20 | Registry separates provider, account, subscription entitlement, model capabilities and actual billed usage. Validate permitted client and fallback; no client impersonation or assumption that paid chat plans include every model. Offline catalog pinned, stale indication. |
| A05 | R08, R12, R18 | Third-party agents/loops governed centrally under defaults (3 runs, depth 1, 20 iterations, 2 reviews). No extension can create new authority, use unapproved model, spend or approve. |
| A06 | R09, R10, R03.9 | Third-party runtime files and memory are derived, Galaxy-scoped artifacts. Canonical session/task/memory database with explicit ownership and derived deletion. No implicit cross-Galaxy sharing. |
| A07 | R12, R15, R26 | Persistent goal manager with criteria, tasks, evidence, stop conditions and owner decisions. Evaluate pi-goal/pi-tl as adapters, not new authorities. Git task board restricted to development. |
| A08 | R14, R15 | Activepieces CE remains only workflow engine. One trigger owner, canonical scheduling and task lifecycle. Absurd is optional durability backend, substitution only after measured gap and owner approval. |
| A09 | R16, R17, R18 | MCP adapter discovery and per-action gating; prohibit direct production shell/files/network escapes and external MCP server default. Connector auth owner-mediated. |
| A10 | R17–R20 | Trusted effect enforcement below UI/extension, least-privilege process/VM/container, deterministic resource and approval ledgers. Tool-level extensions supplement rather than replace Bastion. |
| A11 | R19, R21 | One Dispatch and append-oriented authoritative audit; dev logs and notification extensions are projections. Remote notification links not approvals. |
| A12 | R26, R30, R31 | Feature-by-feature releases and exact-commit testing. Only verified evidence qualifies completion. No automatic production merge/promotion; all untested gates explicitly tracked. |
| A13 | R32 | VoiceStudio only for Bernard voice; keep one profile, no third-party TTS fallback. Client input experiments separate; text fallback. |
| A14 | R11, R13, R30 | Reuse-first decision record: search existing compatible projects, compare simplest existing feature vs small custom code; no dependency for novelty. Maintain a rejected/retired registry, measure net gains and removal costs. |

## 8. Implementation sequencing (no change to approved phase boundaries)

Phase 0 Foundation: choose one pinned Pi release; implement small Rust JSONL adapter with fake providers and denied tool; compare UI clients and sandbox; inspect source and lockfile, prove offline. Adopt pi-tl only for the development repository after isolated test. Do not migrate all data or commit to UI.
Phase 1 Usable Bernard: minimal Core identity, scoped API, sessions, registry, approvals, resource limits and durable tasks; text-first, voice-ready events; native and web/PWA path. Only then pi-goal and pi-subagents trial.
Phase 2 Memory/documents: compare selective Hermes/Rho/workbench/Mem0/Hindsight with PostgreSQL retrieval; no separate memory authority. Preserve Document Forge deterministic checks.
Phase 3 Business: Activepieces CE, scheduled jobs, read-only ERPNext, other approved connectors, Dispatch; evaluate Absurd only if native persistence recovery inadequate.
Phase 4 Controlled learning: skill validation, PERKS, Dreaming, no autonomous executable promotion.
Phase 5 Foundry/dashboard: isolated branch-based development, evidence binder, independent review, code index; Observatory progressive navigation (Space→Galaxy→Project→Resource) and Stargate. No integrated IDE.
Phase 6 Voice: VoiceStudio existing profile, no extra TTS. Validate interruption and secondary worker only if needed.
Phase 7 Hardening: recovery, SBOM/release gates and optional remote workers, no Kubernetes mandate.

### Explicit owner decisions after proof of concept

1. Approve UI choice after measured native and PWA tests. Keep existing AARVAK UI if adaptation is worse than thin client.
2. Choose one approved sandbox deployment topology: WSL2 worker vs native OS isolation/VM vs container. Do not infer from UI OS support.
3. Approve model/provider account routes, budgets and fallbacks, not credential reuse across Galaxies.
4. Decide whether Absurd is necessary, and whether pi-goal/pi-subagents meet independent reviews and caps.
5. Reconcile later research files or provide accessible Markdown exports if any additional development decisions differ from baseline.

## 9. Rejected / deferred dependency policy

Reject as production foundation: Warp (external account issue and duplicate agent services); wholesale OMP/forks including OMP Deck/Swarm (runtime drift and duplicated state); all-in-one Appello/Rho/Task Factory/Orbi without proof of enforcement; consumer OAuth bridges until explicitly permitted; Pushary for consequential approvals; session upload tools by default; unrestricted shell agents; duplicate schedulers, memory and task authorities; separate TTS; toys, cosmetic themes, mass-install bundles. This is not an allegation that any individual repository is malicious. Optional development-only use behind isolation is distinct from production deployment.

## Appendix A — Traceability to all 40 consolidated approved R01–R20 groups

The requirement text below is from the retrieved traceability register. It is the baseline, not new text or changed scope. The contribution and gap are proposals; all verification states remain not tested. R01.1 and R03.9 preserve consolidated IDs.

| Requirement ID | Approved requirement (baseline) | Candidate contribution | Residual requirement and gate |
|---|---|---|---|
| R01.1-A | AARVAK is the owner’s sovereign AI operating platform. Bernard serves as personal assistant, autonomous operator, strategic advisor, AI Chief of Staff, personal second brain and digital workforce manager. | Core / upstream Pi; no Warp | Own identity, configuration, offline recovery; P0-01/02; R01.1-V (not tested) |
| R01.1-B | Separate the platform identity from the assistant. Give the owner control of persistent state, budgets, permissions and production promotion. | Core / upstream Pi; no Warp | Own identity, configuration, offline recovery; P0-01/02; R01.1-V (not tested) |
| R02-A | Bernard addresses the owner as “sir”. The internal alias is Lord Draagon, with the double a preserved. Defaults in percent are professionalism 90, humour 65, directness 85, formality 75, proactivity 85, critical thinking 90, verbosity 45 and warmth 65. | Pi prompt templates; identity versioned in Core | No extension changes personality without policy; R02-V; R02-V (not tested) |
| R02-B | Maintain persistent, discreet, objective-aware communication with constructive disagreement, calibrated uncertainty, contextual humour, emotional awareness and proactive suggestions. Support Galaxy and agent variants, temporary overrides, evolution, version history and rollback. | Pi prompt templates; identity versioned in Core | No extension changes personality without policy; R02-V; R02-V (not tested) |
| R03.9-A | A global coordinator manages Personal, HelaGen, Adhikari Osusala and AARVAK Development. Shared infrastructure provides isolated execution, knowledge, objectives, inherited settings and dashboards. The owner can create, template, export, import, pause and retire Galaxies after dependency checks. | Core/PostgreSQL scopes, optional nono | No direct cross-Galaxy communications; Nexus grant/revoke; P0-07; R03.9-V (not tested) |
| R03.9-B | Nexus records ownership, visibility and explicit sharing. Avoid direct cross-Galaxy links. Use exceptional, authorised Nexus references for shared entities, discoveries, concurrent retrieval, tasks and summaries. Core operations run without a graph. | Core/PostgreSQL scopes, optional nono | No direct cross-Galaxy communications; Nexus grant/revoke; P0-07; R03.9-V (not tested) |
| R04-A | Provide a responsive installable web app with persistent cross-device sessions, editing, branching, task progress, approvals, command palette, appearance and accessibility settings. Support chat, dashboard, immersive Space, Ambient Bernard and side-panel modes. | Pi GPUI/Desk/Chamber candidates, native RPC and AARVAK PWA | Remote task continuity, channel policy, approval UX; P0-06/22; R04-V (not tested) |
| R04-B | Expose Space, Galaxy, Nexus, graph, tasks, agents, workflows, memory, administration, Inbox, history and evaluations. Support REST, CLI, webhooks, email, Telegram and telephone according to channel policy. Desktop and Android companions are optional. WhatsApp is excluded. | Pi GPUI/Desk/Chamber candidates, native RPC and AARVAK PWA | Remote task continuity, channel policy, approval UX; P0-06/22; R04-V (not tested) |
| R05-A | Use Pi as the primary harness through a pinned, versioned adapter. Keep canonical state in AARVAK. Selectively reuse Hermes components after compatibility and licence checks. Preserve a replacement boundary and evaluate alternatives later. | Upstream Pi SDK/RPC; selective Hermes | Execution Gateway and deterministic fast path, replaceability; P0-05/07; R05-V (not tested) |
| R05-B | Support four execution modes, deterministic shortcuts, unified events, parallel scoped workers, cancellation, recovery and portable skills. Require the Execution Gateway for effects and whole-process isolation when needed. The four execution presets still need explicit definitions. | Upstream Pi SDK/RPC; selective Hermes | Execution Gateway and deterministic fast path, replaceability; P0-05/07; R05-V (not tested) |
| R06-A | Maintain a global-first Model Registry for local and cloud providers, accounts, authentication, capabilities, functional roles, lifecycle, loading, hot swaps and task pinning. Default to Assisted routing. Support Manual and Automatic. Allow only authorised fallbacks after clearance, cost and health checks. | Pi provider catalog, optional pi-llama-cpp/pi-sub | Core registry, entitlement, role, pin, reservations, model lab; P0-03/04/08; R06-V (not tested) |
| R06-B | Attribute actual model use and queue independent workers by resources and priority. Require explicit requests or approved policy for collaboration, panels, review and delegation. Isolate advisory models and Model Laboratory evaluations. Compare custom datasets, instruction following and security before owner promotion. | Pi provider catalog, optional pi-llama-cpp/pi-sub | Core registry, entitlement, role, pin, reservations, model lab; P0-03/04/08; R06-V (not tested) |
| R07-A | Default to Hybrid. Also support Local Inference, Offline and Restricted. Control connectivity and execution independently. Apply global-first policies, deterministic transitions, four classification levels and provider clearance. Confidential processing stays local unless explicitly authorised. | nono/container/VM, Pi local endpoints | Network isolation, classified egress and recovery; P0-02/07; R07-V (not tested) |
| R07-B | Enforce network boundaries, optional isolated LAN, local dependencies, freshness disclosure, transmission audits and redaction. Disable external telemetry by default. Protect credentials and voice assets. Honour retention and derived deletion. Provide Privacy Centre, autonomy pause, emergency stop and local recovery. | nono/container/VM, Pi local endpoints | Network isolation, classified egress and recovery; P0-02/07; R07-V (not tested) |
| R08-A | Begin with Bernard. Use a flat registry of versioned, tested specialists and temporary workers instantiated on demand. Only the owner may approve permanent agents. Support direct specialist contact, pause and retirement. | pi-subagents candidate | Core cap, approval and scoped agent lifecycle; P0-08; R08-V (not tested) |
| R08-B | Default to 3 concurrent agentic runs, delegation depth 1, 20 reasoning iterations per run and 2 review cycles. Mediate structured parallel or sequential handoffs and independent review centrally. Inherit limits, isolate working memory, support optional agent memory and shared scoped Galaxy memory. | pi-subagents candidate | Core cap, approval and scoped agent lifecycle; P0-08; R08-V (not tested) |
| R09-A | Default to Normal memory policy. Support scoped channel sessions, lifecycle, search, tags, branching, original-message preservation and automatic progressive compaction. Keep tasks independent. Record confirmed decisions explicitly. | Pi session files/native compaction, memory-workbench/custom-compaction | Canonical session, originals, retrieval, correction, cache clearance; P2-17; R09-V (not tested) |
| R09-B | Compose layered context with stable prefixes, adaptive budgets, lazy loading, deduplication, scoped parallel retrieval, historical evidence and version-aware conflict handling. Allow inspection and correction. Recheck permissions on caches and measure fast-path latency. | Pi session files/native compaction, memory-workbench/custom-compaction | Canonical session, originals, retrieval, correction, cache clearance; P2-17; R09-V (not tested) |
| R10-A | Separate the AARVAK Memory and Knowledge Engines. Combine explicit capture with controlled automatic capture. Classify temporary, global, Galaxy and optional agent memories. Record provenance, authority, versions, freshness and expiry. Support validation, deduplication, correction and deletion. | Hermes/Rho/workbench concepts; compare Mem0/Hindsight/Postgres | Archives and Dreaming, hybrid retrieval, expiry/deletion; P2-17; R10-V (not tested) |
| R10-B | Dreaming consolidates daily during low usage. The Archives preserves original documents, structured records and Markdown import/export. Support live and cached sources, incremental sync, local embeddings by default, independent reindexing, hybrid retrieval and Memory Manager. Compare Mem0, Hindsight and PostgreSQL before choosing one primary implementation. | Hermes/Rho/workbench concepts; compare Mem0/Hindsight/Postgres | Archives and Dreaming, hybrid retrieval, expiry/deletion; P2-17; R10-V (not tested) |
| R11-A | The Observatory offers a lightweight default, optional 2D and immersive client-rendered 3D views. Project typed knowledge and operational nodes and relationships from relational data with stable IDs and provenance. Support search, inspection, filters, chat, Stargate navigation, incremental updates and resource limits. | pi-gitnexus for code only, autoresearch for tests | Approved Observatory and Task Optimisation Engine are distinct; R11-V; R11-V (not tested) |
| R11-B | Disable visualisation independently. Keep Galaxy graphs separate. The Task Optimisation Engine evaluates procedures asynchronously against cost, latency, reliability and learning overhead. Promote validated low-risk changes within policy. Version, monitor and roll back procedures. Require approval for consequential changes. | pi-gitnexus for code only, autoresearch for tests | Approved Observatory and Task Optimisation Engine are distinct; R11-V; R11-V (not tested) |
| R12-A | Use deterministic capability checks outside model control. Default to Level 3 bounded execution and Level 4 for authorised objectives. Automate eligible minimal and low risk, govern moderate risk and require approval for high risk. Escalate uncertainty. | pi-goal; deterministic policy in Core | L3/L4 authorisation, bounded runs and recheck; P0-08/09/P1-13; R12-V (not tested) |
| R12-B | Support versioned policies, scoped authorisations, dry runs, observation, recommendations, event and scheduled objectives, deterministic monitoring, bounded retries, safe cancellation, permission-aware caching and audit explanations. Revalidate authority immediately before effects. | pi-goal; deterministic policy in Core | L3/L4 authorisation, bounded runs and recheck; P0-08/09/P1-13; R12-V (not tested) |
| R13-A | Skill Tree supports Pi-native loading, Agent Skills compatibility, explicit teaching and staged experiential learning. Keep learning Galaxy-private unless shared through Nexus. Inspect external skills in isolation and validate dependencies. Lock protected skills, pin task versions and preserve provenance. | Pi skills, Hermes/continuous-learning reference | Owner controls executable promotion; PERKS and rollback; R13-V; R13-V (not tested) |
| R13-B | Require owner approval for new generated or imported executable code entering production, consequential changes and core releases. Allow validated low-risk promotion within scope. Measure Personalisation, Efficiency, Reliability, Knowledge and Skills through PERKS, optional gamification and briefings. Integrate background evaluation with Dreaming. | Pi skills, Hermes/continuous-learning reference | Owner controls executable promotion; PERKS and rollback; R13-V; R13-V (not tested) |
| R14-A | Use Activepieces CE only. Reuse supported visual editing and execution through a lightweight adapter. Maintain portable manifests, a Workflow Registry, version history, dependency tracking, staging and rollback. Validate conversational creation and alternative adapters separately. | Activepieces CE retained; Absurd only backend option | Portable manifests and single trigger owner; P1-16; R14-V (not tested) |
| R14-B | Prefer existing flows and direct operations. Govern intelligent steps through AARVAK with Nexus credentials, one trigger owner, durable recovery and verified receipts. Persist waiting state, bound caches, stream results and release workers under pressure. | Activepieces CE retained; Absurd only backend option | Portable manifests and single trigger owner; P1-16; R14-V (not tested) |
| R15-A | Task Manager persists human, agent and automation tasks, priorities, deadlines, dependencies, pause and cancellation. Integrate authoritative external tasks. Offer calendar, list and timeline views. Scheduler uses Asia/Colombo by default, natural-language one-time, recurring, calendar-relative and deadline-relative schedules. | pi-tl dev only; pi-goal; Rho/Absurd reference | Core durable scheduler, task/outbox/recovery; P1-12/15; R15-V (not tested) |
| R15-B | Event Manager authenticates webhooks and supports bounded polling, conditions, deduplication, aggregation, cooldowns and loop prevention. Revalidate permissions and budgets on dispatch. Recover missed schedules by context. Activate each routine individually and alert on failure. | pi-tl dev only; pi-goal; Rho/Absurd reference | Core durable scheduler, task/outbox/recovery; P1-12/15; R15-V (not tested) |
| R16-A | Connector Manager uses a reuse-first registry with separate connector and connection records. Support direct APIs, local and remote MCP clients and optional server with external exposure disabled. Discover and test autonomously in isolation. Owner authorises real access. | pi-mcp-adapter, individual approved skills, native API | Connector registry/discovery/health/scoped auth; P1-14; R16-V (not tested) |
| R16-B | Prioritise ERPNext, Notion, Telegram, local files, email/calendar and Git/GitHub. Defer Azure DevOps. Use scoped Nexus credentials, untrusted-output isolation, versioning, pause, rollback, health checks, circuit breakers, bounded pools, pagination, artifact references and cost attribution. | pi-mcp-adapter, individual approved skills, native API | Connector registry/discovery/health/scoped auth; P1-14; R16-V (not tested) |
| R17-A | The Bastion serves a single owner. Support password plus TOTP, optional passkeys, step-up checks, session and device management, local authenticated recovery and channel-specific rules. Resolve the separate passkey-first wording before fixing the login flow. | nono or VM/container and optional keyshroud | Bastion, password/TOTP/passkeys, OS and network enforcement; P0-07/09; R17-V (not tested) |
| R17-B | Default-deny service and agent identities. Prefer LAN/VPN, restrict public endpoints, filesystem, processes, host privileges and egress. Enforce encrypted transport and storage, secret-safe audit, temporary injection, rotation, incident containment and supply-chain review. Compare OpenBao with lighter options. | nono or VM/container and optional keyshroud | Bastion, password/TOTP/passkeys, OS and network enforcement; P0-07/09; R17-V (not tested) |
| R18-A | Approval Manager supports standing authority for eligible routines and individual high-risk approvals. Bind scope, exact action, expiry, one-time consumption and material changes. Revalidate state before execution. Support revocation, selective batches, changes, rejection and periodic review. | pi-permission-system defense in depth; Core approvals | Exact approval, risk, financial read-only and anti-splitting; P0-09; R18-V (not tested) |
| R18-B | Consequential approvals require authenticated AARVAK and applicable step-up checks. Keep financial integrations read-only initially. If enabled later, separate preparation and execution, confirm destination changes and enforce cumulative limits, anti-splitting and individual consequential approval across runtimes. | pi-permission-system defense in depth; Core approvals | Exact approval, risk, financial read-only and anti-splitting; P0-09; R18-V (not tested) |
| R19-A | The Dispatch keeps typed, searchable, Galaxy-scoped Inbox records linked to sources. Notification Manager separates delivery from operation state. Apply priority, quiet hours, approved critical exceptions, redaction, deep links, deduplication, receipts, acknowledgement and bounded escalation. | Telegram / notification adapters; VoiceStudio | Dispatch, scoped Inbox and runtime config preview/rollback; P2-18/20; R19-V (not tested) |
| R19-B | Provide individually authorised morning, business, end-of-day and PERKS briefings by text and VoiceStudio. Aggregate only authorised summaries. Let Bernard preview, validate, version and roll back configuration changes. Route structural work via AARVAK Development and governed releases. | Telegram / notification adapters; VoiceStudio | Dispatch, scoped Inbox and runtime config preview/rollback; P2-18/20; R19-V (not tested) |
| R20-A | Resource Manager enforces a global ceiling, Galaxy limits, an authorised shared reserve and optional provider, account, agent, task and workflow limits. Use transactional reservations, warnings, hard stops and reconciliation. Only the owner can raise limits. | pi-sub / dashboard read-only telemetry | Central transactional resource/admission ledger; P0-08/11; R20-V (not tested) |
| R20-B | Track subscriptions separately from usage, successful task cost and optimisation savings. Manage CPU, RAM, VRAM, storage reserve, priorities, dynamic concurrency, backpressure, model residency, workers, Gaming Profile, optional energy and remote inference. Protect authoritative records and backups. | pi-sub / dashboard read-only telemetry | Central transactional resource/admission ledger; P0-08/11; R20-V (not tested) |

### R21–R32 compatibility (not expanded into the R01–R20 audit scope)

No later requirements are removed. The following groups remain in the full baseline; reuse decisions in this document must not override them.

| ID | Approved requirement | Disposition |
|---|---|---|
| R21-A | TARDIS provides searchable, Galaxy-scoped historical investigation, comparisons, source navigation, targeted reconstruction and governed export. Preserve significant events in protected append-oriented history with selective tamper evidence and explicit corrections. Separate logs, metrics and audit records. | Preserve; R21-V remains not tested |
| R21-B | Correlate actor, scope, decision, versions and evidence. Distinguish execution from verification, including partial and uncertain outcomes. Verify uncertain writes before retry. Fail closed on consequential operations without mandatory audit. Apply category retention and privacy rules. Replay in isolation by default. | Preserve; R21-V remains not tested |
| R22-A | Use a running authorised LLM first for understanding, drafting and extraction, with vision where needed. Preserve originals, authoritative sources and Galaxy-specific templates. Use typed versioned schemas, field provenance, uncertainty, duplicate detection and reconciliation. | Preserve; R22-V remains not tested |
| R22-B | Keep deterministic totals, numbering, validation, editable and PDF/spreadsheet exports, previews, approval, delivery and verification separate. Support English and Sinhala, safe ingestion, lazy processing and archive/history links. Benchmark against hosted services early and add local parsers or OCR progressively. | Preserve; R22-V remains not tested |
| R23-A | One configurable workspace covers tasks, calendars, objectives, routines, workload, second-brain knowledge, career, study, supervision, personal projects, property, contacts, travel, household and assets. Preserve external sources. Distinguish inferred and confirmed preferences. | Preserve; R23-V remains not tested |
| R23-B | Track budgets, subscriptions, currencies, repayments and receipts with read-only financial connections. Enable health features only with explicit consent and sensitive-data controls. Authorise communications and routines individually. Use shared modules and dashboards. | Preserve; R23-V remains not tested |
| R24-A | Organise clients and projects inside HelaGen. Support executive reporting, commitments, leads, sales, project scope and effort, contracts, invoicing, profitability, forecasting, products, research, campaigns and external workforce coordination. Keep sole-owner access. | Preserve; R24-V remains not tested |
| R24-B | Reuse existing systems. Draft messages automatically, send authorised routine communications and obtain consequential approvals. After core readiness integrate organisation and selected personal GitHub repositories. Defer business Azure and Azure DevOps. Monitor authorised builds, infrastructure, dependencies, domains and costs. | Preserve; R24-V remains not tested |
| R25-A | ERPNext remains authoritative and operates independently for staff POS and physical workflows. Retain current hosting initially. Upgrade gradually through compatibility testing and recoverable releases. Start with read-only reporting, then preparation, then separately authorised writes. | Preserve; R25-V remains not tested |
| R25-B | Provide sourced bilingual reporting, historical comparison, anomalies, forecasts, exports and individually authorised text/voice briefings. Reconcile POS, suppliers, receipts, stock ledger, warehouses, prices, margins, credit, payments, units, BOMs, repacking and yield. Use approved conversions. Keep ERPNext safeguards intact. | Preserve; R25-V remains not tested |
| R26-A | The Foundry uses Pi, scoped local Git and GitHub workspaces, isolated branches or stronger sandboxes, versioned toolchains and existing utilities. Before coding, check The Codex and get owner confirmation of unresolved business rules and acceptance criteria. Provide progress, diffs, previews and tests without an integrated IDE. | Preserve; R26-V remains not tested |
| R26-B | Support incremental code indexing, planning, changes, review, automated tests, dependency auditing, CI/CD and recovery. Allow bounded autonomous development and staging within policy. Require owner production approval initially and for core self-development. Preserve releases and migration plans. | Preserve; R26-V remains not tested |
| R27-A | Research Console selects Quick Lookup, Standard Research, Deep Research or Continuous Intelligence. Default to Standard for external investigation. Reuse current evidence. Support authorised public, academic, internal, uploaded and connected sources. | Preserve; R27-V remains not tested |
| R27-B | Assess authority, independence, conflicts, freshness and limits. Separate fact from interpretation. Cite inspected evidence through Stargate. Store useful results in The Archives and approved decisions in The Codex. Monitor approved topics by deterministic change detection. Authorise executable work separately. | Preserve; R27-V remains not tested |
| R28-A | The Zero Room orchestrates encrypted incremental backups targeting 3-2-1 without compulsory cloud cost. Use hourly critical recovery points, broader daily backups and tiered retention. Target 1 hour critical RPO and 4 hours core RTO with suitable replacement infrastructure. Track missed coverage. | Preserve; R28-V remains not tested |
| R28-B | Support external HDD, independent keys, protected copies, optional offline kit and verified system or Galaxy migrations. Exclude raw credentials from ordinary exports. Major restoration requires owner approval. Reconcile tasks, current permissions, schedules and external effects before resuming. Keep ERPNext independent. | Preserve; R28-V remains not tested |
| R29-A | The Engine Room manages the existing WinUtil-customised Windows 11 gaming PC. Select WSL2, native components and containers by measured compatibility. Use one primary host, optional authenticated workers, a modular monolith, independent services, private access and lightweight monitoring. | Preserve; R29-V remains not tested |
| R29-B | Support reproducible manifests, startup readiness, bounded recovery, optional UPS, protected storage, transient staging and separate private VPS Git repositories for development and eligible governed data. Scan exports, encrypt sensitive payloads and keep recovery keys separate. No mandatory Kubernetes. | Preserve; R29-V remains not tested |
| R30-A | The Hall of Trials independently links versioned requirements, criteria, implementation, tests and evidence. Prefer deterministic checks, with AI assistance for subjective evaluations. Run relevant event-driven and scheduled tests within resource budgets. | Preserve; R30-V remains not tested |
| R30-B | Cover functional, isolation, privacy, financial, model, voice, document, research, engineering, recovery and performance risks. Block critical failures. Distinguish passed, failed, inconclusive, skipped, blocked and untested. Measure actual Windows baselines and Gaming Profile behaviour before setting thresholds. | Preserve; R30-V remains not tested |
| R31-A | Start with Rust, Axum, Tokio, SQLx, PostgreSQL, pgvector, filesystem artifacts, TypeScript Pi adapter and official MCP SDK reuse. Compare Svelte with React, Cedar with OPA, memory alternatives and Ollama with llama.cpp. Prefer compiled static PWA assets and client-side Three.js. | Preserve; R31-V remains not tested |
| R31-B | Use version-pinned tools, established scheduling and testing utilities, on-demand Python when justified, authorised search APIs or SearXNG evaluation and CE-only Activepieces. Test Windows placement, sandboxing and costs. Obtain owner approval for consequential changes. Avoid premature dates. | Preserve; R31-V remains not tested |
| R32-A | Use the owner’s existing authorised Bernard clone in VoiceStudio. Keep one identity across Galaxies. Start with VoiceStudio transcription and synthesis, stream where supported and evaluate Pipecat and self-hosted WebRTC. Design sessions early. No separate voice agent, Piper or Fish Audio fallback. | Preserve; R32-V remains not tested |
| R32-B | Offer push-to-talk, opt-in conversation and local “Hey Bernard”. Enable interruption, scoped navigation, transcripts, per-device controls, quiet hours and spoken briefings. Preserve text fallback. Prefer internet voice, defer conventional telephone until authorised. Protect profiles, permit rollback and require owner approval for changes. | Preserve; R32-V remains not tested |

## Appendix B — Catalog-wide screening register

**176 catalog entries (including aliases, documentation and non-project entries), not 176 distinct audited repositories.** Individual retrieval was attempted for 117 linked catalog IDs. Evidence labels refer to actually retrieved material; partial responses or inaccessible links are not a full README review. All untested OS, network, licensing closure and security claims remain gates. A blank license is unknown, not permissive. The catalog URL is the source for C-only entries. Listed root paths are inspected directory names/manifests from GitHub listing, not all verified implementation files. No commit hashes were retrieved; do not pin those moving links directly in production.


### The Mothership — R05/R06/R13/R14

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [pi](https://github.com/earendil-works/pi) | S + D | MIT | 129.6k / 16,163 | Retain/pin | Official runtime, SDK/RPC/provider package; production adapter only; tree: apps, nix, packages, scripts, biome.json, flake.lock, flake.nix, package-lock.json, package.json |
| pi.dev†pi.dev | C | — | — / — | Reference only | Documentation/community; not a runtime dependency |
| [pi-chat](https://github.com/earendil-works/pi-chat) | D | Apache-2.0 | 446 / 16 | Defer | Chat automation overlap; Slack not initial approved channel; tree: src, biome.json, index.ts, package-lock.json, package.json, tsconfig.json, types.ts |
| [pi-skills](https://github.com/badlogic/pi-skills) | D | MIT | 2.7k / 27 | Selective dev reuse | Inspect individual skills; do not install a bundle or grant real access by default; tree: brave-search, browser-tools, gccli, gdcli, gmcli, transcribe, vscode, youtube-transcript |
| [absurd](https://github.com/earendil-works/absurd) | D | Apache-2.0 | 2.6k / 326 | Evaluate after native queue | PostgreSQL durability; avoid duplicate task state; tree: docs, habitat, scripts, sdks, skills/absurd, sql, tests, Makefile, absurdctl |
| Discord†discord.com | C | — | — / — | Reference only | Documentation/community; not a runtime dependency |

### Distros, Forks & Things Built on π — R05/R06/R08/R26

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [Appello Harness](https://github.com/Darktenebr01/appello-harness) | D | MIT | 0 / 80 | UI bake-off | Validate no mandatory account, OS support, Core-owned session lifecycle, provider login independence; tree: android, desktop, dist/desktop, docs, examples/qwen4-local, installer, patches/pi-auto-compact, portable, product |
| [Elflodge](https://github.com/elflodge/elflodge) | D | MIT | 12 / 358 | Deferred orchestrator | Structured unattended jobs; cap and sandbox need proof; tree: apps, docs, examples, packages, patches, skills, CONTEXT.md, Dockerfile, commitlint.config.js |
| [Harness203](https://github.com/mathaix/harness203) | D | Apache-2.0 | 22 / 52 | Defer | Browser extension accesses signed-in tabs; additional credential/data boundary; tree: bench, docs, scripts, skills, src, static, test, tools, ARCHITECTURE.md |
| [mu](https://github.com/qybaihe/mu) | D | MIT | 633 / 17,160 | Reference | Smaller model advisory decisions; never policy authority; tree: apps, bench, desktop, docs, kyrn, nix, packages, scripts, site |
| [oh-my-pi](https://github.com/can1357/oh-my-pi) | D | MIT | 42.0k / 51,697 | Defer alternate runtime | Fork/reimplementation drift; only after upstream Pi fails requirements; tree: assets, bazel, crates, docs, infra, nix, packages, patches, scripts |
| [Orbi](https://github.com/orbi-build/orbi) | D (partial) | AGPL-3.0 | — / — | Reference only | Automated release conflicts with initial owner production gate; no factory dependency |
| [pi-rs](https://github.com/jshachm/pi-rs) | D (partial) | — | — / — | Defer alternate runtime | Fork/reimplementation drift; only after upstream Pi fails requirements |
| [pix-mono](https://github.com/xynogen/pix-mono) | D (partial) | — | — / — | Defer alternate runtime | Fork/reimplementation drift; only after upstream Pi fails requirements |
| [rho](https://github.com/mikeyobrien/rho) | S + D | MIT | 380 / 459 | Selective reference/adapt | Always-on process and memory/heartbeat; no second canonical store; tree: apt, brain, cli, configs, docs, extensions, features, mobile/rho-android, platforms |
| [senpi](https://github.com/code-yeongyu/senpi) | D (partial) | — | — / — | Defer alternate runtime | Fork/reimplementation drift; only after upstream Pi fails requirements |
| [harness-remote](https://github.com/giuliastro/harness-remote) | D (partial) | — | — / — | UI/channel reference | Remote session control is sensitive; enforce private Core API, no raw agent/control port |
| [oh-my-singularity](https://github.com/DeprecatedLuke/oh-my-singularity) | D (partial) | — | — / — | Defer OMP-specific | Alternate runtime/UI ecosystem; not upstream Pi compatible by assumption |
| omp-cache-control | C | — | — / — | Defer OMP-specific | Requires alternate runtime, duplicated UI/hooks or auth state; reference only |
| [omp-deck](https://github.com/mcbarlowe/omp-deck) | D | — | 25 / 68 | Defer OMP-specific | Requires alternate runtime, duplicated UI/hooks or auth state; reference only; tree: apps, docs, packages/protocol, scripts, starter-extensions/maintenance-gate, starter-skills, Dockerfile, Start-OMP-Deck.cmd, Start-OMP-Deck.sh |
| [omp-desktop](https://github.com/Omnividente/omp-desktop) | D | MIT | 17 / 301 | Defer OMP-specific | Requires alternate runtime, duplicated UI/hooks or auth state; reference only; tree: docs, scripts, src-tauri, src, CODE_OF_CONDUCT.md, DESIGN.md, PRODUCT.md, eslint.config.js, index.html |
| omp-herdr-neighbors | C | — | — / — | Defer OMP-specific | Requires alternate runtime, duplicated UI/hooks or auth state; reference only |
| [omp-multi-auth](https://github.com/tuandinh0801/omp-multi-auth) | D | MIT | 16 / 62 | Defer OMP-specific | Requires alternate runtime, duplicated UI/hooks or auth state; reference only; tree: extensions, tests, package.json |
| omp-nav-lens | C | — | — / — | Defer OMP-specific | Requires alternate runtime, duplicated UI/hooks or auth state; reference only |
| omp-settings-ru | C | — | — / — | Defer OMP-specific | Requires alternate runtime, duplicated UI/hooks or auth state; reference only |
| omp-skill-doctor | C | — | — / — | Defer OMP-specific | Requires alternate runtime, duplicated UI/hooks or auth state; reference only |
| omp-statusline-studio | C | — | — / — | Defer OMP-specific | Requires alternate runtime, duplicated UI/hooks or auth state; reference only |
| [omp-swarm](https://github.com/tuandinh0801/omp-swarm) | D | MIT | — / 6 | Defer OMP-specific | Requires alternate runtime, duplicated UI/hooks or auth state; reference only; tree: assets, extensions, tests, package.json, tsconfig.json |
| omp-uzbek-ste | C | — | — / — | Defer OMP-specific | Requires alternate runtime, duplicated UI/hooks or auth state; reference only |
| omp-you-should-know | C | — | — / — | Defer OMP-specific | Requires alternate runtime, duplicated UI/hooks or auth state; reference only |
| PinkCollab | C | — | — / — | Defer OMP-specific | Alternate runtime/UI ecosystem; not upstream Pi compatible by assumption |
| t4-code | C | — | — / — | Defer OMP-specific | Alternate runtime/UI ecosystem; not upstream Pi compatible by assumption |

### Frontends — R04/R09/R19

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [agent-desktop](https://github.com/BaLaurent/agent-desktop) | D | AGPL-3.0 | 60 / 797 | Alternate UI evaluation | Compare only after first bake-off; duplicated runtime/extra stack risk; tree: build, config, docs, resources, scripts, src, types, CLAUDE.md, electron-builder.yml |
| [Pi Bot](https://github.com/pibotspace/PiBot) | D (partial) | — | — / — | Alternate UI evaluation | Compare only after first bake-off; duplicated runtime/extra stack risk |
| [pi-chamber](https://github.com/WillianQ/pi-chamber) | U | — | — / — | UI/channel reference | Remote session control is sensitive; enforce private Core API, no raw agent/control port |
| [pi-desktop](https://github.com/gustavonline/pi-desktop) | D (partial) | MIT | — / — | UI bake-off | Validate no mandatory account, OS support, Core-owned session lifecycle, provider login independence |
| [pi-gpui](https://github.com/bytesbay/pi-gpui) | S + D | MIT | 304 / 296 | UI bake-off | Validate no mandatory account, OS support, Core-owned session lifecycle, provider login independence; tree: assets, crates/host, docs, examples/plugins, extensions, packages/pi-gpui, resources, script, site |
| [pi-gui](https://github.com/minghinmatthewlam/pi-gui) | D | MIT | 1.6k / 933 | Alternate UI evaluation | Compare only after first bake-off; duplicated runtime/extra stack risk; tree: apps, docs, examples/desktop-extensions, packages, patches, plans, scripts, tools, video |
| [pi-inspire](https://github.com/XWIlluDelu/pi-inspire) | D | MIT | 2 / 306 | UI/channel reference | Remote session control is sensitive; enforce private Core API, no raw agent/control port; tree: connections, deploy/systemd, docdoki, docs, extensions, public, scripts, server, shared |
| [pi-mobile](https://github.com/ayagmar/pi-mobile) | D | MIT | 127 / 306 | UI/channel reference | Remote session control is sensitive; enforce private Core API, no raw agent/control port |
| [Pi^n](https://github.com/zhexusun10/Pi-n) | D | MIT | 16 / 966 | Alternate UI evaluation | Compare only after first bake-off; duplicated runtime/extra stack risk; tree: assets, backend, benchmark, crates/host, docs, engine, pi @ 968e938, public, scripts |
| [pi-remote-web-ui](https://github.com/VVander/pi-remote-web-ui) | D | — | 33 / 7 | UI/channel reference | Remote session control is sensitive; enforce private Core API, no raw agent/control port; tree: server, src, index.html, package-lock.json, package.json, pi-remote-web-ui.service, tsconfig.json, tsconfig.server.json, vite.config.ts |
| [pi-vscode](https://github.com/pithings/pi-vscode) | D | MIT | 196 / 32 | Optional developer client | Editor integration, not Foundry IDE or production authority; tree: assets, bridge, scripts, src, test, CLAUDE.md, package.json, pnpm-lock.yaml, rolldown.config.ts |
| [pi-web](https://github.com/agegr/pi-web) | D (partial) | — | — / — | UI/channel reference | Remote session control is sensitive; enforce private Core API, no raw agent/control port |
| [pi-web (jmfederico)](https://github.com/jmfederico/pi-web) | D (partial) | — | — / — | UI/channel reference | Remote session control is sensitive; enforce private Core API, no raw agent/control port |
| [pi-webman](https://github.com/steelburn/pi-webman) | D | MIT | 2 / 19 | UI/channel reference | Remote session control is sensitive; enforce private Core API, no raw agent/control port; tree: docs, examples, promo, scripts, src, ui, package-lock.json, package.json, tsconfig.json |
| [PiChamber](https://github.com/RyderAsKing/PiChamber) | S + D | MIT | 212 / 4,186 | UI bake-off | Validate no mandatory account, OS support, Core-owned session lifecycle, provider login independence; tree: bun-patches, docs, nix, packages, scripts, CLAUDE.md, Caddyfile, Dockerfile, GLOSSARY.md |
| [piclaw](https://github.com/rcarmo/piclaw) | D | MIT | 941 / 7,843 | Alternate UI evaluation | Compare only after first bake-off; duplicated runtime/extra stack risk; tree: artifacts, docs, patches, qualification, release, reports, runtime, scripts, skel |
| pilish | C | — | — / — | Optional developer client | Editor integration, not Foundry IDE or production authority |

### Extension Packs — R05/R13/R17/R26

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [agent-stuff](https://github.com/mitsuhiko/agent-stuff) | D | Apache-2.0 | 3.3k / 256 | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code; tree: commands, extensions, intercepted-commands, skills, themes, analyze-edits.py, package-lock.json, package.json |
| [agents (michalvavra)](https://github.com/michalvavra/agents) | D | — | 15 / 90 | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code |
| dot314 | C | — | — / — | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code |
| [pi-custom-packages](https://github.com/Blue-B/pi-custom-packages) | D | MIT | — / 73 | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code; tree: assets, packages, package.json |
| [pi-extensions (kcosr)](https://github.com/kcosr/pi-extensions) | D | MIT | 27 / 43 | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code; tree: agent-voice-adapter-reminder, apply-patch-tool, assistant, codemap, docs/design, scripts, session-followup-rules, skill-picker, toolwatch |
| [pi-extensions (MattDevy)](https://github.com/MattDevy/pi-extensions) | D | MIT | 170 / 204 | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code; tree: packages, scripts, tasks, CLAUDE.md, CODE_OF_CONDUCT.md, cspell.json, eslint.config.js, package-lock.json, package.json |
| [pi-extensions (narumiruna)](https://github.com/narumiruna/pi-extensions) | D | MIT | 844 / 5,943 | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code; tree: deprecated, docs, packages, scripts, test, biome.json, package-lock.json, package.json, prek.toml |
| pi-extensions (ogulcancelik) | C | — | — / — | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code |
| [pi-extensions (owainlewis)](https://github.com/owainlewis/pi-extensions) | D | MIT | 91 / 12 | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code |
| [pi-extensions (richardgill)](https://github.com/richardgill/pi-extensions) | D | — | 7 / 280 | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code |
| [pi-extensions (tmustier)](https://github.com/tmustier/pi-extensions) | D (partial) | — | — / — | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code |
| [pi-harness (aliou)](https://github.com/aliou/pi-harness) | D | — | 141 / 1,224 | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code; tree: commands, docs, hooks, packages, scripts, skills/find-skills, tests, tools, biome.json |
| [pi-hooks](https://github.com/prateekmedia/pi-hooks) | D | MIT | 97 / 121 | Dev pilot | Git checkpoint and rollback, not external transaction recovery |
| [pi-mono-extensions](https://github.com/emanuelcasco/pi-mono-extensions) | D (partial) | — | — / — | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code |
| pi-packages | C | — | — / — | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code |
| pi-stuffed | C | — | — / — | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code |
| [rhubarb-pi](https://github.com/qualisero/rhubarb-pi) | D | MIT | 12 / 24 | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code; tree: docs, e2e, extensions, hooks, scripts, shared, package-lock.json, package.json, tsconfig.json |
| [shitty-extensions](https://github.com/hjanuschka/shitty-extensions) | D | — | — / — | Selective reference | Inspect single module only; broad package duplicates hooks/tools and may install unreviewed code |

### Subagents & Multi-Agent — R08/R12/R15

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [pi-boomerang](https://github.com/nicobailon/pi-boomerang) | D | — | 291 / 23 | Reference/defer | Task lifecycle, branching, handoff and process management overlap; single broker |
| [pi-foreground-chains](https://github.com/nicobailon/pi-foreground-chains) | D | MIT | 40 / — | Reference/defer | Task lifecycle, branching, handoff and process management overlap; single broker; tree: SKILL.md |
| [pi-intercom](https://github.com/nicobailon/pi-intercom) | D | MIT | 645 / 192 | Reference/defer | Task lifecycle, branching, handoff and process management overlap; single broker; tree: broker, hosts, skills/pi-intercom, test, ui, attachment-freshness.ts, banner.png, cli.mjs, cli.test.ts |
| [pi-messenger](https://github.com/nicobailon/pi-messenger) | D | — | 762 / 63 | Reference/defer | Task lifecycle, branching, handoff and process management overlap; single broker; tree: crew, skills/pi-messenger-crew, tests, banner.png, config-overlay.ts, config.ts, feed.ts, handlers.ts, index.ts |
| [pi-side-chat](https://github.com/nicobailon/pi-side-chat) | D (partial) | — | — / — | Reference/defer | Task lifecycle, branching, handoff and process management overlap; single broker |
| [pi-subagents](https://github.com/nicobailon/pi-subagents) | S + D | MIT | 4.4k / 2,473 | Adapt | Scoped dispatch through central caps; no unmanaged subagent subprocess; tree: docs, examples/typed-gate, prompts, scripts, skills/council-mode, src, test, tools/oxlint/anti-slop, VISION.md |
| [roach-pi](https://github.com/tmdgusya/roach-pi) | D (partial) | — | — / — | Reference/defer | Task lifecycle, branching, handoff and process management overlap; single broker |
| [task-factory](https://github.com/patleeman/task-factory) | D (partial) | MIT (page/manifest) | — / — | Defer/screen | Not needed for minimal stack; individual source, license and interoperability review before promotion |
| [worksplice](https://github.com/whutlichao/worksplice) | D (partial) | — | — / — | Reference/defer | Task lifecycle, branching, handoff and process management overlap; single broker |

### Context, Memory & Compaction — R09/R10/R13

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [pi-custom-compaction](https://github.com/nicobailon/pi-custom-compaction) | D | MIT | 42 / 7 | Compare against built-in | Preserve originals and final tool authorization; no command rewrite bypass; tree: commands, events, policy, runtime, summary, test, banner.png, index.ts, package-lock.json |
| [pi-hermes-memory](https://github.com/chandra447/pi-hermes-memory) | S + D | MIT (page/manifest) | 555 / 328 | Memory candidate/reference | No second canonical memory; inspect deletion, privacy, provenance and code-promotion; tree: docs, openspec, scripts, src, tests, website, CLAUDE.md, mise.toml, package-lock.json |
| [pi-memory-workbench](https://github.com/nicobailon/pi-memory-workbench) | S + D | MIT | 9 / 2 | Memory candidate/reference | No second canonical memory; inspect deletion, privacy, provenance and code-promotion; tree: assets, tests, index.ts, memory-digest.ts, memory-events.ts, memory-lint.ts, memory-recall.ts, memory-schema.ts, memory.ts |
| [pi-rtk-optimizer](https://github.com/MasuRii/pi-rtk-optimizer) | D (partial) | — | — / — | Compare against built-in | Preserve originals and final tool authorization; no command rewrite bypass |

### Workflow & Autonomy — R12/R14/R15/R26

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [pi-autoresearch](https://github.com/nicobailon/pi-autoresearch) | D (partial) | — | — / — | Experiment pilot | Model Lab isolated experiments, bounded iterations; no auto production promotion |
| [pi-binder](https://github.com/andykog/pi-binder) | D | MIT | 62 / 45 | Dev pilot | Evidence/decision artifacts, not central append-only audit; tree: docs, src, test, package-lock.json, package.json, release-please-config.json, tsconfig.json |
| [pi-coding-harness](https://github.com/0xZeus1111/pi-coding-harness) | D | MIT | 6 / 174 | QA pilot/reference | Deterministic tests, exact artifact and capped independent review; no self-approval; tree: assets, docs, scripts, tests, tools, USAGE.md, package.json |
| [pi-goal](https://github.com/mrq1911/pi-goal) | S + D | MIT | — / 2 | Adapt | Goal evidence and stop loop, cap iterations, separate approval/verification; tree: src, test, biome.json, package-lock.json, package.json, tsconfig.build.json, tsconfig.json, vitest.config.ts |
| [pi-interactive-shell](https://github.com/nicobailon/pi-interactive-shell) | D (partial) | — | — / — | Optional dev | Interactive PTY, user takeover, no unrestricted production shell |
| [pi-model-switch](https://github.com/nicobailon/pi-model-switch) | D | MIT (page/manifest) | 102 / 19 | Reference/adapt | Core alone approves actual route, fallback, account, budget and model pin; tree: test, index.ts, package.json, tsconfig.json |
| [pi-prompt-template-model](https://github.com/nicobailon/pi-prompt-template-model) | D (partial) | — | — / — | Reference/adapt | Core alone approves actual route, fallback, account, budget and model pin |
| [pi-tl](https://github.com/aholbreich/pi-tl) | S + D | MIT | 3 / 146 | Dev pilot | Git tasks, claims and dependencies; no personal/business canonical store; tree: docs, features, scripts, src, tests, cucumber.mjs, eslint.config.mjs, knip.json, package-lock.json |

### UI & Interaction — R04/R19/R32

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [better-pi-voice](https://github.com/sfgartland/better-pi-voice) | D | MIT | 0 / 76 | Defer input research | Input only; VoiceStudio-only TTS remains unchanged; cloud STT not offline; tree: docs, media, scripts, src, test-support, CLAUDE.md, biome.json, bun.lock, index.test.ts |
| [pi-annotate](https://github.com/nicobailon/pi-annotate) | D | MIT | 326 / 49 | Optional dev UX | Structured UI concepts; custom TUI widgets may fail in RPC/headless; tree: chrome-extension, test, banner.png, demo.mp4, index.ts, package.json, remote.ts, types.ts |
| [pi-canvas](https://github.com/jyaunches/pi-canvas) | D | MIT | 25 / 19 | Optional dev UX | Structured UI concepts; custom TUI widgets may fail in RPC/headless; tree: canvas, media, pi-extension, CLAUDE.md, index.ts, package.json, tsconfig.json |
| pi-claude-code-ui | C | — | — / — | Defer cosmetic UX | Low priority; custom GUI rendering and privacy concerns |
| pi-clickable-paths | C | — | — / — | Defer cosmetic UX | Low priority; custom GUI rendering and privacy concerns |
| pi-code-render | C | — | — / — | Defer cosmetic UX | Low priority; custom GUI rendering and privacy concerns |
| [pi-design-deck](https://github.com/nicobailon/pi-design-deck) | D | — | 295 / 26 | Optional dev UX | Structured UI concepts; custom TUI widgets may fail in RPC/headless; tree: form, prompts, skills/design-deck, banner.png, deck-schema.ts, deck-server.test.ts, deck-server.ts, export-html.ts, generate-prompts.ts |
| [pi-interview-tool](https://github.com/nicobailon/pi-interview-tool) | D | — | 316 / 112 | Optional dev UX | Structured UI concepts; custom TUI widgets may fail in RPC/headless; tree: bin, form, async-interview.test.ts, banner.png, bun.lock, completion.test.ts, example-questions.json, index.test.ts, index.ts |
| pi-powerline-footer | C | — | — / — | Defer cosmetic UX | Low priority; custom GUI rendering and privacy concerns |
| pi-screenshots-picker | C | — | — / — | Defer cosmetic UX | Low priority; custom GUI rendering and privacy concerns |
| [pi-skill-palette](https://github.com/nicobailon/pi-skill-palette) | D (partial) | — | — / — | Selective dev reuse | Inspect individual skills; do not install a bundle or grant real access by default |
| pi-super-curl | C | — | — / — | Defer | Generic network capability is a bypass risk; use governed connectors |
| pi-tool-display | C | — | — / — | Defer cosmetic UX | Low priority; custom GUI rendering and privacy concerns |

### Safety & Permissions — R17/R18/R21

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [keyshroud](https://github.com/dinhkarate/keyshroud) | D | MIT (advertised) | — / — | Evaluate | Secret vault/broker; masked output not a security boundary |
| [pi-permission-system](https://github.com/MasuRii/pi-permission-system) | S + D | MIT | 178 / 104 | Adapt defense-in-depth | Not substitute for gateway and OS enforcement; tree: config, schemas, scripts, src, tests, index.ts, package-lock.json, package.json, tsconfig.json |
| [pi-rewind-hook](https://github.com/nicobailon/pi-rewind-hook) | D (partial) | — | — / — | Dev pilot | Git checkpoint and rollback, not external transaction recovery |
| [pi-ssh-remote](https://github.com/cv/pi-ssh-remote) | D (partial) | — | — / — | Defer | Remote filesystem/process policy and host verification needed |

### Notifications & Chat Bridges — R04/R16/R19

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [pi-discord](https://github.com/nicobailon/pi-discord) | D (partial) | — | — / — | Defer | Discord not approved initial integration |
| [pi-notification-extension](https://github.com/lsj5031/pi-notification-extension) | D | MIT | 7 / 4 | Selective adapter | Dispatch only; choose one dev notifier, scoped user/channel and redaction |
| [pi-notify](https://github.com/ferologics/pi-notify) | D (partial) | — | — / — | Selective adapter | Dispatch only; choose one dev notifier, scoped user/channel and redaction |
| [pi-notify-pp](https://github.com/kim0/pi-notify-pp) | D (partial) | — | — / — | Selective adapter | Dispatch only; choose one dev notifier, scoped user/channel and redaction |
| [pi-telegram](https://github.com/badlogic/pi-telegram) | D | MIT (page/manifest) | 325 / 7 | Selective adapter | Dispatch only; choose one dev notifier, scoped user/channel and redaction; tree: index.ts, package.json, screenshot.orig.png, screenshot.png |
| [pushary-pi](https://github.com/Pushary/pushary-pi) | D | MIT | 0 / 3 | Reject core | Paid external phone service; consequential approvals inside authenticated AARVAK; tree: src, package.json, tsconfig.build.json, tsconfig.json |

### Skills — R13/R16/R26

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| agentswarm-pi | C | — | — / — | Reject default | External task registration/submission not within initial policy |
| [pi-agent-codebase-workflows](https://github.com/PriNova/pi-agent-codebase-workflows) | D | MIT | 83 / 24 | Selective dev reuse | Inspect individual skills; do not install a bundle or grant real access by default; tree: docs, prompts, skills, package.json |
| [pi-amplike](https://github.com/pasky/pi-amplike) | D | MIT | 215 / 69 | Selective dev reuse | Inspect individual skills; do not install a bundle or grant real access by default |
| [pi-skills (badlogic)](https://github.com/badlogic/pi-skills) | D | MIT | 2.7k / 27 | Selective dev reuse | Inspect individual skills; do not install a bundle or grant real access by default; tree: brave-search, browser-tools, gccli, gdcli, gmcli, transcribe, vscode, youtube-transcript |
| pi-skills (ferologics) | C | — | — / — | Selective dev reuse | Inspect individual skills; do not install a bundle or grant real access by default |
| [pi-skills (PSPDFKit-labs)](https://github.com/PSPDFKit-labs/pi-skills) | D | — | 17 / 46 | Selective dev reuse | Inspect individual skills; do not install a bundle or grant real access by default |

### Providers & Model Access — R06/R07/R20

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [groq-anthropic-bridge](https://github.com/badlogic/groq-anthropic-bridge) | D | — | — / — | Defer provider bridges | Provider terms/client authorization, credentials/billing and cloud dependencies |
| [meridian](https://github.com/rynfar/meridian) | D (partial) | — | — / — | Defer provider bridges | Provider terms/client authorization, credentials/billing and cloud dependencies |
| [pi-anthropic-auth](https://github.com/gotgenes/pi-anthropic-auth) | D (partial) | — | — / — | Defer provider bridges | Provider terms/client authorization, credentials/billing and cloud dependencies |
| [pi-antigravity-native](https://github.com/roddcode/pi-antigravity-native) | D | MIT | 4 / 65 | Defer provider bridges | Provider terms/client authorization, credentials/billing and cloud dependencies; tree: compat, docs, src, tests, ARCHITECTURE.md, THIRD_PARTY_NOTICES.md, package.json, pnpm-lock.yaml, pnpm-workspace.yaml |
| [pi-gitlab-duo](https://github.com/badlogic/pi-gitlab-duo) | D | MIT | 11 / 8 | Defer optional providers | Cloud/account dependency, no initial owner demand; native provider first |
| [pi-llama-cpp](https://github.com/gsanhueza/pi-llama-cpp) | D | MIT | 37 / 141 | Evaluate local integration | Try native compatible endpoint first; local weights and endpoint require test |
| [pi-morse-provider](https://github.com/trymorse/pi-morse-provider) | D | MIT | 0 / — | Defer optional providers | Cloud/account dependency, no initial owner demand; native provider first; tree: scripts, test, index.ts, models.ts, package.json, tsconfig.json, vitest.config.ts |
| [pi-synthetic](https://github.com/aliou/pi-synthetic) | D | — | 38 / 231 | Defer optional providers | Cloud/account dependency, no initial owner demand; native provider first |

### MCP, ACP & Code Intelligence — R05/R16/R26

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [aft](https://github.com/cortexkit/aft) | D | MIT | 357 / 22,846 | Dev code-index pilot | Select one; source permissions, incremental index, not Observatory/general graph; tree: assets, benchmarks, crates, docs, grammars, packages, scripts, spec, spikes |
| [mcp-to-pi-tools](https://github.com/nicobailon/mcp-to-pi-tools) | D | MIT (page/manifest) | 18 / 46 | Defer code generation | Stable tools only, review generated packages and schema version |
| [pi-acp](https://github.com/svkozak/pi-acp) | D | MIT | 837 / 288 | Optional editor adapter | Useful dev integration after Core, not replacement agent runtime; tree: scripts, src, test, CLAUDE.md, eslint.config.js, package-lock.json, package.json, tsconfig.json, tsup.config.ts |
| [pi-agent-scip](https://github.com/austinm911/pi-agent-scip) | D (partial) | — | — / — | Dev code-index pilot | Select one; source permissions, incremental index, not Observatory/general graph |
| [pi-codeindex](https://github.com/akaza21/pi-codeindex) | D (partial) | — | — / — | Dev code-index pilot | Select one; source permissions, incremental index, not Observatory/general graph |
| [pi-free-search](https://github.com/terry2010/pi-free-search) | D | MIT | 0 / 14 | Evaluate online connector | No key does not mean offline; query egress and source quality; tree: extensions, test, llms-install.md, llms.txt, package-lock.json, package.json |
| [pi-gitnexus](https://github.com/tintinweb/pi-gitnexus) | D (partial) | — | — / — | Dev code-index pilot | Select one; source permissions, incremental index, not Observatory/general graph |
| [pi-mcp-adapter](https://github.com/nicobailon/pi-mcp-adapter) | D (partial) | MIT | — / — | Adapt | One MCP tool registry; per-call gate, lazy auth disabled, scoped results |
| [pi-mcp-bridge](https://github.com/XWIlluDelu/pi-mcp-bridge) | D (partial) | — | — / — | Defer exposure | MCP server off externally; session data and actions sensitive |

### Sandboxes & Isolation — R05/R07/R17

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [gondolin](https://github.com/earendil-works/gondolin) | D | Apache-2.0 | 2.6k / 635 | Sandbox bake-off | Whole-process control; verify OS, mounts, network, secret isolation; tree: docs, guest, host, images, native, packages, scripts, Makefile, RELEASING.md |
| [nono](https://github.com/nolabs-ai/nono) | D (partial) | Apache-2.0 | — / — | Sandbox bake-off | Whole-process control; verify OS, mounts, network, secret isolation |
| [pi-coding-agent-container](https://github.com/gni/pi-coding-agent-container) | D | MIT | 57 / 38 | Sandbox bake-off | Whole-process control; verify OS, mounts, network, secret isolation; tree: config, src, Dockerfile, Dockerfile.zonzon, Makefile, docker-compose.yml, tests.md |
| [pi-less-yolo](https://github.com/cjermain/pi-less-yolo) | D | Apache-2.0 | 177 / 315 | Sandbox bake-off | Whole-process control; verify OS, mounts, network, secret isolation; tree: docs, tasks/pi, Dockerfile, entrypoint.sh, mise-release.asc, renovate.json |

### Sessions, Observability & Cost — R09/R19/R20/R21

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| [agent-cost-dashboard](https://github.com/mrexodia/agent-cost-dashboard) | D (partial) | — | — / — | Read-only telemetry candidate | Not budget enforcement; quota and actual usage reconciliation |
| [claude-tap](https://github.com/liaohch3/claude-tap) | D | MIT | 3.4k / 406 | Synthetic diagnostics only | API interception may expose confidential prompts and tokens; tree: claude_tap, docs, scripts, tests, CODE_OF_CONDUCT.md, pyproject.toml, uv.lock |
| CodexBar | C | — | — / — | Defer platform-specific | Mac platform scope; not initial Windows/Linux solution |
| [pi-session-manager](https://github.com/Dwsy/pi-session-manager) | D | MIT (page/manifest) | 213 / 1,334 | Session UX reference | Canonical scoped sessions owned by Core; never global scans; tree: agent-docs, archive, docs, extensions, packages/runtime-sdk, public, scripts, settings-review, src-tauri-cli |
| [pi-share-hf](https://github.com/badlogic/pi-share-hf) | D (partial) | — | — / — | Reject default | Uploads session data; explicit governed data export only |
| [pi-sub](https://github.com/marckrenn/pi-sub) | D | MIT (page/manifest) | 38 / 271 | Read-only telemetry candidate | Not budget enforcement; quota and actual usage reconciliation |
| [pisesh](https://github.com/Blue-B/pisesh) | D (partial) | — | — / — | Session UX reference | Canonical scoped sessions owned by Core; never global scans |

### Review & QA — R26/R30

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| pi-diff-review | C | — | — / — | QA pilot/reference | Deterministic tests, exact artifact and capped independent review; no self-approval |
| pi-review | C | — | — / — | QA pilot/reference | Deterministic tests, exact artifact and capped independent review; no self-approval |
| pi-review-loop | C | — | — / — | QA pilot/reference | Deterministic tests, exact artifact and capped independent review; no self-approval |
| pi-review-loop (nicobailon) | C | — | — / — | QA pilot/reference | Deterministic tests, exact artifact and capped independent review; no self-approval |
| pi-terminal-bench | C | — | — / — | QA pilot/reference | Deterministic tests, exact artifact and capped independent review; no self-approval |

### Toys & Eye Candy — Outside core

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| pi-doom | C | — | — / — | Reject/defer | Non-core toy or separate TTS inconsistent with voice decision |
| pi-dosbox | C | — | — / — | Reject/defer | Non-core toy or separate TTS inconsistent with voice decision |
| voipi | C | — | — / — | Reject/defer | Non-core toy or separate TTS inconsistent with voice decision |

### Setups & Dotfiles — R13/R26

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| .agents | C | — | — / — | Reference only | Example configuration; never load foreign dotfiles or bulk installers |
| dotfiles (zenobi-us) | C | — | — / — | Reference only | Example configuration; never load foreign dotfiles or bulk installers |
| LazyPi | C | — | — / — | Reference only | Example configuration; never load foreign dotfiles or bulk installers |
| monopi | C | — | — / — | Reference only | Example configuration; never load foreign dotfiles or bulk installers |
| pi-config (HazAT) | C | — | — / — | Reference only | Example configuration; never load foreign dotfiles or bulk installers |
| pi-config (vtemian) | C | — | — / — | Reference only | Example configuration; never load foreign dotfiles or bulk installers |
| pi-setup | C | — | — / — | Reference only | Example configuration; never load foreign dotfiles or bulk installers |

### Friends of π — R05/R08/R10/R20/R26

| Candidate / source | Evidence | License displayed | Stars / commits observed | Decision | Reuse seam / reason |
|---|---|---|---|---|---|
| agent-manager | C | — | — / — | Reference/defer | Task lifecycle, branching, handoff and process management overlap; single broker |
| bitrouter | C | — | — / — | Reference/adapt | Core alone approves actual route, fallback, account, budget and model pin |
| bug-hunter | C | — | — / — | QA pilot/reference | Deterministic tests, exact artifact and capped independent review; no self-approval |
| claude_codex_bridge | C | — | — / — | Reference/defer | Task lifecycle, branching, handoff and process management overlap; single broker |
| gob | C | — | — / — | Reference/defer | Task lifecycle, branching, handoff and process management overlap; single broker |
| hcom | C | — | — / — | Reference/defer | Task lifecycle, branching, handoff and process management overlap; single broker |
| JustSessions | C | — | — / — | Defer platform-specific | Mac platform scope; not initial Windows/Linux solution |
| magic-context | C | — | — / — | Memory candidate/reference | No second canonical memory; inspect deletion, privacy, provenance and code-promotion |
| mco | C | — | — / — | Model Lab reference | Compare authorised models with same fixtures/budget; no automatic routing |
| memorix | C | — | — / — | Memory candidate/reference | No second canonical memory; inspect deletion, privacy, provenance and code-promotion |
| Muxflow | C | — | — / — | UI/channel reference | Remote session control is sensitive; enforce private Core API, no raw agent/control port |
| opencode-power-pack | C | — | — / — | Selective dev reuse | Inspect individual skills; do not install a bundle or grant real access by default |
| Remembrance | C | — | — / — | Memory candidate/reference | No second canonical memory; inspect deletion, privacy, provenance and code-promotion |
| Software Factory | C | — | — / — | Reference only | Automated release conflicts with initial owner production gate; no factory dependency |
| TokenOps | C | — | — / — | Read-only telemetry candidate | Not budget enforcement; quota and actual usage reconciliation |
| yylo | C | — | — / — | Reference/defer | Task lifecycle, branching, handoff and process management overlap; single broker |

**Screening tally:** 117 entries with some individual documentary/source evidence, 1 inaccessible individual retrieval, 58 catalog-only entries. Alias and informational entries included; no claim of individual execution testing.

## Appendix C — Review sign-off record

- Repository source snapshot: moving public pages only; immutable commit hashes pending.
- Actual source-level coverage: selected manifests, entries and memory-recall source (section 5), plus upstream protocol docs. No full checkout for Appello/GPUI/Absurd; no complete dependency graph scan or negative security tests.
- Approved requirements preserved: 40 R01–R20 grouped requirements, 24 later R21–R32 rows retained for compatibility. All test statuses: Not tested.
- Candidate promotions: zero. Production changes: zero. Saved baseline edits: zero.
- Next action: owner approves or adjusts the P0 bake-off and dependency promotion plan. Obtain current repository snapshots and accessible newer specification exports before asserting exhaustive parity with original or later decisions.
