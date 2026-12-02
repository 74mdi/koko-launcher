; Koko Launcher installer. Build: makensis -DVERSION=0.1.0 -DGUI=path\koko-launcher.exe -DCLI=path\koko.exe koko-launcher.nsi
Unicode true
!define NAME "Koko Launcher"
!ifndef VERSION
  !define VERSION "0.0.0"
!endif
Name "${NAME}"
OutFile "koko-launcher-${VERSION}-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Koko Launcher"
RequestExecutionLevel user
SetCompressor /SOLID lzma

Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "Install"
  SetOutPath "$INSTDIR"
  File "${GUI}"
  File "${CLI}"
  File "..\..\LICENSE"
  File "..\..\NOTICE.md"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Koko Launcher.lnk" "$INSTDIR\koko-launcher.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\KokoLauncher" "DisplayName" "${NAME}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\KokoLauncher" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\KokoLauncher" "Publisher" "7amdi"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\KokoLauncher" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\koko-launcher.exe"
  Delete "$INSTDIR\koko.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NOTICE.md"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Koko Launcher.lnk"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\KokoLauncher"
SectionEnd
