; Tauri's installer adds a desktop shortcut on every silent/passive install,
; which includes auto-updates. Keep one only if the user already had it.
Var HadDesktopShortcut

!macro NSIS_HOOK_PREINSTALL
  StrCpy $HadDesktopShortcut 0
  ${If} ${FileExists} "$DESKTOP\${PRODUCTNAME}.lnk"
    StrCpy $HadDesktopShortcut 1
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} $HadDesktopShortcut = 0
    Delete "$DESKTOP\${PRODUCTNAME}.lnk"
  ${EndIf}
!macroend
