# P0 Dependency Decision

## Pi runtime

Pi is installed and verified on the development machine:

- Package: `@earendil-works/pi-coding-agent`
- Version: `1.12.0`
- Executable: `pi` resolved through the configured setup/PATH
- Runtime requirement: Node.js `>=22.19.0`
- Verified development runtime: Node.js `26.15.0`
- License: MIT
- Official repository: <https://github.com/earendil-works/pi>

AARVAK does not copy Pi source. It invokes Pi through its documented JSONL RPC process interface. Release metadata must pin Pi `1.12.0` until a reviewed compatibility update is approved.

Pi `1.12.0` includes built-in MCP support (stdio and Streamable HTTP, diagnostics, OAuth and tool discovery). A third-party MCP adapter is not selected unless an integrated test demonstrates a specific missing capability.

## Pi GPUI decision

AARVAK maintains a source fork under `pi-gpui/`.

- Upstream: <https://github.com/bytesbay/pi-gpui>
- Release/tag: `v0.3.2`
- Commit: `cc430da3afe5676114ec9415fa466f79e2a3eee5`
- Rust toolchain: `1.90.0` from `pi-gpui/rust-toolchain.toml`
- License: MIT, retained in `pi-gpui/LICENSE`

The fork preserves upstream structure and notices. AARVAK changes remain bounded to branding, integration and native MVP views. AARVAK-owned contracts and worker supervision remain separate; GPUI widgets are not the application authority.

## Existing platform components retained

- Existing Unix PTY / Windows ConPTY implementation: `pi-gpui/src/pty.rs`.
- AARVAK core and worker crates: `crates/aarvak-core`, `crates/aarvak-worker`.
- Git CLI and GitHub CLI integration approach; no terminal Git UI dependency is imported.
- JSON-file durable MVP stores; no database migration is introduced for V0.1.0.

## Update and release policy

AARVAK V0.1.0 uses manual downloads from the authorised GitHub Releases page. Automatic installation is disabled until an AARVAK-owned release signing key and signed artifacts are configured. SHA-256 manifests provide integrity evidence but are not treated as publisher authentication.

## Resolved questions

- Pi is installed and version-verified.
- Pi GPUI is retained as the desktop foundation.
- Built-in Pi MCP is preferred over `pi-mcp-adapter`.
- Existing PTY/ConPTY is evaluated before any terminal package.
- No new dependency or structural replacement is required for the current MVP work.
