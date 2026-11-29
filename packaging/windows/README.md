# Windows packaging

`build.ps1` builds a per-user MSI with WiX Toolset v4/v5 and a per-user NSIS
installer. It expects a release directory containing exactly these two
Windows x64 binaries:

```text
starfox1-hd.exe
starfox2-hd.exe
```

No ROMs, `data/`, or other game assets are included. The Start Menu shortcuts
use the stable application IDs `io.github.benwbooth.starfox-hd` and
`io.github.benwbooth.starfox-hd.SF2`. Config, saves, and externally supplied
assets are resolved by the application in per-user locations; they remain
outside the installed program directory and are not removed by uninstall.

On a Windows packaging host, the pinned/recommended tool versions are WiX
Toolset **5.0.2** and NSIS **3.11**. WiX 4.x is also accepted by the script
for hosts that standardize on the 4.x line. Install WiX 5.0.2 with the
official .NET tool package, install NSIS 3.11 from the official NSIS release,
and put `wix.exe` and `makensis.exe` on `PATH`:

```powershell
dotnet tool install --global wix --version 5.0.2
```

WiX's official command-line
reference documents `wix build`, `--version`, and `-arch`; its package schema
documents `Scope="perUser"` as a non-elevated install. NSIS documents
`RequestExecutionLevel user` and `SetShellVarContext current` for normal-user
installation and per-user Start Menu folders.

```powershell
pwsh -File .\packaging\windows\build.ps1 `
  -BinaryDir .\target\release `
  -Version 0.1.0 `
  -OutputDir .\dist `
  -Icon .\packaging\windows\StarFoxHD.ico `
  -Icon2 .\packaging\windows\StarFox2HD.ico
```

The supplied ICO must exist; no icon is synthesized. Expected outputs are:

```text
StarFoxHD-0.1.0-windows-x64.msi
StarFoxHD-0.1.0-windows-x64.exe
StarFoxHD-0.1.0-SF1-portable.exe
StarFox2HD-0.1.0-portable.exe
```

References: [WiX `wix build` command reference](https://docs.firegiant.com/wix/tools/wixexe/),
[WiX per-user package scope](https://docs.firegiant.com/wix/schema/wxs/packagescopetype/),
[NSIS `RequestExecutionLevel`](https://nsis.sourceforge.io/Reference/RequestExecutionLevel),
and [NSIS `SetShellVarContext`](https://nsis.sourceforge.io/Reference/SetShellVarContext).
