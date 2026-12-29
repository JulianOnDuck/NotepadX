; NotepadX - Inno Setup 6 script
; Normally compiled through scripts\package.ps1 -Setup, which passes:
;   /DAppVersion=<version> /DSourceDir=<staged package folder>
;   /DOutputDir=<output folder> /DOutputBaseFilename=NotepadX-Setup-<version>-win64
; This creates a standard Windows setup wizard with Start Menu / desktop icons,
; an optional "Open with NotepadX" context-menu entry, and an uninstaller in
; Settings > Apps.

#ifndef AppVersion
  #define AppVersion "1.0.0"
#endif
#ifndef SourceDir
  #define SourceDir "..\..\target\package\NotepadX-" + AppVersion + "-win64"
#endif
#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif
#ifndef OutputBaseFilename
  #define OutputBaseFilename "NotepadX-Setup-" + AppVersion + "-win64"
#endif

[Setup]
AppId={{8E3F6A52-4B7C-4D1E-9A2F-6C5D8E1B7A34}
AppName=NotepadX
AppVersion={#AppVersion}
AppVerName=NotepadX {#AppVersion}
AppPublisher=JulianOnDuck
AppPublisherURL=https://github.com/JulianOnDuck/NotepadX
AppSupportURL=https://github.com/JulianOnDuck/NotepadX
AppUpdatesURL=https://github.com/JulianOnDuck/NotepadX
DefaultDirName={autopf}\NotepadX
DefaultGroupName=NotepadX
DisableProgramGroupPage=yes
LicenseFile={#SourceDir}\LICENSE
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBaseFilename}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\notepadx.exe
VersionInfoProductName=NotepadX
VersionInfoCompany=JulianOnDuck
VersionInfoDescription=NotepadX Setup
SetupLogging=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "contextmenu"; Description: "Add ""Open with NotepadX"" to the file context menu"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\notepadx.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\version.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\samples\*"; DestDir: "{app}\samples"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist

[Icons]
Name: "{group}\NotepadX"; Filename: "{app}\notepadx.exe"
Name: "{autodesktop}\NotepadX"; Filename: "{app}\notepadx.exe"; Tasks: desktopicon

[Registry]
; "Open with" application registration (current user)
Root: HKCU; Subkey: "Software\Classes\Applications\notepadx.exe"; ValueType: string; ValueName: ""; ValueData: "NotepadX"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Applications\notepadx.exe"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "NotepadX"
Root: HKCU; Subkey: "Software\Classes\Applications\notepadx.exe\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\notepadx.exe,0"
Root: HKCU; Subkey: "Software\Classes\Applications\notepadx.exe\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\notepadx.exe"" ""%1"""
; App Paths: Win+R -> notepadx
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\notepadx.exe"; ValueType: string; ValueName: ""; ValueData: "{app}\notepadx.exe"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\notepadx.exe"; ValueType: string; ValueName: "Path"; ValueData: "{app}"
; Optional context menu entry
Root: HKCU; Subkey: "Software\Classes\*\shell\NotepadX"; ValueType: string; ValueName: ""; ValueData: "Open with NotepadX"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\*\shell\NotepadX"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\notepadx.exe"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\*\shell\NotepadX\command"; ValueType: string; ValueName: ""; ValueData: """{app}\notepadx.exe"" ""%1"""; Tasks: contextmenu

[Run]
Filename: "{app}\notepadx.exe"; Description: "{cm:LaunchProgram,NotepadX}"; Flags: nowait postinstall skipifsilent