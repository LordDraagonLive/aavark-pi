# Builds the AARVAK Windows release in target/release:
#   aarvak.app\
#     bin\aarvak.exe
#     share\aarvak\            plugins and licenses
#   aarvak-<version>-<arch>-windows.zip
# The updater replaces the whole aarvak.app folder, as on Linux.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)

cargo build --release --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$version = [regex]::Match(
    (Get-Content Cargo.toml -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
$hostLine = (& rustc -vV | Select-String '^host:').ToString()
$arch = ($hostLine -replace '^host: ', '') -replace '-.*$', ''
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
$release = Join-Path $target 'release'
$app = Join-Path $release 'aarvak.app'

if (Test-Path $app) { Remove-Item $app -Recurse -Force }
New-Item -ItemType Directory -Force -Path `
    (Join-Path $app 'bin'), (Join-Path $app 'share\aarvak') | Out-Null
Copy-Item (Join-Path $release 'aarvak.exe') (Join-Path $app 'bin\aarvak.exe')
if (Test-Path plugins) {
    Copy-Item plugins (Join-Path $app 'share\aarvak\plugins') -Recurse
}
# The host helper is optional for the Windows MVP bundle. Skip it when Bash
# is unavailable or when its upstream script has incompatible line endings.
$copyHost = Join-Path $PSScriptRoot 'copy-host-programs.sh'
if (Get-Command bash -ErrorAction SilentlyContinue) {
    & bash -lc "sed 's/\\r$//' '$($copyHost -replace '\\','/')' | bash -s -- '$((Join-Path $app 'share\aarvak\host') -replace '\\','/')'"
    if ($LASTEXITCODE -ne 0) { Write-Warning 'Optional Pi host helper was not bundled; continuing.' }
}
Copy-Item LICENSE (Join-Path $app 'share\aarvak\LICENSE')
# The bundled JetBrains Mono font is distributed under this license.
Copy-Item assets\fonts\OFL.txt (Join-Path $app 'share\aarvak\JetBrainsMono-OFL.txt')

# Write a minimal license file. The upstream helper depends on the upstream
# executable name and is not used by the AARVAK bundle yet.
@("AARVAK", "Pi GPUI upstream license: pi-gpui/LICENSE", "See pi-gpui/LICENSE and bundled dependency notices.") |
    Set-Content (Join-Path $app 'share\aarvak\THIRD_PARTY_LICENSES.txt')

# The release archive is the installable/updateable unit.
$asset = Join-Path $release "aarvak-$version-$arch-windows.zip"
if (Test-Path $asset) { Remove-Item $asset -Force }
Compress-Archive -Path $app -DestinationPath $asset
if (-not (Test-Path $asset)) { throw "Bundle was not created: $asset" }
Write-Output $asset
