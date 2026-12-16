#!/bin/bash

set -euo pipefail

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
PKG="target/universal/release/bundle/osx/gem_player_${APP_VERSION}_macos_app_store.pkg"

ENTITLEMENTS="package/macos/private/entitlements.plist"
PROVISIONING_PROFILE="package/macos/private/appstore.provisionprofile"

# ------------------------------------------------------------------------------

echo "🚀 Building universal macOS application..."
cargo bundle --release \
  --features app-store \
  --format osx \
  --target x86_64-apple-darwin \
  --target aarch64-apple-darwin

if [[ ! -d "$APP" ]]; then
  echo "❌ Error: Application bundle not found at $APP"
  exit 1
fi

echo "🔍 Verifying universal binary..."
lipo -info "$APP/Contents/MacOS/gem-player"

if [[ ! -f "$PROVISIONING_PROFILE" ]]; then
  echo "❌ Error: Provisioning profile not found at $PROVISIONING_PROFILE"
  exit 1
fi

echo "📜 Embedding provisioning profile..."
cp "$PROVISIONING_PROFILE" "$APP/Contents/embedded.provisionprofile"

echo "🔏 Signing universal app..."
codesign --force --options runtime --timestamp \
  --entitlements "$ENTITLEMENTS" \
  --sign "$APP_STORE_SIGNING_IDENTITY" \
  "$APP"

echo "🔍 Verifying app signature..."
codesign --verify --deep --strict --verbose=2 "$APP"

echo "🔍 Checking app entitlements..."
codesign --display --entitlements - "$APP"

echo "📦 Creating installer package..."
productbuild \
  --sign "$INSTALLER_SIGNING_IDENTITY" \
  --component "$APP" \
  /Applications \
  "$PKG"

echo "🔍 Verifying installer signature..."
pkgutil --check-signature "$PKG"

echo "🎉 App Store package successfully built and signed!"
echo "📦 App:     $APP"
echo "📦 Package: $PKG"