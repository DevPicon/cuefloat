#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --release
app=dist/CueFloat.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp macos/CueFloat.icns "$app/Contents/Resources/CueFloat.icns"
mkdir -p "$app/Contents/Resources/licenses"
cp LICENSE NOTICE.md TRADEMARKS.md THIRD_PARTY_NOTICES.md "$app/Contents/Resources/"
cp licenses/third-party-licenses.txt licenses/rust-library.html "$app/Contents/Resources/licenses/"
cp macos/Info.plist "$app/Contents/Info.plist"
cp "${CARGO_TARGET_DIR:-target}/release/cuefloat" "$app/Contents/MacOS/cuefloat.new"
mv "$app/Contents/MacOS/cuefloat.new" "$app/Contents/MacOS/cuefloat"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
