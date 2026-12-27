# Pi ecosystem replacement and reuse candidates

**Sources:** <https://pi.dev/packages> and <https://github.com/thevibeworks/awesome-pi-agent>  
**Policy:** discovery only. No item below is approved for installation solely by appearing here. Exact source, version, license, Windows/Linux support, Pi 1.12 RPC compatibility and rollback must be verified first.

| Current/internal capability | Established candidate | Recommendation |
|---|---|---|
| AARVAK scheduler | `@alphacoder-v0/pi-loops` | Do not replace V0.1.0 scheduler yet. Compare after dispatch, recovery and Windows tests pass. Useful later for stateful loops/inbox/checker patterns. |
| MCP integration | Pi 1.12 `builtin:mcp` | Already the preferred established alternative. Do not add `pi-mcp-adapter` unless a demonstrated built-in gap exists. |
| Account/profile switching | `pi-accounts` / `@narumitw/pi-accounts` | Isolated PoC only. Pi Setups remain safer when credentials are process-global or concurrent identity isolation is unclear. |
| Goal continuation | `pi-goal` / `@hcflabs/pi-goal` | Internal goal records already provide durable authority. Reuse only bounded continuation/reviewer logic without creating a second canonical goal store. |
| Development task board | `@aholbreich/pi-tl` | Candidate for repository-scoped `.tl/` tasks. Do not mirror the same tasks into two writable stores. |
| Delegation/subagents | `pi-subagents` / `@nijaru/pi-subagents` | Candidate if actual Pi 1.12 RPC lifecycle, cancellation and central 3/1/20/2 limits are enforceable. |
| Background shell tasks | `pi-background-tasks` | Avoid unless it provides a distinct non-agent shell requirement. Existing AARVAK worker already owns detached run lifecycle. |
| General interactive terminal | `pi-interactive-shell` | Compare its lifecycle concepts against `pi-gpui/src/pty.rs`; do not replace existing ConPTY/Unix PTY without a clear capability win. |
| Lightweight terminal tools | `pi-persistent-term`, `@ian-pascoe/pi-termctrl` | Alternatives if `pi-interactive-shell` is TUI-only or adds unmanaged binaries. |
| Search/fetch research | `pi-web-access` | Preferred candidate for one authorised search/fetch route after egress, output-cap and RPC review. |
| Keyless/multi-engine research | `pi-free-search` | Secondary candidate. Avoid silent multi-provider fan-out or claims of unlimited/reliable free service. |
| Configured web search | Official Brave Search skill | Good controlled alternative where the owner supplies an authorised API key. |
| Browser automation | Official `pi-skills` browser-tools or `pi-browser-debug` | Reuse an isolated Chromium profile and loopback-only debugging. No embedded browser is required for V0.1.0. |
| Code review assistance | `pi-lens` | Optional supplement only. Compiler/test receipts remain authoritative. |
| Guardrail prompts/hooks | `@aliou/pi-guardrails` | May supplement UX but is not a sandbox or replacement for deterministic approval/path/network enforcement. |
| Local speech-to-text | `@earendil-works/pi-voice` | Optional isolated PoC; adapt the audio backend to GPUI rather than assuming TUI controls work in RPC. |
| Durable workflows | `@earendil-works/pi-durable` | V0.2.0 isolated spike only; do not add a second production runtime or migrate current state in V0.1.0. |
| Web/mobile client | Pi Roam | Future reference only; alpha status and external-service implications make it unsuitable as the current desktop UI replacement. |

## Components that should remain internal for V0.1.0

- Workspace boundary and trusted-path validation.
- Run admission limits and durable run ledger.
- Exact-action approval records and deterministic enforcement.
- Canonical goal/run/schedule/evidence references.
- Native GPUI owner-facing views.
- Release authority and manual-update policy.

External extensions execute with host privileges unless separately contained. Package adoption must not bypass AARVAK admission, approval, workspace, network, credential, cancellation or evidence controls.
