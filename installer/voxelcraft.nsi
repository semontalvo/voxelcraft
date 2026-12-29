!include "MUI2.nsh"
!include "LogicLib.nsh"

Unicode True
!define APP_NAME "VoxelCraft"
!define APP_VERSION "2.0.0"
!define APP_PUBLISHER "VoxelCraft"
!define APP_EXE "VoxelCraft.exe"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"

Name "${APP_NAME} ${APP_VERSION}"
OutFile "..\dist\VoxelCraft-Setup-${APP_VERSION}.exe"
InstallDir "$LOCALAPPDATA\Programs\${APP_NAME}"
InstallDirRegKey HKCU "Software\${APP_NAME}" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ShowInstDetails show
ShowUnInstDetails show

!define MUI_ABORTWARNING
!define MUI_ICON "voxelcraft.ico"
!define MUI_UNICON "voxelcraft.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Ejecutar ${APP_NAME} ahora"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Spanish"

VIProductVersion "2.0.0.0"
VIAddVersionKey /LANG=${LANG_SPANISH} "ProductName" "${APP_NAME}"
VIAddVersionKey /LANG=${LANG_SPANISH} "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey /LANG=${LANG_SPANISH} "FileDescription" "Instalador de ${APP_NAME}"
VIAddVersionKey /LANG=${LANG_SPANISH} "FileVersion" "${APP_VERSION}.0"
VIAddVersionKey /LANG=${LANG_SPANISH} "ProductVersion" "${APP_VERSION}"
VIAddVersionKey /LANG=${LANG_SPANISH} "LegalCopyright" "MIT OR Apache-2.0"

Section "${APP_NAME} (Requerido)" SecMain
    SectionIn RO
    SetOutPath "$INSTDIR"

    File "..\dist\staging\${APP_EXE}"
    File "..\dist\staging\README.md"
    File "..\dist\staging\VoxelCraft-Debug.bat"
    File /nonfatal "..\dist\staging\*.dll"

    WriteRegStr HKCU "Software\${APP_NAME}" "InstallDir" "$INSTDIR"
    WriteUninstaller "$INSTDIR\Uninstall.exe"

    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${APP_PUBLISHER}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
    WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1

    ; Tamaño estimado en KB
    ${If} ${FileExists} "$INSTDIR\${APP_EXE}"
        FileOpen $0 "$INSTDIR\${APP_EXE}" r
        FileSeek $0 0 END $1
        FileClose $0
        IntOp $1 $1 / 1024
        WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $1
    ${EndIf}
SectionEnd

Section "Acceso directo en el Escritorio" SecDesktop
    CreateShortcut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0
SectionEnd

Section "Accesos directos en el Menú Inicio" SecStartMenu
    CreateDirectory "$SMPROGRAMS\${APP_NAME}"
    CreateShortcut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0
    CreateShortcut "$SMPROGRAMS\${APP_NAME}\${APP_NAME} (Modo Debug).lnk" "$INSTDIR\VoxelCraft-Debug.bat" "" "$INSTDIR\${APP_EXE}" 0
    CreateShortcut "$SMPROGRAMS\${APP_NAME}\Desinstalar ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\Uninstall.exe" 0
SectionEnd

Section "Plantilla de Texture Pack 32×32" SecTemplatePack
    SetOutPath "$INSTDIR\texture_packs\template"
    File /r "..\dist\staging\texture_packs\template\*.*"
SectionEnd

Section "Add-On de ejemplo (JSON)" SecExampleAddon
    SetOutPath "$INSTDIR\addons"
    File "..\dist\staging\addons\ejemplo_addon.json"
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
    !insertmacro MUI_DESCRIPTION_TEXT ${SecMain} "Archivos principales de ${APP_NAME} (ejecutable nativo de 64 bits con ícono integrado y sin dependencias externas)."
    !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} "Crea un icono de acceso directo en el Escritorio."
    !insertmacro MUI_DESCRIPTION_TEXT ${SecStartMenu} "Crea accesos directos en el Menú Inicio (incluye modo diagnóstico y desinstalador)."
    !insertmacro MUI_DESCRIPTION_TEXT ${SecTemplatePack} "Instala todas las texturas base 32×32 en PNG para crear texture packs personalizados."
    !insertmacro MUI_DESCRIPTION_TEXT ${SecExampleAddon} "Instala un Add-On JSON de ejemplo con recetas personalizadas en la carpeta addons."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
    Delete "$DESKTOP\${APP_NAME}.lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME} (Modo Debug).lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\Desinstalar ${APP_NAME}.lnk"
    RMDir "$SMPROGRAMS\${APP_NAME}"

    Delete "$INSTDIR\${APP_EXE}"
    Delete "$INSTDIR\README.md"
    Delete "$INSTDIR\VoxelCraft-Debug.bat"
    Delete "$INSTDIR\*.dll"
    Delete "$INSTDIR\Uninstall.exe"
    Delete "$INSTDIR\addons\ejemplo_addon.json"
    RMDir "$INSTDIR\addons"
    RMDir /r "$INSTDIR\texture_packs\template"
    RMDir "$INSTDIR\texture_packs"
    RMDir "$INSTDIR"

    DeleteRegKey HKCU "${UNINSTALL_KEY}"
    DeleteRegKey /ifempty HKCU "Software\${APP_NAME}"
    ; Los mundos guardados del usuario en %APPDATA%\VoxelCraft\saves se conservan intactos.
SectionEnd
