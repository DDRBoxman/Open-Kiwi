#!/bin/sh
# Builds the app and wraps it as a macOS app bundle. Usage: ./bundle.sh [folder]
# The folder defaults to ~/Applications.
set -eu
cd "$(dirname "$0")"
dest="${1:-$HOME/Applications}/Open Kiwi.app"
cargo build --release --locked
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
rm -rf "$dest"
mkdir -p "$dest/Contents/MacOS" "$dest/Contents/Resources"
cp target/release/kiwi "$dest/Contents/MacOS/kiwi"
cp icon/icon.icns "$dest/Contents/Resources/icon.icns"
cat > "$dest/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Open Kiwi</string>
<key>CFBundleIdentifier</key><string>org.open-kiwi.app</string>
<key>CFBundleIconFile</key><string>icon</string>
<key>CFBundleExecutable</key><string>kiwi</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSCameraUsageDescription</key><string>Shows the video from the Kiwi, which appears to macOS as a camera.</string>
<key>NSMicrophoneUsageDescription</key><string>Plays the sound from the Kiwi, which appears to macOS as a microphone.</string>
</dict></plist>
PLIST
codesign --force --sign - "$dest"
echo "$dest"
