#define AppName "GLB Viewer"
#ifndef AppVersion
  #define AppVersion "1.1.5"
#endif
#define AppPublisher "VeloraTech"

[Setup]
AppId={{8D01F4C2-4C65-4A61-94E0-3F1F9F1C7B10}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
DefaultDirName={autopf}\GLB Viewer
DefaultGroupName=GLB Viewer
UninstallDisplayIcon={app}\launcher.exe
OutputDir=..\dist
OutputBaseFilename=GLB-Viewer-Setup-v{#AppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=admin
SetupLogging=yes

[Files]
Source: "..\launcher.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\build-info.txt"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\viewer.html"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\mcp-server.mjs"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\mcp-http-server.mjs"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\src\editor\*"; DestDir: "{app}\src\editor"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\src\core\*"; DestDir: "{app}\src\core"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\scripts\update-viewer.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "..\three\*"; DestDir: "{app}\three"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\sample\*"; DestDir: "{app}\sample"; Flags: ignoreversion recursesubdirs createallsubdirs

[Registry]
Root: HKCR; Subkey: ".glb\OpenWithProgids"; ValueType: string; ValueName: "GLBViewer"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCR; Subkey: "GLBViewer"; ValueType: string; ValueName: ""; ValueData: "GLB Viewer model"; Flags: uninsdeletekey
Root: HKCR; Subkey: "GLBViewer\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\launcher.exe,0"
Root: HKCR; Subkey: "GLBViewer\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\launcher.exe"" ""%1"""
Root: HKCR; Subkey: "Applications\launcher.exe"; ValueName: "FriendlyAppName"; ValueType: string; ValueData: "GLB Viewer"; Flags: uninsdeletekey
Root: HKCR; Subkey: "Applications\launcher.exe\SupportedTypes"; ValueName: ".glb"; ValueType: string; ValueData: ""; Flags: uninsdeletevalue
Root: HKCR; Subkey: "Applications\launcher.exe\shell\open\command"; ValueName: ""; ValueType: string; ValueData: """{app}\launcher.exe"" ""%1"""

[Icons]
Name: "{group}\GLB Viewer"; Filename: "{app}\launcher.exe"

[Run]
Filename: "{app}\launcher.exe"; Description: "Launch GLB Viewer"; Flags: postinstall nowait skipifsilent
