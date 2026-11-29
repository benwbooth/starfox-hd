[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateScript({ Test-Path -LiteralPath $_ -PathType Container })]
    [string] $BinaryDir,

    [Parameter(Mandatory = $true)]
    [ValidatePattern('^\d+\.\d+\.\d+$')]
    [string] $Version,

    [Parameter(Mandatory = $true)]
    [string] $OutputDir,

    [Parameter(Mandatory = $true)]
    [ValidateScript({
        if ([IO.Path]::GetExtension($_).ToLowerInvariant() -ne '.ico') { throw 'Icon must be an .ico file.' }
        if (-not (Test-Path -LiteralPath $_ -PathType Leaf)) { throw "Icon not found: $_" }
        $true
    })]
    [string] $Icon,

    [Parameter(Mandatory = $true)]
    [ValidateScript({
        if ([IO.Path]::GetExtension($_).ToLowerInvariant() -ne '.ico') { throw 'Icon2 must be an .ico file.' }
        if (-not (Test-Path -LiteralPath $_ -PathType Leaf)) { throw "Icon2 not found: $_" }
        $true
    })]
    [string] $Icon2
)

$ErrorActionPreference = 'Stop'
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$binaryRoot = (Resolve-Path -LiteralPath $BinaryDir).Path
$iconPath = (Resolve-Path -LiteralPath $Icon).Path
$icon2Path = (Resolve-Path -LiteralPath $Icon2).Path
$outputRoot = [IO.Path]::GetFullPath($OutputDir)
$wix = Get-Command wix -ErrorAction SilentlyContinue
$makensis = Get-Command makensis -ErrorAction SilentlyContinue

foreach ($name in @('starfox1-hd.exe', 'starfox2-hd.exe')) {
    $candidate = Join-Path $binaryRoot $name
    if (-not (Test-Path -LiteralPath $candidate -PathType Leaf)) { throw "Required release binary not found: $candidate" }
}
if (-not $wix) { throw 'WiX Toolset v4 or v5 wix.exe is required on PATH.' }
if (-not $makensis) { throw 'NSIS 3.x makensis.exe is required on PATH.' }
$wixVersion = (& $wix.Source --version | Out-String).Trim()
if ($wixVersion -notmatch '(^|\s)(4|5)\.') {
    throw "Unsupported WiX version '$wixVersion'; use WiX Toolset v4 or v5."
}

New-Item -ItemType Directory -Force -Path $outputRoot | Out-Null
$stage = Join-Path ([IO.Path]::GetTempPath()) ("starfox-hd-windows-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $stage | Out-Null
try {
    Copy-Item -LiteralPath (Join-Path $binaryRoot 'starfox1-hd.exe') -Destination (Join-Path $stage 'starfox1-hd.exe')
    Copy-Item -LiteralPath (Join-Path $binaryRoot 'starfox2-hd.exe') -Destination (Join-Path $stage 'starfox2-hd.exe')
    Copy-Item -LiteralPath $iconPath -Destination (Join-Path $stage 'StarFoxHD.ico')
    Copy-Item -LiteralPath $icon2Path -Destination (Join-Path $stage 'StarFox2HD.ico')

    $msi = Join-Path $outputRoot ("StarFoxHD-{0}-windows-x64.msi" -f $Version)
    & $wix.Source build (Join-Path $scriptDir 'StarFoxHD.wxs') '-arch' 'x64' '-o' $msi "-dVersion=$Version" "-dBinaryDir=$stage" "-dIconPath=$(Join-Path $stage 'StarFoxHD.ico')" "-dIcon2Path=$(Join-Path $stage 'StarFox2HD.ico')"
    if ($LASTEXITCODE -ne 0) { throw "WiX build failed with exit code $LASTEXITCODE." }

    $nsis = Join-Path $outputRoot ("StarFoxHD-{0}-windows-x64.exe" -f $Version)
    & $makensis.Source "/DVersion=$Version" "/DStageDir=$stage" "/DOutFile=$nsis" (Join-Path $scriptDir 'StarFoxHD.nsi')
    if ($LASTEXITCODE -ne 0) { throw "NSIS build failed with exit code $LASTEXITCODE." }

    Copy-Item -LiteralPath (Join-Path $stage 'starfox1-hd.exe') -Destination (Join-Path $outputRoot ("StarFoxHD-{0}-SF1-portable.exe" -f $Version))
    Copy-Item -LiteralPath (Join-Path $stage 'starfox2-hd.exe') -Destination (Join-Path $outputRoot ("StarFox2HD-{0}-portable.exe" -f $Version))
    Write-Host "Created $msi"
    Write-Host "Created $nsis"
} finally {
    Remove-Item -LiteralPath $stage -Recurse -Force -ErrorAction SilentlyContinue
}
