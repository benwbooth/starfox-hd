#!/usr/bin/env bash
set -euo pipefail

usage() { echo "Usage: $0 --version VERSION --binary-dir DIR --output-dir DIR --icon PATH --icon2 PATH [--repo-url URL] [--gpg-key KEYID] [--release]"; }
version= binary_dir= output_dir= icon= icon2= repo_url= gpg_key= release=0

while (($#)); do
  case "$1" in
    --version) version=${2:?--version needs a value}; shift 2;;
    --binary-dir) binary_dir=${2:?--binary-dir needs a value}; shift 2;;
    --output-dir) output_dir=${2:?--output-dir needs a value}; shift 2;;
    --icon) icon=${2:?--icon needs a value}; shift 2;;
    --icon2) icon2=${2:?--icon2 needs a value}; shift 2;;
    --repo-url) repo_url=${2:?--repo-url needs a value}; shift 2;;
    --gpg-key|--signing-key-id) gpg_key=${2:?$1 needs a value}; shift 2;;
    --release) release=1; shift;;
    -h|--help) usage; exit 0;;
    *) echo "unknown argument: $1" >&2; usage >&2; exit 2;;
  esac
done
: "${version:?--version is required}"; : "${binary_dir:?--binary-dir is required}"
: "${output_dir:?--output-dir is required}"; : "${icon:?--icon is required}"
: "${icon2:?--icon2 is required}"
[[ "$version" =~ ^[0-9][A-Za-z0-9.+~-]*$ ]] || { echo "invalid version" >&2; exit 2; }
if [[ -n "$repo_url" && ! "$repo_url" =~ ^https?://[^[:space:]]+$ ]]; then
  echo "--repo-url must be an http(s) URL" >&2; exit 2
fi
if ((release)) && { [[ -z "$repo_url" ]] || [[ -z "$gpg_key" ]]; }; then
  echo "release export requires --repo-url and --gpg-key" >&2; exit 2
fi
if [[ -n "$repo_url" && -z "$gpg_key" && $release -eq 0 ]]; then
  echo "warning: producing unsigned local/CI output" >&2
fi
command -v flatpak >/dev/null || { echo "flatpak is required" >&2; exit 1; }
for f in starfox1-hd starfox2-hd; do
  [[ -x "$binary_dir/$f" ]] || { echo "missing executable: $binary_dir/$f" >&2; exit 1; }
done
[[ -f "$icon" ]] || { echo "missing icon: $icon" >&2; exit 1; }
[[ -f "$icon2" ]] || { echo "missing icon: $icon2" >&2; exit 1; }

app_id=io.github.benwbooth.starfox-hd
stage=$(mktemp -d); trap 'rm -rf "$stage"' EXIT
appdir="$stage/app"; repo="$output_dir/flatpak-repo"
bundle="$output_dir/StarFoxHD-${version}.flatpak"
mkdir -p "$output_dir"
if [[ -e "$repo" ]] && [[ -n "$(find "$repo" -mindepth 1 -print -quit 2>/dev/null)" ]]; then
  echo "refusing to overwrite non-empty repository: $repo" >&2; exit 1
fi
mkdir -p "$repo"
runtime=${FLATPAK_RUNTIME:-org.freedesktop.Platform}
sdk=${FLATPAK_SDK:-org.freedesktop.Sdk}
branch=${FLATPAK_BRANCH:-25.08}

flatpak build-init "$appdir" "$app_id" "$sdk" "$runtime" "$branch"
install -Dm755 "$binary_dir/starfox1-hd" "$appdir/files/bin/starfox1-hd"
install -Dm755 "$binary_dir/starfox2-hd" "$appdir/files/bin/starfox2-hd"
install -Dm644 "$icon" "$appdir/files/share/icons/hicolor/512x512/apps/$app_id.png"
install -Dm644 "$icon2" "$appdir/files/share/icons/hicolor/512x512/apps/$app_id.SF2.png"
install -Dm644 /dev/stdin "$appdir/files/share/applications/$app_id.desktop" <<EOF
[Desktop Entry]
Name=Star Fox HD
Comment=Play Star Fox HD
Exec=starfox1-hd
Icon=$app_id
Terminal=false
Type=Application
Categories=Game;ActionGame;
EOF
install -Dm644 /dev/stdin "$appdir/files/share/applications/$app_id.SF2.desktop" <<EOF
[Desktop Entry]
Name=Star Fox 2 HD
Comment=Play Star Fox 2 HD
Exec=starfox2-hd
Icon=$app_id.SF2
Terminal=false
Type=Application
Categories=Game;ActionGame;
EOF
install -Dm644 /dev/stdin "$appdir/files/share/metainfo/$app_id.metainfo.xml" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
 <id>$app_id</id><name>Star Fox HD</name>
 <summary>Native Rust ports of Star Fox and Star Fox 2</summary>
 <metadata_license>MIT</metadata_license><project_license>MIT</project_license>
 <launchable type="desktop-id">$app_id.desktop</launchable>
 <description><p>Play Star Fox HD with user-supplied ROMs.</p></description>
 <releases><release version="$version" date="$(date -u +%Y-%m-%d)"/></releases>
</component>
EOF

flatpak build-finish "$appdir" "$app_id" \
  --command=starfox1-hd \
  --socket=wayland --socket=x11 --socket=pulseaudio \
  --device=dri --device=input --filesystem=xdg-data/io.github.benwbooth.starfox-hd:create \
  --env=SDL_VIDEODRIVER=wayland,x11
export_args=(--subject="StarFoxHD $version")
[[ -n "$gpg_key" ]] && export_args+=(--gpg-sign="$gpg_key") || export_args+=(--no-update-summary)
flatpak build-export "${export_args[@]}" "$repo" "$appdir" "$version"
bundle_args=(); [[ -n "$gpg_key" ]] && bundle_args+=(--gpg-sign="$gpg_key")
[[ -n "$repo_url" ]] && bundle_args+=(--runtime-repo="$repo_url")
flatpak build-bundle "$repo" "$bundle" "$app_id" "$version" "${bundle_args[@]}"
repo_file="$output_dir/StarFoxHD.flatpakrepo"
{
  echo '[Flatpak Repo]'; echo 'Title=Star Fox HD'; echo "Url=${repo_url:-file://$repo}"
  echo "Homepage=${repo_url:-https://github.com/benwbooth/starfox-hd}"
  if [[ -n "$gpg_key" ]]; then
    echo "GPGKey=$(gpg --export --armor "$gpg_key" | base64 -w0)"
  else
    echo 'Comment=UNSIGNED LOCAL/CI repository; do not publish without a release signature.'
  fi
} > "$repo_file"
echo "wrote $repo"; echo "wrote $bundle"; echo "wrote $repo_file"
[[ -z "$gpg_key" ]] && echo 'UNSIGNED_LOCAL_CI_OUTPUT=1'
