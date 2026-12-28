#ifndef MyAppVersion
  #define MyAppVersion "0.1.0"
#endif

#ifndef StageDir
  #define StageDir "..\..\dist\MMKart-windows-x86_64-portable"
#endif

[Setup]
AppId={{7B6E0A2C-9E38-4F62-A4F1-6C8D3E1A5B90}}
AppName=MMKart
AppVersion={#MyAppVersion}
AppPublisher=MMKart
; Per-user install avoids UAC prompts and keeps mmkart_profile.json & assets/ writable
PrivilegesRequired=lowest
DefaultDirName={autopf}\MMKart
DefaultGroupName=MMKart
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\..\LICENSE
OutputDir=..\..\dist
OutputBaseFilename=MMKart-windows-x86_64-setup
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
SetupIconFile=..\..\assets\icon\mmkart.ico
UninstallDisplayIcon={app}\assets\icon\mmkart.ico

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#StageDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\MMKart"; Filename: "{app}\mmkart.exe"; WorkingDir: "{app}"; IconFilename: "{app}\assets\icon\mmkart.ico"
Name: "{group}\MMKart Assets Folder"; Filename: "{app}\assets"
Name: "{group}\MMKart User Guide"; Filename: "{app}\docs\PANDUAN_MMKART.md"
Name: "{group}\Uninstall MMKart"; Filename: "{uninstallexe}"
Name: "{autodesktop}\MMKart"; Filename: "{app}\mmkart.exe"; WorkingDir: "{app}"; IconFilename: "{app}\assets\icon\mmkart.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\mmkart.exe"; Description: "{cm:LaunchProgram,MMKart}"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent
