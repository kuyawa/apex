#!/bin/bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
BUILD_APP="$ROOT/target/macos/AppBrowser.app"
INSTALL_APP="$HOME/Applications/AppBrowser.app"
LSREGISTER="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"

usage() {
    cat <<'EOF'
Usage: platforms/macos/build_appbrowser_macos.sh [--install]

Builds target/macos/AppBrowser.app from the release binary, an Info.plist,
and the APEX app icon. With --install, also replaces
~/Applications/AppBrowser.app and registers that installed copy with
Launch Services for .apx documents and app:// URLs.

The app is ad-hoc signed for local use only. This is not a Developer ID
build, not notarized, and not a distribution package.
EOF
}

install=0
for argument in "$@"; do
    case "$argument" in
        --install) install=1 ;;
        --help | -h) usage; exit 0 ;;
        *) echo "unknown argument: $argument" >&2; usage >&2; exit 2 ;;
    esac
done

if [ ! -x "$LSREGISTER" ]; then
    echo "Launch Services lsregister not found at $LSREGISTER" >&2
    exit 1
fi
if ! command -v xcrun >/dev/null 2>&1; then
    echo "xcrun/swiftc is required to build the AppBrowser.app launcher." >&2
    exit 1
fi
if [ "$(uname -s)" != "Darwin" ]; then
    echo "AppBrowser.app packaging is macOS-only." >&2
    exit 1
fi

cd "$ROOT"
# This is the long step (the first release build can take a few minutes;
# subsequent builds are incremental).
cargo build --release --locked -p apex-appbrowser

case "$BUILD_APP" in
    "$ROOT"/target/macos/AppBrowser.app) rm -rf "$BUILD_APP" ;;
    *)
        echo "refusing to clean unexpected bundle path: $BUILD_APP" >&2
        exit 1
        ;;
esac

mkdir -p "$BUILD_APP/Contents/MacOS" "$BUILD_APP/Contents/Resources"
cp "$ROOT/target/release/apex-appbrowser" "$BUILD_APP/Contents/MacOS/apex-appbrowser"
chmod 755 "$BUILD_APP/Contents/MacOS/apex-appbrowser"
xcrun swiftc -O \
    "$SCRIPT_DIR/packaging/AppBrowserLauncher.swift" \
    -o "$BUILD_APP/Contents/MacOS/AppBrowserLauncher"
chmod 755 "$BUILD_APP/Contents/MacOS/AppBrowserLauncher"
cp "$SCRIPT_DIR/packaging/Info.plist" "$BUILD_APP/Contents/Info.plist"
cp "$SCRIPT_DIR/packaging/AppIcon.icns" "$BUILD_APP/Contents/Resources/AppIcon.icns"

plutil -lint "$BUILD_APP/Contents/Info.plist" >/dev/null
codesign --force --sign - "$BUILD_APP"
codesign --verify --strict "$BUILD_APP"

registered_app="$BUILD_APP"
if [ "$install" -eq 1 ]; then
    mkdir -p "$HOME/Applications"
    case "$INSTALL_APP" in
        "$HOME"/Applications/AppBrowser.app)
            if [ -e "$INSTALL_APP" ]; then
                rm -rf "$INSTALL_APP"
            fi
            ;;
        *)
            echo "refusing to clean unexpected install path: $INSTALL_APP" >&2
            exit 1
            ;;
    esac
    /usr/bin/ditto "$BUILD_APP" "$INSTALL_APP"
    codesign --force --sign - "$INSTALL_APP"
    codesign --verify --strict "$INSTALL_APP"
    registered_app="$INSTALL_APP"
fi

"$LSREGISTER" -f "$registered_app"

echo "Built: $BUILD_APP"
if [ "$install" -eq 1 ]; then
    echo "Installed: $INSTALL_APP"
fi
echo "Registered: $registered_app"
echo
echo "Try: open apps/v2/todo/todo.apx"
echo "Or:  open 'app://kuyawa.net/apex/todo.apx'   (prototype alias; fetches over https://)"
echo "Quit a running AppBrowser before replacing its installed copy."
