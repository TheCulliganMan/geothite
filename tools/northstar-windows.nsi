Unicode true
RequestExecutionLevel user
Name "Northstar"
OutFile "Northstar-Windows.exe"
InstallDir "$LOCALAPPDATA\Programs\Northstar"
Icon "Geothite\geothite.ico"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Northstar"
Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
Section
  SetOutPath "$INSTDIR"
  File Geothite\Northstar.exe
  File Geothite\core-modular.crystalpack
  File Geothite\LICENSE
  File Geothite\geothite.ico
  ; A signed update extracts into its private cache, leaving the installed
  ; application, Start shortcut and uninstall registration alone.
  ReadEnvStr $0 "NORTHSTAR_EXTRACT_ONLY"
  StrCmp $0 "${VERSION}" complete
  ReadRegStr $0 HKCU "${KEY}" "UninstallString"
  StrCmp $0 '"$INSTDIR\Uninstall.exe"' 0 +2
  Delete "$INSTDIR\Geothite.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Northstar.lnk" "$INSTDIR\Northstar.exe" "" "$INSTDIR\geothite.ico"
  WriteRegStr HKCU "${KEY}" "DisplayName" "Northstar"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\geothite.ico"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
complete:
SectionEnd
Section "Uninstall"
  Delete "$SMPROGRAMS\Northstar.lnk"
  Delete "$INSTDIR\Northstar.exe"
  Delete "$INSTDIR\geothite.ico"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\core-modular.crystalpack"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${KEY}"
SectionEnd
