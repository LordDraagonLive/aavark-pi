# AARVAK Pi GPUI fork

This directory is a pinned fork of [Pi GPUI](https://github.com/bytesbay/pi-gpui).

- Upstream release/tag: `v0.3.2`
- Upstream commit: `cc430da3afe5676114ec9415fa466f79e2a3eee5`
- Imported: 2026-12-26
- License: MIT; the upstream license is retained in `pi-gpui/LICENSE`
- AARVAK integration policy: preserve upstream structure and notices; keep AARVAK changes bounded and upstream-compatible.

AARVAK-specific integration uses the Pi RPC/plugin boundary and the application-owned contracts in `crates/aarvak-core`. GPUI widgets are not the source of truth for durable application state. Do not copy Warp code or remove upstream attribution.
