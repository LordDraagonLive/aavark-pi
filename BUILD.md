# AARVAK build and test guide

## Local build (Windows PowerShell)

```powershell
cd C:\Projects\Aarvak-pi\pi-gpui
cargo build --release --locked
pwsh -File script\bundle-windows.ps1
```

The archive is created under `pi-gpui\target\release\aarvak-*-windows.zip`.
Extract it and run `aarvak.app\bin\aarvak.exe`.

## Test before pushing

```powershell
cd C:\Projects\Aarvak-pi
cargo test --manifest-path pi-gpui\Cargo.toml --workspace --locked
cargo test --workspace --locked
```

Verify the AARVAK title, no Warp login, local Pi model use, synthetic repository Git status/diff, and no remote/master writes.

```powershell
git status
git diff --stat master...HEAD
git diff --check master...HEAD
git log --oneline master..HEAD
```

## PR and release flow

Push the feature branch and open a PR to `master`. After owner approval and merge, `.github/workflows/release.yml` builds the Windows archive, creates a GitHub Release, and publishes a SHA-256 file. To update, close AARVAK and replace the existing `aarvak.app` directory with the extracted release directory.

Automatic installation is not enabled until signing and updater verification are configured.
