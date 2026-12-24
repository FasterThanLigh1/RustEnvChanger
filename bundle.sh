#!/bin/sh
# Builds EnvChanger.app in the project folder.
set -eu
cd "$(dirname "$0")"
cargo build --release
app=EnvChanger.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS"
cp target/release/envchanger "$app/Contents/MacOS/EnvChanger"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>EnvChanger</string>
  <key>CFBundleIdentifier</key><string>local.envchanger</string>
  <key>CFBundleName</key><string>EnvChanger</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSUIElement</key><true/>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$app"
echo "Built $PWD/$app"
