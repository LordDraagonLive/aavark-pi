# P0 Dependency Decision

## Pi runtime

Pi is already installed on the development machine:

- Package: `@earendil-works/pi-coding-agent`
- Version: `1.12.0`
- Executable: `C:\Users\LordDraagon\AppData\Local\Programs\Aarvak-Node\node-v26.15.0-win-x64\pi`
- Runtime: Node.js `v26.15.0`
- License: MIT
- Official repository: `https://github.com/earendil-works/pi`

AARVAK will not copy Pi source. It will invoke the installed/updatable Pi runtime through its documented RPC process interface, with an explicit pinned runtime requirement recorded for releases.

## Pi GPUI decision

Pi GPUI is already available locally as upstream release `0.3.2` for Windows x64. The installed artifact contains `pi-gpui.exe`; its bridge extension is present at the user's Pi configuration path.

AARVAK will **not fork Pi GPUI initially** and will not copy its source into this repository. Pi GPUI will be used as the native desktop client/tool during the MVP integration phase. AARVAK-owned contracts and worker supervision remain separate so the UI can later be replaced or upgraded without moving application authority into GPUI widgets.

A fork becomes justified only if a required MVP capability cannot be implemented through Pi GPUI's supported RPC/plugin integration and the owner approves maintaining the fork. The first implementation target is therefore an AARVAK worker/RPC adapter, not a UI fork.

## Resolved questions

- Pi is installed: confirmed.
- Fork, build on top, or tool: use Pi GPUI as the native client/tool initially; no fork.
- No additional architectural questions block the next implementation step.
