!ifndef PACKAGE_DIR
  !error "PACKAGE_DIR is required"
!endif
!ifndef OUTPUT_FILE
  !error "OUTPUT_FILE is required"
!endif
!ifndef SOURCE_TRUST_FINGERPRINT
  !error "SOURCE_TRUST_FINGERPRINT is required"
!endif
!ifndef TARGET_TRUST_FINGERPRINT
  !error "TARGET_TRUST_FINGERPRINT is required"
!endif
!ifndef SOURCE_MANIFEST_SHA256
  !error "SOURCE_MANIFEST_SHA256 is required"
!endif
!ifndef TARGET_MANIFEST_SHA256
  !error "TARGET_MANIFEST_SHA256 is required"
!endif
!ifndef SOURCE_TUPLE
  !error "SOURCE_TUPLE is required"
!endif
!ifndef TARGET_TUPLE
  !error "TARGET_TUPLE is required"
!endif
!ifndef TRUST_TRANSITION_PROMPT
  !error "TRUST_TRANSITION_PROMPT is required"
!endif


Unicode true
Name "Projecta 1.0.1"
OutFile "${OUTPUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\Projecta\1.0.1"
RequestExecutionLevel user
ShowInstDetails show
ShowUninstDetails show
SetCompressor /SOLID lzma
SetCompressorDictSize 32
CRCCheck on
BrandingText "Projecta 1.0.1"

!include "MUI2.nsh"
Var StageDir
Var PreviousDir
Var PowerShell
Var HadPrevious
Var TrustConfirmationPath
Var VersionDir
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$SYSDIR\WindowsPowerShell\v1.0\powershell.exe"
!define MUI_FINISHPAGE_RUN_PARAMETERS "-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File $\"$INSTDIR\ProjectaStart.ps1$\""
!define MUI_FINISHPAGE_RUN_TEXT "Open Projecta"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Projecta-1.0.1-Release"

Function .onInit
  IfSilent silentInstall
  SetShellVarContext current
  MessageBox MB_ICONEXCLAMATION|MB_OKCANCEL|MB_DEFBUTTON2 "${TRUST_TRANSITION_PROMPT}" IDOK proceed
  Abort
silentInstall:
  SetErrorLevel 35
  Abort
proceed:
  SetShellVarContext current
  Return
FunctionEnd

Section "Install Projecta 1.0.1"
  StrCpy $TrustConfirmationPath "$INSTDIR\..\.projecta-trust-reset-confirmation.txt"
  ClearErrors
  Delete "$TrustConfirmationPath"
  IfFileExists "$TrustConfirmationPath" confirmationPathBlocked
  SetShellVarContext current
  StrCpy $PowerShell "$SYSDIR\WindowsPowerShell\v1.0\powershell.exe"
  CreateDirectory "$INSTDIR\.."
  GetTempFileName $0 "$INSTDIR\.."
  Delete "$0"
  StrCpy $StageDir "$0.staging"
  GetTempFileName $0 "$INSTDIR\.."
  Delete "$0"
  StrCpy $PreviousDir "$0.previous"
  CreateDirectory "$StageDir"
  SetOutPath "$StageDir"
  File /r "${PACKAGE_DIR}\*"

  ClearErrors
  ExecWait '"$PowerShell" -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File "$StageDir\ProjectaStart.ps1" -InstallOnly' $1
  IfErrors prerequisiteCheckFailed
  StrCmp $1 0 prerequisiteReady prerequisiteCheckFailed

prerequisiteCheckFailed:
  SetOutPath "$INSTDIR\.."
  RMDir /r "$StageDir"
  MessageBox MB_ICONSTOP|MB_OK "Projecta was not installed because a Microsoft prerequisite (WebView2 Evergreen runtime or Visual C++ runtime) could not be prepared or verified. Nothing in an existing Projecta installation or workspace was changed. Connect to the Internet, rerun setup, and approve each Microsoft installer through its own license screen and Windows UAC prompt if required. An installed Edge browser is not proof the WebView2 runtime is present. Error code: $1"
  SetErrorLevel 30
  Abort

prerequisiteReady:
  StrCpy $HadPrevious 0
  IfFileExists "$INSTDIR" backupExistingIfDir stageReady

backupExistingIfDir:
  IfFileExists "$INSTDIR\*.*" backupExisting stageReady

backupExisting:
  ClearErrors
  Rename "$INSTDIR" "$PreviousDir"
  IfErrors backupFailed
  StrCpy $HadPrevious 1

stageReady:
  SetOutPath "$INSTDIR\.."
  ClearErrors
  IfFileExists "$INSTDIR" removeEmptyTargetDir commitRename

removeEmptyTargetDir:
  RMDir "$INSTDIR"
  ClearErrors

commitRename:
  Rename "$StageDir" "$INSTDIR"
  IfErrors installCommitFailed
  ClearErrors
  FileOpen $0 "$TrustConfirmationPath" w
  IfErrors confirmationWriteFailed
  FileWrite $0 "formatVersion=1$\r$\n"
  FileWrite $0 "sourceProjectaVersion=1.0.0$\r$\n"
  FileWrite $0 "targetProjectaVersion=1.0.1$\r$\n"
  FileWrite $0 "sourcePublicKeyFingerprint=${SOURCE_TRUST_FINGERPRINT}$\r$\n"
  FileWrite $0 "targetPublicKeyFingerprint=${TARGET_TRUST_FINGERPRINT}$\r$\n"
  FileWrite $0 "sourceManifestSha256=${SOURCE_MANIFEST_SHA256}$\r$\n"
  FileWrite $0 "targetManifestSha256=${TARGET_MANIFEST_SHA256}$\r$\n"
  FileClose $0
  IfErrors confirmationWriteFailed
  ExecWait '"$INSTDIR\ProjectaLocal.exe" migrate' $1
  IfErrors migrationFailed
  Delete "$TrustConfirmationPath"
  StrCmp $1 3 migrationCommitted
  StrCmp $1 0 migrationReady migrationFailed

migrationCommitted:
  MessageBox MB_ICONEXCLAMATION|MB_OK "The candidate data tuple committed before setup was interrupted. Setup will activate the candidate package; v1.0.0 must not be started against this data."

migrationReady:
  ; Activate the stable CLI directory, active-package pointer, and the
  ; per-user PATH entry only after the data migration has committed.
  ; The helper restores the previous CLI/pointer/PATH exactly on failure.
  ExecWait '"$INSTDIR\runtime\python\python.exe" "$INSTDIR\projecta\scripts\install_layout.py" install --package-root "$INSTDIR" --cli-dir "$INSTDIR\..\cli" --manifest-sha256 ${TARGET_MANIFEST_SHA256}' $1
  IfErrors layoutActivationFailed
  StrCmp $1 0 layoutReady layoutActivationFailed

layoutReady:
  StrCmp $HadPrevious 1 removePrevious cleanupTempPrevious

cleanupTempPrevious:
  RMDir "$PreviousDir"

removePrevious:
  RMDir /r "$PreviousDir"
  Goto finishCommit

finishCommit:
  SetOutPath "$INSTDIR"
  ; A previous version's uninstaller sits beside the version
  ; directories, so when it runs NSIS gives it the shared parent as
  ; $INSTDIR and its recursive cleanup would delete this install and
  ; the stable cli directory. Move each previous uninstaller into its
  ; own version directory, where the same cleanup resolves $INSTDIR
  ; to that directory only, and repoint its registered uninstall
  ; string there when such an entry already exists.
  FindFirst $4 $0 "$INSTDIR\..\uninstall-*.exe"
relocatePreviousUninstaller:
  StrCmp $0 "" relocateDone
  StrCmp $0 "uninstall-1.0.1.exe" relocateNext
  StrLen $1 $0
  IntOp $1 $1 - 14
  StrCpy $2 $0 $1 10
  IfFileExists "$INSTDIR\..\$2\*" 0 relocateNext
  Rename "$INSTDIR\..\$0" "$INSTDIR\..\$2\$0"
  IfErrors relocateNext
  ClearErrors
  ReadRegStr $3 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Projecta-$2-Release" "UninstallString"
  IfErrors relocateNext
  StrCmp $3 "" relocateNext
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Projecta-$2-Release" "UninstallString" "$\"$INSTDIR\..\$2\$0$\""
  Goto relocateNext
relocateNext:
  FindNext $4 $0
  Goto relocatePreviousUninstaller
relocateDone:
  FindClose $4
  WriteUninstaller "$INSTDIR\..\uninstall-1.0.1.exe"
  CreateDirectory "$SMPROGRAMS\Projecta"
  CreateShortCut "$SMPROGRAMS\Projecta\Projecta.lnk" "$PowerShell" "-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File $\"$INSTDIR\ProjectaStart.ps1$\"" "$INSTDIR\Projecta.exe" 0 SW_SHOWNORMAL "" "Projecta 1.0.1"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "Projecta 1.0.1"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "1.0.1"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\Projecta.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" "$\"$INSTDIR\..\uninstall-1.0.1.exe$\""
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  Goto installComplete

layoutActivationFailed:
  MessageBox MB_ICONSTOP|MB_OK "Projecta could not safely activate the command-line entry point. The previous CLI binary, active-package pointer, and per-user PATH were restored, and the previous application folder was retained; candidate files are retained for diagnosis. If setup was interrupted, do not launch v1.0.0 until you verify whether the installation record committed. Retry setup or follow the exact-tuple recovery runbook."
  SetErrorLevel 36
  Abort

confirmationPathBlocked:
  MessageBox MB_ICONSTOP|MB_OK "Projecta could not safely prepare the owner-confirmation record. No data migration was run. Remove or inspect the stale transition record, then rerun this installer interactively."
  SetErrorLevel 35
  Abort

confirmationWriteFailed:
  Delete "$TrustConfirmationPath"
  MessageBox MB_ICONSTOP|MB_OK "Projecta could not safely record the owner-confirmed trust transition. No data migration was run; the v1.0.0 data remains unchanged."
  SetErrorLevel 34
  Abort

 migrationFailed:
  Delete "$TrustConfirmationPath"
  SetOutPath "$INSTDIR\.."
  MessageBox MB_ICONSTOP|MB_OK "The versioned data migration was not confirmed. The previous application and its shortcut were left unchanged; candidate files are retained for diagnosis. If setup was interrupted, do not launch v1.0.0 until you verify whether the installation record committed. Retry setup or follow the exact-tuple recovery runbook."
  SetErrorLevel 34
  Abort

backupFailed:
  SetOutPath "$INSTDIR\.."
  RMDir /r "$StageDir"
  MessageBox MB_ICONSTOP|MB_OK "Projecta could not safely replace the existing installation. The existing application files and workspace were left in place. Close any open Projecta installer or application and retry."
  SetErrorLevel 31
  Abort

installCommitFailed:
  StrCmp $HadPrevious 1 restorePrevious previousInstallPreserved

restorePrevious:
  ClearErrors
  Rename "$PreviousDir" "$INSTDIR"
  IfErrors rollbackFailed previousInstallPreserved

previousInstallPreserved:
  RMDir /r "$StageDir"
  RMDir "$PreviousDir"
  MessageBox MB_ICONSTOP|MB_OK "Projecta could not commit the staged application files. The previous installation was restored or left in place. Your workspace was not changed. Retry setup."
  SetErrorLevel 32
  Abort

rollbackFailed:
  MessageBox MB_ICONSTOP|MB_OK "Projecta could not commit the staged files and could not restore the previous application folder automatically. Your previous application files remain at $PreviousDir; workspace data was not changed. Contact the Projecta owner before retrying."
  SetErrorLevel 33
  Abort

installComplete:
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  ; A per-user uninstaller sits beside the version directory, so NSIS sets
  ; $INSTDIR to the shared Programs\Projecta parent. Remove only this exact
  ; version, and remove the shared shortcut only when it launches this install.
  StrCpy $VersionDir "$INSTDIR\1.0.1"
  StrCpy $PowerShell "$SYSDIR\WindowsPowerShell\v1.0\powershell.exe"
  ; Remove the stable CLI, pointer, and PATH entry only when they belong
  ; to this version; a newer active package keeps them untouched.
  ExecWait '"$VersionDir\runtime\python\python.exe" "$VersionDir\projecta\scripts\install_layout.py" uninstall --package-root "$VersionDir" --cli-dir "$INSTDIR\cli"' $2
  IfFileExists "$SMPROGRAMS\Projecta\Projecta.lnk" 0 shortcutCleanupDone
  ; A short temp script avoids NSIS's 1024-character command-string limit while
  ; still inspecting the real shortcut target. If it cannot be written, the
  ; shortcut is preserved rather than removed for another installation.
  StrCpy $0 "$TEMP\projecta-shortcut-check.ps1"
  ClearErrors
  FileOpen $1 "$0" w
  IfErrors shortcutCleanupDone
  FileWrite $1 "$$programs=[Environment]::GetFolderPath('Programs')$\r$\n"
  FileWrite $1 "$$lnk=Join-Path $$programs 'Projecta\Projecta.lnk'$\r$\n"
  FileWrite $1 "$$ver=$$env:PROJECTA_UNINSTALL_VERSION_DIR$\r$\n"
  FileWrite $1 "if((Test-Path -LiteralPath $$lnk) -and $$ver){$$a=(New-Object -ComObject WScript.Shell).CreateShortcut($$lnk).Arguments;$$own=Join-Path $$ver 'ProjectaStart.ps1';if($$a -like ('*'+$$own+'*')){Remove-Item -LiteralPath $$lnk -Force}}$\r$\n"
  FileClose $1
  System::Call 'kernel32::SetEnvironmentVariable(t "PROJECTA_UNINSTALL_VERSION_DIR", t "$VersionDir")'
  ExecWait '"$PowerShell" -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File "$0"' $2
  Delete "$0"
shortcutCleanupDone:
  RMDir "$SMPROGRAMS\Projecta"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  Delete "$INSTDIR\uninstall-1.0.1.exe"
  RMDir /r "$VersionDir"
  RMDir "$INSTDIR\cli"
  RMDir "$INSTDIR"
  MessageBox MB_ICONINFORMATION|MB_OK "Projecta application files and shortcuts were removed. Your mutable workspace, databases, secrets, and evidence under %LOCALAPPDATA%\Projecta were intentionally retained. Back up and review that data before deleting it yourself."
SectionEnd
