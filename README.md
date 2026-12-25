# AARVAK

AARVAK is an open-source terminal development environment based on the Warp client. This
initial release focuses on establishing AARVAK's product identity; AARVAK-specific agent
features are planned for later releases.

## Upstream and licensing

AARVAK is derived from [Warp](https://github.com/warpdotdev/warp). Warp's `warpui` and
`warpui_core` crates are licensed under MIT; the rest of the upstream code is licensed under
AGPL-3.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-AGPL](LICENSE-AGPL).

## Building from source

```bash
./script/bootstrap
./script/run
./script/presubmit
```

See [AGENTS.md](AGENTS.md) for development commands and engineering guidance. Platform-specific
build requirements are documented in the bootstrap scripts.

The initial Linux distribution format is AppImage. Debian, RPM, and Arch packages remain disabled
until AARVAK has its own package repositories and signing keys.

## Releases

Pull requests build and package-check the Linux x86_64 AppImage and unsigned Windows x64 installer.
Merging a pull request labeled `release` to `master` publishes a prerelease with an automatically
incremented patch version. The AppImage, Windows installer, and checksums are attached to the
GitHub Release. The **AARVAK Release** workflow can also be dispatched manually; leave the version
blank to auto-increment the patch, or provide an explicit semantic version. Automatic updates and
macOS signing are not configured.

## Contributing

This repository is an independently maintained fork. The upstream
[contribution guide](CONTRIBUTING.md) describes the original project's workflow; AARVAK-specific
contribution instructions will be published separately.
