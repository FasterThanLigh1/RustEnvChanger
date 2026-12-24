#!/bin/sh
# ./bundle.sh       builds EnvChanger.app for this Mac.
# ./bundle.sh dmg   builds it for Apple Silicon and Intel, and packs it into EnvChanger.dmg.
set -eu
cd "$(dirname "$0")"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
export MACOSX_DEPLOYMENT_TARGET=12.0
# Keeps your home folder, and so your user name, out of the app.
export RUSTFLAGS="--remap-path-prefix=$HOME=~"
if [ "${1:-}" = dmg ]; then
  arm=aarch64-apple-darwin intel=x86_64-apple-darwin
  rustup target add $arm $intel
  cargo build --release --locked --target $arm --target $intel
  set -- dmg target/$arm/release/envchanger target/$intel/release/envchanger
else
  cargo build --release
  set -- app target/release/envchanger
fi
kind=$1
shift
app=EnvChanger.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp app.icns "$app/Contents/Resources/"
lipo -create "$@" -output "$app/Contents/MacOS/EnvChanger"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>EnvChanger</string>
  <key>CFBundleIconFile</key><string>app</string>
  <key>CFBundleIdentifier</key><string>local.envchanger</string>
  <key>CFBundleName</key><string>EnvChanger</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>LSUIElement</key><true/>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$app"
echo "Built $PWD/$app"

if [ "$kind" = dmg ]; then
  staging=$(mktemp -d)
  chmod 755 "$staging"
  trap 'rm -rf "$staging"' EXIT
  cp -R "$app" "$staging/"
  ln -s /Applications "$staging/Applications"
  hdiutil create -quiet -ov -volname EnvChanger -srcfolder "$staging" -format UDZO EnvChanger.dmg
  hdiutil verify -quiet EnvChanger.dmg
  echo "Built $PWD/EnvChanger.dmg"
fi
