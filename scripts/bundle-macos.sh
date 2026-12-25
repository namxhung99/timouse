#!/usr/bin/env bash
# Usage: scripts/bundle-macos.sh [path/to/binary]  ->  dist/TiMouse.app
set -euo pipefail
cd "$(dirname "$0")/.."

BIN="${1:-target/release/timouse}"
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
APP=dist/TiMouse.app
ICONSET=dist/TiMouse.iconset

rm -rf "$APP" "$ICONSET"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$ICONSET"
cp "$BIN" "$APP/Contents/MacOS/TiMouse"

for s in 16 32 128 256 512; do
  sips -z $s $s assets/icon.png --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  sips -z $((s * 2)) $((s * 2)) assets/icon.png --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/TiMouse.icns"
rm -rf "$ICONSET"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>TiMouse</string>
  <key>CFBundleDisplayName</key><string>TiMouse</string>
  <key>CFBundleIdentifier</key><string>io.github.namxhung99.timouse</string>
  <key>CFBundleExecutable</key><string>TiMouse</string>
  <key>CFBundleIconFile</key><string>TiMouse</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSUIElement</key><true/>
  <key>NSHumanReadableCopyright</key><string>Credit: Hung's Mouse. MIT License.</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST

# Ad-hoc signature. Set CODESIGN_ID to a real identity to keep the
# Accessibility grant across rebuilds.
codesign --force --sign "${CODESIGN_ID:--}" "$APP"
echo "built $APP ($VERSION)"
