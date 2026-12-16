#!/bin/bash

set -euo pipefail # Exit on any error

cd "$(dirname "$0")/../.."

# Load build environment
if [[ ! -f ".env" ]]; then
  echo "❌ Error: .env not found."
  exit 1
fi

set -a
source ".env"
set +a

METADATA=$(cargo metadata --no-deps --format-version 1)
APP_NAME=$(jq -r '.packages[0].metadata.bundle.name' <<< "$METADATA")
APP_VERSION=$(jq -r '.packages[0].version' <<< "$METADATA")

APP="target/universal/release/bundle/osx/$APP_NAME.app"
DMG_DIR="target/universal/release/bundle/dmg"
DMG="$DMG_DIR/gem_player_${APP_VERSION}_macos_universal_installer.dmg"

# ------------------------------------------------------------------------------

echo "🚀 Building universal macOS application..."
cargo bundle --release \
  --target x86_64-apple-darwin \
  --target aarch64-apple-darwin

# Rename generated DMG
if [[ ! -f "$DMG_DIR/$APP_NAME.dmg" ]]; then
  echo "❌ Error: Generated DMG not found."
  exit 1
fi

mv "$DMG_DIR/$APP_NAME.dmg" "$DMG"

echo "🔍 Verifying universal binary..."
lipo -info "$APP/Contents/MacOS/gem-player"

echo "🔍 Verifying app signature..."
codesign --verify --deep --strict --verbose=2 "$APP"

echo "📝 Notarizing DMG..."
xcrun notarytool submit "$DMG" \
  --keychain-profile "$NOTARIZATION_KEYCHAIN_PROFILE" \
  --wait

echo "✅ Stapling notarization..."
xcrun stapler staple "$DMG"

echo "🔍 Verifying notarization..."
xcrun stapler validate "$DMG"

echo "🔍 Verifying application execution policy..."
spctl --assess --type execute --verbose "$APP"

echo "🎉 Universal build and notarization complete!"
echo "📦 DMG saved at: $DMG"