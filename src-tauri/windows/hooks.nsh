; Sumi's additions to Tauri's installer. Uninstalling deletes the value that starts Sumi with Windows, and the mark
; Task Manager may have left for it, both named after the app's identifier (src-tauri/src/startup.rs). An update
; keeps them: the new version starts with Windows as the old one did.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${BUNDLEID}"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "${BUNDLEID}"
  ${EndIf}
!macroend
