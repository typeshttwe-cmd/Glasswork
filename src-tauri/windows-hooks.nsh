; Before uninstalling, ask Glasswork to quit cleanly (or, if it is not
; running, to undo anything a crash left changed): the taskbar comes back.
!macro NSIS_HOOK_PREUNINSTALL
  IfFileExists "$INSTDIR\glasswork.exe" 0 +2
    ExecWait '"$INSTDIR\glasswork.exe" --quit'
!macroend
