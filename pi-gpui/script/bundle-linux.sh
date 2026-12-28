#!/bin/sh
# Builds the AARVAK Linux release in target/release:
#   aarvak.app/
#     bin/aarvak
#     share/applications/aarvak.desktop
#     share/icons/hicolor/512x512/apps/aarvak.png
#     share/aarvak/                    built-in plugins, licenses, programs for servers
#   aarvak-<version>-linux-<arch>.tar.gz
# site/install.sh unpacks the tarball into ~/.local and registers the app.
set -eu
cd "$(dirname "$0")/.."
cargo build --release --locked
target=${CARGO_TARGET_DIR:-target}/release
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
arch=$(uname -m)
app="$target/aarvak.app"
rm -rf "$app"
mkdir -p "$app/bin" "$app/share/applications" \
    "$app/share/icons/hicolor/512x512/apps" "$app/share/aarvak"
cp "$target/aarvak" "$app/bin/aarvak"
strip "$app/bin/aarvak"
cp resources/linux/pi-gpui.desktop "$app/share/applications/aarvak.desktop"
cp resources/linux/pi-gpui.png "$app/share/icons/hicolor/512x512/apps/aarvak.png"
if [ -d plugins ]; then
    cp -R plugins "$app/share/aarvak/plugins"
fi
script/copy-host-programs.sh "$app/share/aarvak/host"
cp LICENSE "$app/share/aarvak/LICENSE"
# The bundled JetBrains Mono font is distributed under this license.
cp assets/fonts/OFL.txt "$app/share/aarvak/JetBrainsMono-OFL.txt"
script/third-party-licenses.sh "$target/aarvak" \
    "$app/share/aarvak/THIRD_PARTY_LICENSES.txt"
asset="$target/aarvak-$version-linux-$arch.tar.gz"
tar -czf "$asset" -C "$target" aarvak.app
echo "$asset"
