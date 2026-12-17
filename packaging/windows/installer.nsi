Unicode true
RequestExecutionLevel user
SetCompressor /SOLID lzma
!include "MUI2.nsh"
!include "x64.nsh"

!define UninstallKey "Software\Microsoft\Windows\CurrentVersion\Uninstall\Qingzhou"
Name "晴舟"
OutFile "..\..\dist\windows\qingzhou-${VERSION}-windows-${ARCH}-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Qingzhou"
InstallDirRegKey HKCU "${UninstallKey}" "InstallLocation"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "晴舟"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "晴舟天气安装程序 (${ARCH})"
VIAddVersionKey "LegalCopyright" "Qingzhou contributors"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\qingzhou.exe"
!define MUI_FINISHPAGE_RUN_TEXT "启动晴舟"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "English"

Function .onInit
  !if "${ARCH}" == "x64"
    ${IfNot} ${RunningX64}
      MessageBox MB_OK|MB_ICONSTOP "请下载晴舟 x86 版。" /SD IDOK
      Abort
    ${EndIf}
  !endif
FunctionEnd

Section
  SetOutPath "$INSTDIR"
  File "${BINARY}"
  File "/oname=Qingzhou-README.md" "..\..\docs\guide.md"
  File "/oname=LICENSE.txt" "..\..\LICENSE"
  File "/oname=iced_wgpu-LICENSE.txt" "..\..\vendor\iced_wgpu\LICENSE"
  File "..\linux\tyme4rs-LICENSE.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\晴舟.lnk" "$INSTDIR\qingzhou.exe"
  WriteRegStr HKCU "${UninstallKey}" "DisplayName" "晴舟 (${ARCH})"
  WriteRegStr HKCU "${UninstallKey}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UninstallKey}" "DisplayIcon" "$INSTDIR\qingzhou.exe"
  WriteRegStr HKCU "${UninstallKey}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UninstallKey}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${UninstallKey}" "NoModify" 1
  WriteRegDWORD HKCU "${UninstallKey}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\晴舟.lnk"
  Delete "$INSTDIR\qingzhou.exe"
  Delete "$INSTDIR\Qingzhou-README.md"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\iced_wgpu-LICENSE.txt"
  Delete "$INSTDIR\tyme4rs-LICENSE.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UninstallKey}"
SectionEnd
