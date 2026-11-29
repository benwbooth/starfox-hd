#!/usr/bin/env python3
"""Package both native games, without copying ROMs, data/, or source trees."""
import argparse
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile
import urllib.request

TOOLS = {
    "appimagetool": (
        "https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage",
        "ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0",
    ),
    "updater": (
        "https://github.com/AppImageCommunity/AppImageUpdate/releases/download/2.0.0-alpha-1-20251018/appimageupdatetool-x86_64.AppImage",
        "d976cdac667b03dee8cb23fb95ef74b042c406c5cbab3ff294d2b16efeaff84f",
    ),
    "runtime": (
        "https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64",
        "1cc49bcf1e2ccd593c379adb17c9f85a36d619088296504de95b1d06215aebbf",
    ),
}

APP_RUN = '''#!/bin/sh
set -eu
APPDIR_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
if [ "${1:-}" = "--update" ]; then
    if [ -z "${APPIMAGE:-}" ]; then
        echo 'Updates require launching the .AppImage file itself.' >&2
        exit 1
    fi
    ORIGINAL_APPIMAGE=$APPIMAGE
    unset APPIMAGE APPDIR
    exec env APPIMAGE_EXTRACT_AND_RUN=1 "$APPDIR_ROOT/usr/libexec/appimageupdatetool.AppImage" "$ORIGINAL_APPIMAGE"
fi
exec "$APPDIR_ROOT/usr/bin/@BINARY@" "$@"
'''

README = """Star Fox HD — native Linux binaries

starfox1-hd and starfox2-hd launch different games. First startup asks for
your own matching ROM and copies it into the per-user data directory.
No ROM or external game data is distributed in this archive.

CURRENT LIMITATION: ROM selection is implemented, but converting a ROM into
the complete extracted graphics and native PCM cache is not yet implemented.
The application reports missing assets rather than claiming setup completed.
See packaging/README.md in the source repository for supported data layouts.

The AppImages support explicit self-update: ./StarFox1HD-....AppImage --update
They do not check/download updates without that request. Keep the .zsync
files alongside each AppImage on the public GitHub release update feed.

These binaries statically link Rust and SDL, not glibc or graphics drivers.
They target Ubuntu 22.04-compatible glibc. See linkage.txt for actual linkage.
"""


def download(name, directory):
    url, expected = TOOLS[name]
    destination = directory / name
    with urllib.request.urlopen(url, timeout=120) as response:
        with destination.open("wb") as output:
            shutil.copyfileobj(response, output)
    actual = hashlib.sha256(destination.read_bytes()).hexdigest()
    if actual != expected:
        raise ValueError(f"Checksum mismatch for {url}: {actual}; review upstream before updating the pin")
    destination.chmod(0o755)
    return destination


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary-dir", type=Path, required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--icon", type=Path, required=True)
    parser.add_argument("--icon2", type=Path, required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--repository", required=True)
    args = parser.parse_args()
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", args.version):
        parser.error("version must be numeric MAJOR.MINOR.PATCH")
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", args.repository):
        parser.error("repository must be OWNER/REPO")
    binaries = [args.binary_dir.resolve() / f"starfox{game}-hd" for game in (1, 2)]
    for binary in binaries:
        if not binary.is_file():
            parser.error(f"Missing native binary: {binary}")
    output = args.output_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="starfox-packaging-") as scratch:
        work = Path(scratch)
        tool = download("appimagetool", work)
        updater = download("updater", work)
        runtime = download("runtime", work)
        portable = work / "StarFoxHD"
        portable.mkdir()
        linkage = []
        for game, binary in enumerate(binaries, start=1):
            icon = (args.icon if game == 1 else args.icon2).resolve()
            result = subprocess.run(["ldd", str(binary)], check=True, capture_output=True, text=True)
            if "not found" in result.stdout:
                raise RuntimeError(f"Unresolved runtime library: {result.stdout}")
            if "libSDL3" in result.stdout:
                raise RuntimeError("Release requires bundled/static SDL, not a host SDL dependency")
            linkage.append(f"{binary.name}\n{result.stdout}")
            shutil.copy2(binary, portable / binary.name)
            appdir = work / f"StarFox{game}HD.AppDir"
            (appdir / "usr/bin").mkdir(parents=True)
            (appdir / "usr/libexec").mkdir(parents=True)
            shutil.copy2(binary, appdir / "usr/bin" / binary.name)
            shutil.copy2(updater, appdir / "usr/libexec/appimageupdatetool.AppImage")
            app_id = "io.github.benwbooth.starfox-hd" + (".SF2" if game == 2 else "")
            shutil.copy2(icon, appdir / f"{app_id}.png")
            shutil.copy2(icon, appdir / ".DirIcon")
            (appdir / f"{app_id}.desktop").write_text(
                f"[Desktop Entry]\nType=Application\nName=Star Fox {'2 ' if game == 2 else ''}HD\n"
                f"Exec={binary.name}\nIcon={app_id}\nStartupWMClass={app_id}\n"
                "Terminal=false\nCategories=Game;ActionGame;\n", encoding="utf-8")
            (appdir / "AppRun").write_text(APP_RUN.replace("@BINARY@", binary.name), encoding="utf-8")
            (appdir / "AppRun").chmod(0o755)
            owner, repo = args.repository.split("/")
            update = f"gh-releases-zsync|{owner}|{repo}|latest|StarFox{game}HD-*-linux-x86_64.AppImage.zsync"
            name = output / f"StarFox{game}HD-{args.version}-linux-x86_64.AppImage"
            subprocess.run([str(tool), "--runtime-file", str(runtime), "-u", update, str(appdir), str(name)],
                           check=True, cwd=work, env={**os.environ, "ARCH": "x86_64", "APPIMAGE_EXTRACT_AND_RUN": "1"})
            if not Path(str(name) + ".zsync").is_file():
                raise RuntimeError("appimagetool did not produce the required update index")
            subprocess.run([str(name), "--version"], check=True,
                           env={**os.environ, "APPIMAGE_EXTRACT_AND_RUN": "1"})
        (portable / "README.txt").write_text(README, encoding="utf-8")
        (portable / "linkage.txt").write_text("\n".join(linkage), encoding="utf-8")
        with tarfile.open(output / f"StarFoxHD-{args.version}-linux-x86_64.tar.gz", "w:gz") as archive:
            archive.add(portable, arcname="StarFoxHD")


if __name__ == "__main__":
    main()
