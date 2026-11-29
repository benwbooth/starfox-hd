#!/usr/bin/env bash
set -euo pipefail

# Build the two-app macOS release image. This intentionally does not copy ROMs:
# the app imports a user-supplied ROM through its native first-start dialog.

usage() {
  cat >&2 <<'EOF'
Usage: build-dmg.sh --version VERSION --arch arm64|x86_64 \
  --binary-dir DIR --output-dir DIR --icon PNG --icon2 PNG [options]

Options:
  --signing-identity ID       Developer ID identity; omit for ad-hoc signing
  --notary-profile NAME       Existing xcrun notarytool keychain profile
  --notarize                  Submit the completed DMG and staple its ticket
  --help

When --notarize is used without --notary-profile, APPLE_ID, APPLE_TEAM_ID and
APPLE_APP_SPECIFIC_PASSWORD are read from the environment and stored in a
temporary keychain profile. Secrets are never printed.
EOF
  exit 2
}

version= arch= binary_dir= output_dir= icon_path= icon2_path= signing_identity=
notary_profile= notarize=0
while (($#)); do
  case "$1" in
    --version) [[ $# -ge 2 ]] || usage; version=$2; shift 2 ;;
    --arch) [[ $# -ge 2 ]] || usage; arch=$2; shift 2 ;;
    --binary-dir) [[ $# -ge 2 ]] || usage; binary_dir=$2; shift 2 ;;
    --output-dir) [[ $# -ge 2 ]] || usage; output_dir=$2; shift 2 ;;
    --icon) [[ $# -ge 2 ]] || usage; icon_path=$2; shift 2 ;;
    --icon2) [[ $# -ge 2 ]] || usage; icon2_path=$2; shift 2 ;;
    --signing-identity) [[ $# -ge 2 ]] || usage; signing_identity=$2; shift 2 ;;
    --notary-profile) [[ $# -ge 2 ]] || usage; notary_profile=$2; shift 2 ;;
    --notarize) notarize=1; shift ;;
    --help|-h) usage ;;
    *) echo "Unknown option: $1" >&2; usage ;;
  esac
done

[[ -n "$version" && -n "$arch" && -n "$binary_dir" && -n "$output_dir" && -n "$icon_path" && -n "$icon2_path" ]] || usage
[[ "$arch" == arm64 || "$arch" == x86_64 ]] || { echo "--arch must be arm64 or x86_64" >&2; exit 2; }
[[ "$(uname -s)" == Darwin ]] || { echo "This script requires macOS (sips, iconutil, codesign, hdiutil)." >&2; exit 1; }
for tool in sips iconutil codesign hdiutil; do command -v "$tool" >/dev/null || { echo "Missing required tool: $tool" >&2; exit 1; }; done
[[ -f "$icon_path" ]] || { echo "Icon PNG not found: $icon_path" >&2; exit 1; }
[[ -f "$icon2_path" ]] || { echo "SF2 icon PNG not found: $icon2_path" >&2; exit 1; }
[[ -x "$binary_dir/starfox1-hd" ]] || { echo "Missing executable: $binary_dir/starfox1-hd" >&2; exit 1; }
[[ -x "$binary_dir/starfox2-hd" ]] || { echo "Missing executable: $binary_dir/starfox2-hd" >&2; exit 1; }

mkdir -p "$output_dir"
work_dir=$(mktemp -d "${TMPDIR:-/tmp}/starfox-hd.XXXXXX")
keychain_path= temp_profile=
cleanup() {
  if [[ -n "$keychain_path" ]]; then
    security delete-keychain "$keychain_path" >/dev/null 2>&1 || true
    rm -f "$keychain_path"
  fi
  rm -rf "$work_dir"
}
trap cleanup EXIT

make_icns() {
  local source=$1 name=$2 iconset="$work_dir/$2.iconset"
  mkdir -p "$iconset"
  for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$source" --out "$iconset/icon_${size}x${size}.png" >/dev/null
    doubled=$((size * 2))
    sips -z "$doubled" "$doubled" "$source" --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
  done
  iconutil -c icns "$iconset" -o "$work_dir/$name.icns"
}
make_icns "$icon_path" StarFoxHD
make_icns "$icon2_path" StarFox2HD

make_app() {
  local app_name=$1 exe_name=$2 bundle_id=$3 icon_name=$4
  local app="$work_dir/$app_name.app"
  mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
  cp "$binary_dir/$exe_name" "$app/Contents/MacOS/$exe_name"
  chmod 755 "$app/Contents/MacOS/$exe_name"
  cp "$work_dir/$icon_name.icns" "$app/Contents/Resources/$icon_name.icns"
  /usr/bin/plutil -create xml1 "$app/Contents/Info.plist"
  /usr/libexec/PlistBuddy -c "Add :CFBundleIdentifier string $bundle_id" \
    -c "Add :CFBundleName string $app_name" \
    -c "Add :CFBundleDisplayName string $app_name" \
    -c "Add :CFBundleExecutable string $exe_name" \
    -c "Add :CFBundlePackageType string APPL" \
    -c "Add :CFBundleSignature string SFHD" \
    -c "Add :CFBundleVersion string $version" \
    -c "Add :CFBundleShortVersionString string $version" \
    -c "Add :CFBundleIconFile string $icon_name" \
    "$app/Contents/Info.plist"
  if [[ -n "$signing_identity" ]]; then
    codesign --force --options runtime --timestamp --sign "$signing_identity" "$app"
  else
    codesign --force --deep --sign - "$app"
  fi
}

make_app "Star Fox HD" starfox1-hd io.github.benwbooth.starfox-hd StarFoxHD
make_app "Star Fox 2 HD" starfox2-hd io.github.benwbooth.starfox-hd.SF2 StarFox2HD

dmg_root="$work_dir/dmg-root"
mkdir -p "$dmg_root"
cp -R "$work_dir/Star Fox HD.app" "$dmg_root/"
cp -R "$work_dir/Star Fox 2 HD.app" "$dmg_root/"
ln -s /Applications "$dmg_root/Applications"
cat > "$dmg_root/README.txt" <<EOF
Star Fox HD $version ($arch)

Drag the desired app to Applications. ROM files are not included. On first
startup, use the native open dialog to select your legally obtained ROM; the
app copies it into your per-user application data directory (under
~/Library/Application Support on macOS) for later launches.

The release also requires the extracted game data and native PCM caches. If
they are missing, setup will report the missing assets; this release does not
claim that a ROM alone provides a complete playable installation. Do not
replace the native executable inside Contents/MacOS or redistribute Nintendo
assets.
EOF

dmg="$output_dir/StarFoxHD-${version}-macos-${arch}.dmg"
hdiutil create -volname "StarFoxHD $version" -srcfolder "$dmg_root" -ov -format UDZO "$dmg" >/dev/null

if ((notarize)); then
  command -v xcrun >/dev/null || { echo "Missing required tool: xcrun" >&2; exit 1; }
  if [[ -z "$notary_profile" ]]; then
    : "${APPLE_ID:?APPLE_ID is required for env-based notarization}"
    : "${APPLE_TEAM_ID:?APPLE_TEAM_ID is required for env-based notarization}"
    : "${APPLE_APP_SPECIFIC_PASSWORD:?APPLE_APP_SPECIFIC_PASSWORD is required for env-based notarization}"
    keychain_path="$work_dir/notary.keychain-db"
    security create-keychain -p "" "$keychain_path" >/dev/null
    security set-keychain-settings -lut 21600 "$keychain_path"
    security unlock-keychain -p "" "$keychain_path"
    temp_profile="starfox-hd-notary-$$"
    notary_profile="$temp_profile"
    # notarytool prompts for the password; provide it over stdin, never argv/logs.
    printf '%s\n' "$APPLE_APP_SPECIFIC_PASSWORD" | xcrun notarytool store-credentials "$temp_profile" \
      --apple-id "$APPLE_ID" --team-id "$APPLE_TEAM_ID" --keychain "$keychain_path" >/dev/null
  fi
  submit_keychain=()
  [[ -n "$keychain_path" ]] && submit_keychain=(--keychain "$keychain_path")
  xcrun notarytool submit "$dmg" --keychain-profile "$notary_profile" "${submit_keychain[@]}" --wait
  xcrun stapler staple "$dmg"
fi

echo "$dmg"
