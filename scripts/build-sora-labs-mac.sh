#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
PKG_DIR="$REPO_ROOT/tools/sora-labs-mac"

CONFIG="release"
for arg in "$@"; do
	case "$arg" in
		--debug)
			CONFIG="debug"
			;;
		--release)
			CONFIG="release"
			;;
		*)
			echo "Usage: $0 [--debug|--release]" >&2
			exit 1
			;;
	esac
done

cd "$PKG_DIR"
mkdir -p "$PKG_DIR/.build/clang-cache" "$PKG_DIR/.build/tmp" "$PKG_DIR/.build/home"
export HOME="$PKG_DIR/.build/home"
export TMPDIR="$PKG_DIR/.build/tmp"
export CLANG_MODULE_CACHE_PATH="$PKG_DIR/.build/clang-cache"

swift build --disable-sandbox -c "$CONFIG"

BIN_DIR="$(swift build --disable-sandbox -c "$CONFIG" --show-bin-path)"
BIN_PATH="$BIN_DIR/SoraLabsMac"
if [[ ! -x "$BIN_PATH" ]]; then
	echo "Expected built binary at $BIN_PATH" >&2
	exit 1
fi

APP_DIR="$PKG_DIR/.build/Sora Labs.app"
CONTENTS_DIR="$APP_DIR/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"

rm -rf "$APP_DIR"
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR"
cp "$BIN_PATH" "$MACOS_DIR/SoraLabsMac"
chmod +x "$MACOS_DIR/SoraLabsMac"

for LOGO in nomi-logo-light.webp nomi-logo-dark.webp; do
	SRC="$REPO_ROOT/frontend-new/static/brand/$LOGO"
	if [[ -f "$SRC" ]]; then
		cp "$SRC" "$RESOURCES_DIR/$LOGO"
	fi
done

cat > "$CONTENTS_DIR/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleDevelopmentRegion</key>
	<string>en</string>
	<key>CFBundleExecutable</key>
	<string>SoraLabsMac</string>
	<key>CFBundleIdentifier</key>
	<string>com.nomi.sora-labs</string>
	<key>CFBundleInfoDictionaryVersion</key>
	<string>6.0</string>
	<key>CFBundleName</key>
	<string>Sora Labs</string>
	<key>CFBundleDisplayName</key>
	<string>Sora Labs</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>0.1.0</string>
	<key>CFBundleVersion</key>
	<string>1</string>
	<key>LSMinimumSystemVersion</key>
	<string>14.0</string>
	<key>NSHighResolutionCapable</key>
	<true/>
	<key>NSPrincipalClass</key>
	<string>NSApplication</string>
</dict>
</plist>
PLIST

if command -v codesign >/dev/null 2>&1; then
	codesign --force --deep --sign - "$APP_DIR" >/dev/null 2>&1 || true
fi

echo "Built $APP_DIR ($CONFIG)"
