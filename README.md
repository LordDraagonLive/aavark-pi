# AARVAK

AARVAK is a locally controlled desktop foundation built on a pinned Pi GPUI fork and the upstream Pi runtime.

## Repository status

This repository is in active MVP implementation. The approved scope and architecture are in:

- [`aarvak-specifications/AARVAK-V0.1.0-MVP-Implementation-Specification.md`](aarvak-specifications/AARVAK-V0.1.0-MVP-Implementation-Specification.md)
- [`aarvak-specifications/AARVAK-Pi-Ecosystem-Reuse-Audit.md`](aarvak-specifications/AARVAK-Pi-Ecosystem-Reuse-Audit.md)

The current foundation includes the `pi-gpui/` desktop fork, AARVAK branding, isolated AARVAK profile paths, and Windows packaging.

## Build and test

Requirements: Rust toolchain from `pi-gpui/rust-toolchain.toml`, PowerShell 7, Git, and the installed Pi runtime.

```powershell
pwsh -File .\pi-gpui\script\bundle-windows.ps1
$zip = Get-ChildItem .\pi-gpui\target\release\aarvak-*-windows.zip | Select-Object -First 1
Expand-Archive $zip.FullName -DestinationPath .\aarvak-test -Force
& .\aarvak-test\aarvak.app\bin\aarvak.exe
```

See [`BUILD.md`](BUILD.md) for local verification and PR instructions. Build outputs and extracted test bundles are ignored by Git.

## Development workflow

1. Switch to `master` and fast-forward before starting work.
2. Create a focused feature branch.
3. Run local tests and inspect `git diff --check`.
4. Push the branch and open a PR targeting `master`.
5. Merge only after owner review.
6. A merge to `master` runs the release workflow and publishes a Windows ZIP plus SHA-256 checksum.

## License and attribution

AARVAK-owned changes are released under the repository's chosen license. Pi GPUI remains attributed under its upstream MIT license in [`pi-gpui/LICENSE`](pi-gpui/LICENSE). Review third-party notices before redistribution.
