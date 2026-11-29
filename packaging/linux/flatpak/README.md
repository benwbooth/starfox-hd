# Flatpak packaging

`build-flatpak.sh` packages the two already-built Linux binaries. It never
invokes Cargo, downloads dependencies, or copies ROMs/data into the app.

```sh
packaging/linux/flatpak/build-flatpak.sh \
  --version 0.1.0 \
  --binary-dir /path/to/prebuilt \
  --output-dir dist \
  --icon rust/sf-app/assets/starfox-hd.png \
  --icon2 /path/to/starfox2-hd.png
```

The prebuilt directory must contain executable `starfox1-hd` and
`starfox2-hd`. `FLATPAK_RUNTIME`, `FLATPAK_SDK`, and `FLATPAK_BRANCH` may
override the defaults (`org.freedesktop.Platform`, `org.freedesktop.Sdk`,
`25.08`). The sandbox exposes Wayland with X11 fallback, PulseAudio, DRI and
input devices, and only the app's XDG data directory; it does not expose the
whole home directory. ROM selection/import is performed by the application.

For a signed release repository and bundle:

```sh
packaging/linux/flatpak/build-flatpak.sh \
  --version 0.1.0 --binary-dir /path/to/prebuilt --output-dir dist \
  --icon rust/sf-app/assets/starfox-hd.png --icon2 /path/to/starfox2-hd.png \
  --repo-url https://example.invalid/flatpak --gpg-key ABCDEF0123456789 --release
```

Without `--release`, an absent key produces an explicitly marked unsigned
local/CI repository and bundle. A supplied key signs the export/bundle and
adds its ASCII-armored public key as base64 `GPGKey` in `.flatpakrepo`.

The script uses Flatpak's native `build-init`, `build-finish`, `build-export`,
and `build-bundle` commands. See the official
[build-init](https://docs.flatpak.org/en/latest/flatpak-builder-command-reference.html#flatpak-build-init),
[build-finish](https://docs.flatpak.org/en/latest/flatpak-builder-command-reference.html#flatpak-build-finish),
and [build-export/build-bundle](https://docs.flatpak.org/en/latest/flatpak-builder-command-reference.html#flatpak-build-export)
references for the command contracts.
