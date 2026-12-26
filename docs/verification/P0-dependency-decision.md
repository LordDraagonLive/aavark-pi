# P0 Dependency Decision

## Pi runtime

Pi is already installed on the development machine:

- Package: \
- Version: \
- Executable: \
- Runtime: Node.js \
- License: MIT
- Official repository: \

AARVAK will not copy Pi source. It will invoke the installed/updatable Pi runtime through its documented RPC process interface, with an explicit pinned runtime requirement recorded for releases.

## Pi GPUI decision

Pi GPUI is available locally as upstream release \ for Windows x64. AARVAK now maintains a fork in \.

- Upstream: \
- Tag: \
- Commit: \

The fork preserves upstream structure and notices. AARVAK changes remain bounded to branding, integration, and native MVP views. AARVAK-owned contracts and worker supervision remain separate; GPUI widgets are not the application authority. Integration uses Pi's documented RPC/plugin boundary. The installed Pi runtime is not copied into this repository.

## Resolved questions

- Pi is installed: confirmed.
- Fork, build on top, or tool: maintain a pinned Pi GPUI fork and build AARVAK on top of it.
- No additional architectural questions block Phase 1.
