; Hooks of the Windows installer (V0.4.50). The installer is per person (installMode currentUser: no administrator rights, nothing
; outside the person's own folders), installs silently with /S, puts a Start menu entry and a desktop shortcut (both are the
; template's own; /NS leaves them out) and its uninstaller offers to forget what the app keeps for the person.

; Before the files go: ask whether to forget the saved server and the saved sign-in (the session in the Windows credential store).
; A silent removal (/S) asks nothing and keeps them, so an update that removes and installs again keeps the person signed in; to
; forget on a silent removal, run "RepoMemo.exe --forget-session" first.
!macro NSIS_HOOK_PREUNINSTALL
  IfSilent keep_session
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "Also forget the server and the sign-in RepoMemo saved on this computer?$\r$\n$\r$\nYour account and everything in it stay on the server. Choose No to keep them for a later install." IDNO keep_session
  ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --forget-session'
  keep_session:

  ; The personal edition (V0.11.259) keeps the person's work on this computer. It stays unless they say otherwise: the
  ; question starts on No, and a silent removal never asks.
  IfSilent keep_data
  IfFileExists "$INSTDIR\repomemo-server.exe" 0 keep_data
  MessageBox MB_YESNO|MB_ICONEXCLAMATION|MB_DEFBUTTON2 "Also remove my data?$\r$\n$\r$\nYour workspaces, files and backups in $LOCALAPPDATA\RepoMemo are deleted. This cannot be undone. Backups in a folder you chose elsewhere are kept." IDNO keep_data
  RMDir /r "$LOCALAPPDATA\RepoMemo\data"
  RMDir /r "$LOCALAPPDATA\RepoMemo\backups"
  RMDir /r "$LOCALAPPDATA\RepoMemo\logs"
  RMDir /r "$LOCALAPPDATA\RepoMemo\secrets"
  RMDir /r "$LOCALAPPDATA\RepoMemo\moving"
  Delete "$LOCALAPPDATA\RepoMemo\local.json"
  Delete "$LOCALAPPDATA\RepoMemo\bootstrap"
  ; The copies a restore put aside.
  Push $0
  Push $1
  FindFirst $0 $1 "$LOCALAPPDATA\RepoMemo\data.*"
  next_copy:
    StrCmp $1 "" no_more_copies
    RMDir /r "$LOCALAPPDATA\RepoMemo\$1"
    FindNext $0 $1
    Goto next_copy
  no_more_copies:
  FindClose $0
  Pop $1
  Pop $0
  keep_data:
!macroend
