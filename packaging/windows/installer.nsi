Unicode true
!include "LogicLib.nsh"
!include "MUI2.nsh"
!include "x64.nsh"

!define APP_NAME "Paddle '76"
!ifndef APP_VERSION
!define APP_VERSION "0.1.0"
!endif
!define APP_EXE "target/x86_64-pc-windows-gnu/release/paddle76.exe"

Name "${APP_NAME}"
OutFile "dist/Paddle-76-Setup.exe"
InstallDir "$PROGRAMFILES64\Paddle '76"
InstallDirRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Paddle76" "InstallLocation"
RequestExecutionLevel admin
SetCompressor /SOLID lzma

VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "FileDescription" "${APP_NAME} Installer"
VIAddVersionKey "FileVersion" "${APP_VERSION}"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"

!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function .onInit
    ${IfNot} ${RunningX64}
        MessageBox MB_ICONSTOP "Paddle '76 requires 64-bit Windows."
        Abort
    ${EndIf}
FunctionEnd

Section "Paddle '76" MainSection
    SetRegView 64
    SetShellVarContext all
    SetOutPath "$INSTDIR"
    File /oname=paddle76.exe "${APP_EXE}"
    File /oname=paddle76.ico "assets/paddle76-icon.ico"
    File /oname=Righteous-OFL.txt "assets/Righteous-OFL.txt"
    File /oname=LICENSE.txt "LICENSE"
    File /oname=THIRD_PARTY_LICENSES.html "THIRD_PARTY_LICENSES.html"
    WriteUninstaller "$INSTDIR\Uninstall.exe"

    CreateDirectory "$SMPROGRAMS\Paddle '76"
    CreateShortcut "$SMPROGRAMS\Paddle '76\Paddle '76.lnk" "$INSTDIR\paddle76.exe" "" "$INSTDIR\paddle76.ico"

    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Paddle76" "DisplayName" "${APP_NAME}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Paddle76" "DisplayVersion" "${APP_VERSION}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Paddle76" "InstallLocation" "$INSTDIR"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Paddle76" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Paddle76" "DisplayIcon" "$INSTDIR\paddle76.ico"
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Paddle76" "NoModify" 1
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Paddle76" "NoRepair" 1
SectionEnd

Section "Uninstall"
    SetRegView 64
    SetShellVarContext all
    Delete "$SMPROGRAMS\Paddle '76\Paddle '76.lnk"
    RMDir "$SMPROGRAMS\Paddle '76"
    Delete "$INSTDIR\paddle76.exe"
    Delete "$INSTDIR\paddle76.ico"
    Delete "$INSTDIR\Righteous-OFL.txt"
    Delete "$INSTDIR\LICENSE.txt"
    Delete "$INSTDIR\THIRD_PARTY_LICENSES.html"
    Delete "$INSTDIR\Uninstall.exe"
    RMDir "$INSTDIR"
    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Paddle76"
SectionEnd
