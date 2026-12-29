; Tauri's installer closes only aurora.exe. AI sessions keep aurora-mcp.exe
; running, and Windows cannot replace or delete a running program. The server
; holds no unsaved work, so it is closed without asking.
!macro CLOSE_AURORA_MCP
  !if "${INSTALLMODE}" == "currentUser"
    nsis_tauri_utils::KillProcessCurrentUser "aurora-mcp.exe"
  !else
    nsis_tauri_utils::KillProcess "aurora-mcp.exe"
  !endif
  Pop $R0
  ${If} $R0 = 0
    Sleep 500
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro CLOSE_AURORA_MCP
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro CLOSE_AURORA_MCP
!macroend
