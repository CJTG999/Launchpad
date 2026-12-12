#define AppName "Launchpad"
#define AppVersion "0.2.0"
#define AppPublisher "CJTG999"
#define AppExeName "launchpad.exe"

[Setup]
AppId={{A3B78E1C-4B73-4C6B-9D92-6E29D8B2A6F1}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
DefaultDirName={autopf}\Launchpad
DefaultGroupName=Launchpad
UninstallDisplayIcon={app}\{#AppExeName}
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=admin
OutputDir=..\dist
OutputBaseFilename=Launchpad-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
DisableProgramGroupPage=yes
CloseApplications=yes
RestartApplications=no

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\launchpad.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Launchpad"; Filename: "{app}\{#AppExeName}"
Name: "{autodesktop}\Launchpad"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Run]
Filename: "{app}\{#AppExeName}"; Description: "Launch Launchpad"; Flags: postinstall nowait skipifsilent
