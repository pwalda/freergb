#!/usr/bin/env bash
# Packs the Microsoft Store package into target/msix/: freeRGB_<version>_store.msix, unsigned
# (the Store signs it). Windows only, after the app (tauri build --no-bundle),
# `cargo build --release -p freergb-openrgbd`, build-sensord.sh, fetch-openrgb.sh and
# build-pawniolib.sh, with the Windows SDK on PATH. Nothing is compiled here: with the MSVC
# environment set up, Rust takes link.exe from PATH, which in Git Bash is coreutils' link.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
app="$root/crates/freergb-app"
out="$root/target/msix"
layout="$out/layout"
version=$(grep -m1 '^version = ' "$root/Cargo.toml" | cut -d'"' -f2)
store_version=$("$root/tools/ci/msix-version.sh" "$version")

rm -rf "$out" && mkdir -p "$layout"
# Tauri's CLI may rename the exe to the product name.
exe="$root/target/release/freeRGB.exe"
[ -f "$exe" ] || exe="$root/target/release/freergb-app.exe"
cp "$exe" "$layout/freeRGB.exe"
cp "$root/target/release/freergb-openrgbd.exe" "$app/sensord/freergb-sensord.exe" "$layout/"
cp -r "$app/openrgb" "$layout/openrgb"
cp "$root/target/pawniolib/PawnIOLib.dll" "$layout/openrgb/"
cat >> "$layout/openrgb/SOURCE.txt" <<TXT

In this Microsoft Store package PawnIOLib.dll is included: the freeRGB authors built it from
PawnIO's source, unmodified (GNU Lesser General Public License, version 2.1 or later):
  https://github.com/namazso/PawnIO/tree/$(cat "$root/target/pawniolib/SOURCE.txt")
TXT
cp "$root/LICENSE" "$layout/LICENSE.txt"
cp "$root/THIRD-PARTY-NOTICES.md" "$layout/"
cp -r "$app/msix/Assets" "$layout/Assets"
sed "s/@VERSION@/$store_version/" "$app/msix/AppxManifest.xml" >"$layout/AppxManifest.xml"

# Git Bash would rewrite the tools' /options into paths.
export MSYS2_ARG_CONV_EXCL='*'
w() { cygpath -w "$1"; }
# The index that lets Windows pick an icon by size (the names' targetsize and scale parts).
# Only the assets go in, so nothing else in the layout is indexed.
mkdir "$out/pri" && cp -r "$layout/Assets" "$out/pri/Assets"
makepri createconfig /cf "$(w "$out/priconfig.xml")" /dq en-US /o
# The default config splits scales into an index of their own, for bundles; this is one package.
sed -i '/<packaging>/,/<\/packaging>/d' "$out/priconfig.xml"
makepri new /pr "$(w "$out/pri")" /cf "$(w "$out/priconfig.xml")" \
    /mn "$(w "$layout/AppxManifest.xml")" /of "$(w "$layout/resources.pri")" /o
if ls "$layout"/resources.*.pri >/dev/null 2>&1; then
    echo "makepri split the icon index" >&2
    exit 1
fi
# makeappx checks the manifest against its schema.
makeappx pack /d "$(w "$layout")" /p "$(w "$out/freeRGB_${version}_store.msix")" /o
ls -l "$out"
