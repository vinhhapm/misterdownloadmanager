#!/usr/bin/env bash
# Puts this checkout's Vinh Download.app in /Applications of this Mac: the release build for its
# own processor, the browser extensions, all signed with a certificate from the login keychain so
# that Safari lists the extension without "Allow unsigned extensions" (each Safari start forgets
# that switch). The downloads for other Macs are build-macos.sh's.
#
#   tools/installer/install-mac.sh [--no-build] [--to <folder>]
#
# MDM_MACOS_IDENTITY names the certificate; else the first "Apple Development" or "Developer ID
# Application" one, else an ad-hoc signature (Safari then needs that switch).
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
build=1 to=/Applications
while [ $# -gt 0 ]; do
  case "$1" in
    --no-build) build=0 ;;
    --to) to="$2"; shift ;;
    *) echo "unknown option $1" >&2; exit 2 ;;
  esac
  shift
done
programs=(misterdownloadmanager misterdownloadmanager-nmhost misterdownloadmanager-cli misterdownloadmanager-mcp)
if [ "$build" = 1 ]; then
  cargo build --locked --release -p mdm-app -p mdm-nmhost -p mdm-cli -p mdm-mcp
fi
python3 tools/extension/pack_mac.py
eval "$(python3 tools/release/version.py shell)"
sign="${MDM_MACOS_IDENTITY:-$(security find-identity -v -p codesigning |
  awk '/Apple Development|Developer ID Application/ { print $2; exit }')}"
sign="${sign:--}"
signed_key=""
[ "$sign" = "-" ] || signed_key="  <key>SafariExtensionSigned</key><true/>"

stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
app="$stage/Vinh Download.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$stage/AppIcon.iconset"
for p in "${programs[@]}"; do
  cp "${CARGO_TARGET_DIR:-target}/release/$p" "$app/Contents/MacOS/$p"
  strip -S -x "$app/Contents/MacOS/$p"
done
for s in 16 32 128 256 512; do
  sips -z "$s" "$s" "art/Vinh Download.png" --out "$stage/AppIcon.iconset/icon_${s}x${s}.png" >/dev/null
  sips -z $((s * 2)) $((s * 2)) "art/Vinh Download.png" --out "$stage/AppIcon.iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$stage/AppIcon.iconset" -o "$app/Contents/Resources/AppIcon.icns"
cp LICENSE ATTRIBUTION.md target/extension/mdm-firefox.xpi "$app/Contents/Resources/"
cp -R target/extension/chromium "$app/Contents/Resources/extension-chromium"
# The Info.plist is build-macos.sh's own, so the two never differ.
template="$(awk '/Info.plist" <<EOF$/ { on = 1; next } on && /^EOF$/ { exit } on' tools/installer/build-macos.sh)"
template="${template//\$version_apple/$version_apple}"
template="${template//\$version_base/$version_base}"
printf '%s\n' "${template//\$signed_key/$signed_key}" > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist" >/dev/null

tools/safari/build-appex.sh "$app" "$(uname -m)-apple-macos14.0" target/extension/safari \
  "$app/Contents/MacOS/misterdownloadmanager-nmhost" "$version_display" "$sign"
xattr -cr "$app"
for p in "${programs[@]:1}"; do codesign --force --sign "$sign" "$app/Contents/MacOS/$p"; done
codesign --force --sign "$sign" "$app"
codesign --verify --strict --deep "$app"

out="$to/Vinh Download.app"
if pgrep -f "$out/Contents/MacOS/misterdownloadmanager" >/dev/null; then
  echo "Vinh Download is running: quit it, then run this again with --no-build" >&2
  exit 1
fi
mkdir -p "$to"
rm -rf "$out"
ditto "$app" "$out"
echo "installed $out ($version_display), signed $([ "$sign" = - ] && echo ad hoc || echo with a certificate)"
