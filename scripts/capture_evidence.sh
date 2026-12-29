#!/usr/bin/env bash
# Repeatable window/screenshot capture for APEX evidence.
#   scripts/capture_evidence.sh mac "Window title substring" out.png [owner]
#   scripts/capture_evidence.sh mac-list ["Window title substring"]
#   scripts/capture_evidence.sh android out.png
# Android uses ANDROID_SERIAL when set, otherwise adb's default device.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
usage() {
  sed -n '2,6p' "$0" | sed 's/^# \{0,1\}//' >&2
  exit 2
}
[ "$#" -ge 1 ] || usage
case "$1" in
  mac-list)
    exec swift "$ROOT/scripts/macos_window.swift" AppBrowser "${2:-}" ;;
  mac)
    [ "$#" -ge 3 ] || usage
    title="$2"; out="$3"; owner="${4:-AppBrowser}"
    row="$(swift "$ROOT/scripts/macos_window.swift" "$owner" "$title" | head -n 1)"
    [ -n "$row" ] || { echo "No on-screen $owner window containing '$title'." >&2; exit 1; }
    window_id="${row%%$'\t'*}"
    mkdir -p "$(dirname "$out")"
    screencapture -x -o -t png -l "$window_id" "$out"
    ;;
  android)
    [ "$#" -ge 2 ] || usage
    out="$2"
    adb="${ADB:-$(command -v adb || true)}"
    if [ -z "$adb" ] && [ -x "$HOME/Library/Android/sdk/platform-tools/adb" ]; then
      adb="$HOME/Library/Android/sdk/platform-tools/adb"
    fi
    [ -n "$adb" ] || { echo "adb not found; set ADB=/path/to/adb." >&2; exit 1; }
    args=(); [ -n "${ANDROID_SERIAL:-}" ] && args=(-s "$ANDROID_SERIAL")
    mkdir -p "$(dirname "$out")"
    "$adb" "${args[@]}" exec-out screencap -p > "$out"
    ;;
  mac-to-png) # normalize an already-persisted image to PNG when needed
    [ "$#" -ge 2 ] || usage
    sips -s format png "$2" --out "$3" >/dev/null ;;
  *) usage ;;
esac
