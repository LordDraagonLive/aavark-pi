# AARVAK V1 Repository-Ready Specification

## Deliverables

Massa, the revised specification is complete as a standalone repository bootstrap document. It incorporates the latest approved V1 scope, the revised release workflow, selective upstream intake, disposable development data policy, Bernard/Pi architecture, VoiceStudio, Galaxies/Space, PostgreSQL/pgvector, the Observatory, and the longer-term architectural context.

The two repository-ready versions are:

[**AARVAK V1 Repository-Ready Specification — Markdown**](sandbox:/mnt/data/AARVAK_V1_Repository_Spec.md)

[**AARVAK V1 Repository-Ready Specification — Word document**](sandbox:/mnt/data/AARVAK_V1_Repository_Spec.docx)

The Markdown version is intended to be committed directly into the new AARVAK repository and supplied to the coding agent. The Word version contains the same specification in a more readable long-form format.

## Important research findings incorporated into the specification

The most useful finding is that **Pi is now explicitly supported by Warp as a local third-party CLI coding agent**. Warp detects Pi and provides it with the rich input editor, code-review comments, code attachments as context, vertical-tab metadata, tab configurations and Remote Control. That means our starting point is considerably stronger than simply opening an arbitrary terminal and manually embedding Pi. citeturn611458view0

There is, however, a concrete limitation we need to account for. Warp currently states that third-party CLI agents such as Pi **do not appear in the Conversation Panel or Agent Management Panel**. Pi also does not currently receive Warp's agent-notification integration. The specification therefore deliberately avoids assuming that Bernard will automatically inherit every Warp-managed-agent UI. The first implementation reuses Pi's existing pane/tab integration; only if that proves inadequate do we add a narrow AARVAK Bernard-runs/status bridge. citeturn611458view0

Warp already documents Planning, Task Lists, Skills, Rules, MCP, permissions and full-terminal execution as agent capabilities. Skills can provide reusable project/global procedures. These are the primitives the specification now uses for the practical AARVAK flow of **objective -> plan -> tasks -> execution/delegation -> test/review -> completion**, rather than creating another large automation subsystem. citeturn880284search0turn880284search1

One correction from our earlier assumptions is also captured explicitly: the current public documentation clearly verifies **Planning and Task Lists**, but I did not find equally solid evidence for a separate local object literally named **Goals**. Consequently, the spec treats an AARVAK Goal as the durable objective layer and instructs the developer to bind it to a suitable native object if source inspection finds one; otherwise it remains a very small metadata layer around Pi's authoritative plan/tasks. That prevents us from building an unnecessary goals subsystem based on an unverified assumption. citeturn880284search0

Warp also explicitly documents running multiple local coding agents in separate tabs and Git worktrees, with separate branches, ownership boundaries, validation commands and review before integration. That directly supports the development/delegation model we wanted for Bernard and is reflected throughout the specification. citeturn635530view0

## Repository and release model

The specification fixes `master` as AARVAK's default/main branch. Upstream Warp also currently uses `master`, and its repository already exposes source bootstrap, build and presubmit commands that the AARVAK bootstrap process can reuse as its initial baseline. Warp also has an existing substantial CI workflow, so the developer is instructed to reuse viable portions rather than rebuilding CI blindly. citeturn550820search0turn993740search4turn236981search0

The approved feature flow is now explicit:

```text
AARVAK master
      |
      +--> feature branch OR isolated Git worktree
                 |
                 v
          implement feature
                 |
          test / validate
                 |
             push branch
                 |
                 v
        PR -> AARVAK master
                 |
          required CI checks
                 |
           owner review
                 |
            owner approval
                 |
               merge
                 |
                 v
        master release pipeline
                 |
        Windows + Linux builds
                 |
          AARVAK release
                 |
         AARVAK release feed
                 |
                 v
     installed AARVAK detects update
```

The specification uses the Bernard VoiceStudio feature as the concrete example: isolate the VoiceStudio work in a branch/worktree, implement and test it, push it, open the PR against `master`, have the owner review it, allow required CI to complete, then merge. GitHub supports protected branches that can require approving reviews and status checks before a protected branch accepts changes. citeturn474618search6

PR validation and release publication are deliberately separate. A PR can compile, lint, test and package-check, but **cannot publish an AARVAK release**. Publication starts only from reviewed code after it reaches `master`.

Release numbering remains an implementation decision to settle while developing, as requested. The document gives `0.1.0-alpha.N -> beta -> 1.0.0` only as one possible convention and defines the invariants instead: versions must be monotonic, map to one exact `master` commit, prevent duplicate releases and be comparable by the application.

Release concurrency and idempotency are also covered. GitHub Actions supports concurrency controls, so the release workflow can prevent overlapping publication jobs. The spec additionally requires checking commit/tag identity before publication and making failed-release reruns reuse the same intended version rather than generating another release. citeturn474618search1turn474618search3

## AARVAK update path and selective upstream intake

A key verified issue is that a self-built upstream `warp-oss` binary does **not** automatically inherit Warp's production update mechanism. Official Warp builds check Warp's own release infrastructure, while source builds are intended for development/auditing and do not receive that auto-update behaviour. AARVAK therefore needs its own feed/update implementation; this cannot safely be assumed to work automatically after the fork. citeturn993740search1turn993740search2

The specification consequently defines:

```text
AARVAK app
   |
check AARVAK feed
   |
receive version + commit + artefact metadata
   |
compare installed version
   |
show "Update available"
   |
user chooses update/download
   |
verify AARVAK artefact checksum/signature metadata
   |
install/update
```

The first V1 implementation is allowed to notify the user and launch/download the verified installer rather than requiring a completely silent background updater. The important acceptance condition is that the running AARVAK application discovers **AARVAK releases from the AARVAK feed**, never the upstream Warp release feed.

The release section also includes SHA-256 integrity checks and optionally build provenance attestations when the repository/account supports them. GitHub provides artefact attestations that associate a built artefact with its repository, commit and workflow provenance. citeturn474618search0

Upstream intake is deliberately asymmetric. The AARVAK repository keeps an `upstream` remote, but there is **no blanket upstream merge**:

```text
fetch upstream
     |
identify one wanted change
     |
inspect relevant commits/dependencies
     |
create upstream/<change> branch from AARVAK master
     |
selectively cherry-pick or manually port
     |
run AARVAK CI
     |
PR -> master
     |
owner review
     |
merge
```

This means Warp can continue evolving rapidly without forcing every product decision, UI change or architectural dependency into AARVAK.

## V1 architecture and development policy

The document retains the previously approved knowledge architecture in full: PostgreSQL plus pgvector, Space as the global scope/view, top-level Galaxies, one primary owning Galaxy per canonical node, optional secondary memberships without duplicating content or embeddings, typed relationships, bounded progressive retrieval, version/history behaviour, soft deletion and ownership transfer.

Development data policy is now much more explicit. Until V1 completion:

- PostgreSQL development data is disposable.
- AARVAK memory is disposable.
- Schema resets and destructive changes are allowed.
- No backwards-compatible migration guarantee is required.
- No backup/restore guarantee is required.

The spec nevertheless requires safeguards so a developer command cannot accidentally reset an unrelated database: explicit development/test environment, AARVAK development database-name checking, an additional destructive-operation opt-in, isolated CI databases and no production-like connection strings committed to the repository.

The Observatory remains **3D preferred**, with a 2D implementation accepted only after an early 3D prototype demonstrates a genuine maintainability, graphics-framework or cross-platform blocker. The graph projection is separated from canonical knowledge data so the renderer can change without changing AARVAK's knowledge semantics.

VoiceStudio remains a hard V1 criterion. Warp already contains voice-input UI and supports microphone interaction on Windows and Linux, which gives the implementation useful existing UI/permission behaviour to inspect. The AARVAK speech pipeline nevertheless replaces or bypasses the existing transcription provider so Bernard uses VoiceStudio for the required speech path. citeturn993740search0

The V1 voice acceptance test requires the user to speak a multi-step request, have its final transcription reach Bernard/Pi, receive Bernard's textual result, hear Bernard speak it through VoiceStudio, interrupt that speech, and immediately continue the same conversation without restarting the application.

Additional connectors remain optional during development. ERPNext/Frappe, GitHub, email/calendar, Notion, Telegram, Beyond Budget, browser automation and other integrations can be tested opportunistically, but none blocks V1 unless it becomes necessary for one of the core requirements.

The specification also includes explicit decision gates, acceptance criteria for every major milestone, known risks, open technical questions, a decision log structure, suggested module boundaries, repository bootstrap instructions and a post-V1 roadmap so a coding agent understands where the architecture is intended to grow without expanding the current release scope.