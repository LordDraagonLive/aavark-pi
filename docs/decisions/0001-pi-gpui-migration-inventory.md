# ADR-0001: Pi GPUI migration inventory

Status: Proposed

## Repository state

- Remote: `https://github.com/LordDraagonLive/aavark-pi.git`
- Baseline branch: `master`
- Baseline commit: `166d3ad`
- Working branch: `feature/pi-gpui-foundation`
- Remote branches retained: `master` only
- Pre-checkout files backed up outside the repository at `../Aarvak-pi-precheckout-20261226-145146`

## Findings

The current `master` tree is a large Warp-derived Rust application. It contains Warp-specific packages, scripts, workflows, assets, skills, and references, but no Pi GPUI integration or pinned upstream Pi runtime.

## Retention/deletion decision

This initial migration does not delete source files. Deletion requires an owner-reviewed inventory and a verified backup/tag. The legacy source must remain recoverable before any destructive cleanup.

Proposed next steps:

1. Create a recoverable legacy tag from `master` after owner confirmation.
2. Capture the selected Pi GPUI and upstream Pi revisions, licenses, notices, and lockfiles.
3. Build a minimal native foundation in a bounded module or imported upstream tree.
4. Remove only confirmed Warp-only runtime, authentication, cloud, and release paths in a follow-up PR.

No proprietary Warp backend or service code may be copied into the AARVAK implementation.
