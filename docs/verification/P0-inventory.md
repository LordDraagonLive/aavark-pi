# P0 Inventory and Migration Evidence

Status: IN PROGRESS

## Repository

- Remote: `https://github.com/LordDraagonLive/aavark-pi.git`
- Baseline commit: `166d3ad`
- Legacy tag: `legacy/warp-foundation-20261226`
- Implementation branch: `feature/pi-gpui-foundation`
- Remote branches: `master` only
- Working tree before implementation: clean

## Retained files

The feature branch intentionally retains only the two approved specification documents plus minimal repository attributes and the new AARVAK-owned Rust contract skeleton.

## Removed files

The prior Warp-derived application, workflows, assets, skills, scripts, and build metadata were removed from this feature branch. The baseline remains recoverable through the legacy tag and Git history.

## Pending gates

- [ ] Verify legacy tag remotely
- [ ] Record backup/restore evidence
- [ ] Pin Pi GPUI revision, license, and source provenance
- [ ] Pin upstream Pi revision, runtime version, license, and lockfiles
- [ ] Validate Pi RPC commands against the selected release
- [ ] Owner review of migration diff
