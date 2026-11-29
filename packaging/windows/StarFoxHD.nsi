; NSIS 3.x source. The build script supplies StageDir, Version, and OutFile.
Unicode true
Name "Star Fox HD"
Caption "Star Fox HD ${Version}"
OutFile "${OutFile}"
InstallDir "$LOCALAPPDATA\Programs\Star Fox HD"
InstallDirRegKey HKCU "Software\io.github.benwbooth.starfox-hd" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetShellVarContext current
Icon "${StageDir}\StarFoxHD.ico"
UninstallIcon "${StageDir}\StarFoxHD.ico"

VIProductVersion "${Version}.0"
VIAddVersionKey ProductName "Star Fox HD"
VIAddVersionKey CompanyName "Star Fox HD contributors"
VIAddVersionKey FileDescription "Star Fox HD and Star Fox 2 HD installer"
VIAddVersionKey ProductVersion "${Version}"

Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "Star Fox HD" SEC_MAIN
  SetOutPath "$INSTDIR\bin"
  File "${StageDir}\starfox1-hd.exe"
  File "${StageDir}\starfox2-hd.exe"

  ; User config, saves, and externally supplied data are deliberately outside $INSTDIR.
  CreateDirectory "$SMPROGRAMS\Star Fox HD"
  SetOutPath "$INSTDIR\bin"
  CreateShortCut "$SMPROGRAMS\Star Fox HD\Star Fox HD.lnk" "$INSTDIR\bin\starfox1-hd.exe" "" "${StageDir}\StarFoxHD.ico" 0 SW_SHOWNORMAL "" "io.github.benwbooth.starfox-hd"
  CreateShortCut "$SMPROGRAMS\Star Fox HD\Star Fox 2 HD.lnk" "$INSTDIR\bin\starfox2-hd.exe" "" "${StageDir}\StarFox2HD.ico" 0 SW_SHOWNORMAL "" "io.github.benwbooth.starfox-hd.SF2"

  WriteRegStr HKCU "Software\io.github.benwbooth.starfox-hd" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\io.github.benwbooth.starfox-hd" "DisplayName" "Star Fox HD"
  WriteRegStr HKCU "Software\io.github.benwbooth.starfox-hd.SF2" "InstallDir" "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\StarFoxHD" "DisplayName" "Star Fox HD"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\StarFoxHD" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\StarFoxHD" "DisplayVersion" "${Version}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\StarFoxHD" "Publisher" "Star Fox HD contributors"
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\Star Fox HD\Star Fox HD.lnk"
  Delete "$SMPROGRAMS\Star Fox HD\Star Fox 2 HD.lnk"
  RMDir "$SMPROGRAMS\Star Fox HD"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\StarFoxHD"
  DeleteRegKey HKCU "Software\io.github.benwbooth.starfox-hd"
  DeleteRegKey HKCU "Software\io.github.benwbooth.starfox-hd.SF2"
  Delete "$INSTDIR\bin\starfox1-hd.exe"
  Delete "$INSTDIR\bin\starfox2-hd.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR\bin"
  RMDir "$INSTDIR"
SectionEnd
