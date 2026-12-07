#define MyAppName "ADX Browser"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "AnonDevX"
#define MyAppExeName "adx.exe"

[Setup]
AppId={{B6D7B9C2-2D2C-4D3E-8A81-AD2026000001}}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\ADX
DefaultGroupName=ADX Browser
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=ADX-Setup
SetupIconFile=windows\app\assets\adx.ico
UninstallDisplayIcon={app}\adx.exe
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications= yes
Uninstallable=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Files]
Source: "dist\payload\adx.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\ADX Browser"; Filename: "{app}\adx.exe"
Name: "{autodesktop}\ADX Browser"; Filename: "{app}\adx.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\adx.exe"; Parameters: "--install"; Description: "Register ADX Browser with Windows"; Flags: postinstall runhidden

[UninstallRun]
Filename: "{app}\adx.exe"; Parameters: "--uninstall"; Flags: runhidden

[UninstallDelete]
Type: filesandordirs; Name: "{app}"
