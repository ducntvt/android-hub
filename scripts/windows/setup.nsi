Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
Name "Android Hub"
OutFile "${OUTPUT}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Android Hub"
SetCompressor /SOLID lzma
!define APPKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\AndroidHub"
!define MUI_ICON "..\..\crates\desktop\assets\android-hub.ico"
!define MUI_UNICON "${MUI_ICON}"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\AndroidHub.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function .onInit
!ifdef ARM64
  ${IfNot} ${IsNativeARM64}
    MessageBox MB_ICONSTOP "Use the standard installer on Intel or AMD Windows." /SD IDOK
    Abort
  ${EndIf}
  MessageBox MB_OKCANCEL|MB_ICONINFORMATION "Windows ARM64 preview. Local Android emulators are unavailable. You can use a physical Android device with ADB." /SD IDOK IDOK +2
  Abort
!else
  ${IfNot} ${IsNativeAMD64}
    MessageBox MB_ICONSTOP "This installer requires x64 Windows. Use the ARM64 installer on Windows on Arm." /SD IDOK
    Abort
  ${EndIf}
!endif
FunctionEnd

Section
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  SetOverwrite on
  File "${STAGE}\AndroidHub.exe"
  File "${STAGE}\THIRD-PARTY-NOTICES.txt"
  File "${STAGE}\WINDOWS-NOTICES.txt"
  File "${STAGE}\README.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortCut "$SMPROGRAMS\Android Hub.lnk" "$INSTDIR\AndroidHub.exe"
  WriteRegStr HKCU "${APPKEY}" "DisplayName" "Android Hub"
  WriteRegStr HKCU "${APPKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${APPKEY}" "DisplayIcon" "$INSTDIR\AndroidHub.exe"
  WriteRegStr HKCU "${APPKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${APPKEY}" "UninstallString" '$\"$INSTDIR\Uninstall.exe$\"'
  WriteRegDWORD HKCU "${APPKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${APPKEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  ClearErrors
  Delete "$INSTDIR\AndroidHub.exe"
  IfErrors 0 +3
    MessageBox MB_ICONSTOP "Close Android Hub before uninstalling." /SD IDOK
    Abort
  Delete "$INSTDIR\THIRD-PARTY-NOTICES.txt"
  Delete "$INSTDIR\WINDOWS-NOTICES.txt"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\Uninstall.exe"
  Delete "$SMPROGRAMS\Android Hub.lnk"
  DeleteRegKey HKCU "${APPKEY}"
  RMDir "$INSTDIR"
SectionEnd
