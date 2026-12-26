# P1 Native Foundation Status

Status: IN PROGRESS

## Completed

- AARVAK-owned Rust contracts and worker crate exist.
- Pi runtime availability is recorded (`@earendil-works/pi-coding-agent@1.12.0`).
- Pi GPUI is forked into `vendor/pi-gpui` from upstream `v0.3.2`.
- Upstream provenance and commit are recorded in `vendor/pi-gpui/AARVAK_FORK.md`.
- No Warp source is imported into the fork.

## Remaining P1 work

- Rename visible application metadata and executable/package identity to AARVAK.
- Add Bernard's versioned default profile.
- Connect the AARVAK worker adapter to Pi JSONL RPC with request IDs, events, cancellation, and exit handling.
- Add trusted workspace selection and Git status/diff actions.
- Verify local/offline model execution and one permitted provider route.
- Build the fork on Windows and record exact toolchain/dependency versions.

## Acceptance status

P1 acceptance remains `NOT RUN` until the native build, RPC integration, offline model, workspace, and Git evidence are recorded.
