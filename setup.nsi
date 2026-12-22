Unicode true
!include "MUI2.nsh"
Name "Folio"
OutFile "Setup.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Folio"
SetCompressor /SOLID lzma
VIProductVersion "1.2.0.0"
VIAddVersionKey "ProductName" "Folio"
VIAddVersionKey "FileDescription" "Folio Setup"
VIAddVersionKey "FileVersion" "1.2.0"
VIAddVersionKey "LegalCopyright" "Folio contributors"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\Folio.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File /oname=Folio.exe "target\release\folio.exe"
  File "LICENSE"
  File "assets\OFL.txt"
  File "THIRD_PARTY.txt"
  File "assets\linguist-LICENSE.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Folio.lnk" "$INSTDIR\Folio.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "DisplayName" "Folio"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "DisplayVersion" "1.2.0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "DisplayIcon" "$INSTDIR\Folio.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Classes\Folio.Text" "" "Text document"
  WriteRegStr HKCU "Software\Classes\Folio.Text\DefaultIcon" "" "$INSTDIR\Folio.exe,0"
  WriteRegStr HKCU "Software\Classes\Folio.Text\shell\open\command" "" '"$INSTDIR\Folio.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\.txt\OpenWithProgids" "Folio.Text" ""
  WriteRegStr HKCU "Software\Classes\Applications\Folio.exe\shell\open\command" "" '"$INSTDIR\Folio.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\Applications\Folio.exe\SupportedTypes" ".txt" ""
  WriteRegStr HKCU "Software\Folio\Capabilities" "ApplicationName" "Folio"
  WriteRegStr HKCU "Software\Folio\Capabilities" "ApplicationDescription" "Text editor for Windows"
  WriteRegStr HKCU "Software\Folio\Capabilities" "ApplicationIcon" "$INSTDIR\Folio.exe,0"
  WriteRegStr HKCU "Software\Folio\Capabilities\FileAssociations" ".txt" "Folio.Text"
  WriteRegStr HKCU "Software\RegisteredApplications" "Folio" "Software\Folio\Capabilities"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\Folio.lnk"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio"
  DeleteRegValue HKCU "Software\RegisteredApplications" "Folio"
  DeleteRegKey HKCU "Software\Folio\Capabilities"
  DeleteRegKey /ifempty HKCU "Software\Folio"
  DeleteRegKey HKCU "Software\Classes\Folio.Text"
  DeleteRegValue HKCU "Software\Classes\.txt\OpenWithProgids" "Folio.Text"
  DeleteRegKey HKCU "Software\Classes\Applications\Folio.exe"
  Delete "$INSTDIR\Folio.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\OFL.txt"
  Delete "$INSTDIR\THIRD_PARTY.txt"
  Delete "$INSTDIR\linguist-LICENSE.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd