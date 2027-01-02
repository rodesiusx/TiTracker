; A touch on a notification opens "ttracker:<bill>". This tells Windows which app that is.
!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr HKCU "Software\Classes\ttracker" "" "T tracker"
  WriteRegStr HKCU "Software\Classes\ttracker" "URL Protocol" ""
  WriteRegStr HKCU "Software\Classes\ttracker\shell\open\command" "" '"$INSTDIR\${MAINBINARYNAME}.exe" "%1"'
!macroend
!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegKey HKCU "Software\Classes\ttracker"
!macroend
