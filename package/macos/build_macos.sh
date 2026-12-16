#!/bin/bash

set -euo pipefail # Exit on any error

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"

# Run all commands from the project root
cd "$ROOT_DIR"

# Load and export build environment
if [[ ! -f ".env" ]]; then
    echo "❌ Error: .env not found in project root."
    exit 1
fi

set -a
source ".env"
set +a

METADATA=$(cargo metadata --no-deps --format-version 1)
APP_NAME=$(jq -r '.packages[0].metadata.bundle.name' <<< "$METADATA")
APP_VERSION=$(jq -r '.packages[0].version' <<< "$METADATA")
EXECUTABLE_NAME="gem-player"

BUNDLE_DIR="target/universal/release/bundle/osx"
UNIVERSAL_APP="$BUNDLE_DIR/$APP_NAME.app"

DMG_DIR="target/universal/release/bundle/dmg"
DMG_FILENAME="gem_player_${APP_VERSION}_macos_universal_installer.dmg"
DMG_PATH="$DMG_DIR/$DMG_FILENAME"
GENERATED_DMG="$DMG_DIR/$APP_NAME.dmg"

# ------------------------------------------------------------------------------

echo "🚀 Building universal macOS application..."
cargo bundle --release \
  --target x86_64-apple-darwin \
  --target aarch64-apple-darwin

if [[ ! -f "$GENERATED_DMG" ]]; then
    echo "❌ Error: Expected DMG not found at $GENERATED_DMG"
    exit 1
fi

mv "$GENERATED_DMG" "$DMG_PATH"

echo "🔍 Verifying universal binary..."
lipo -info "$UNIVERSAL_APP/Contents/MacOS/$EXECUTABLE_NAME"

echo "🔍 Verifying app signature..."
codesign --verify --deep --strict --verbose=2 "$UNIVERSAL_APP"

echo "📝 Notarizing the DMG..."
xcrun notarytool submit "$DMG_PATH" \
  --keychain-profile "$NOTARIZATION_KEYCHAIN_PROFILE" \
  --wait

echo "✅ Stapling the DMG..."
xcrun stapler staple "$DMG_PATH"

echo "🔍 Verifying DMG notarization..."
xcrun stapler validate "$DMG_PATH"

echo "🔍 Verifying application execution policy..."
spctl --assess --type execute --verbose "$UNIVERSAL_APP"

echo "🎉 Universal build and notarization complete!"
echo "📦 DMG saved at: $DMG_PATH"