; Windows installer of TuringCheck (Inno Setup 6). Built by tools/package.ps1, which gives
; MyVersion (version number) and Stage (folder holding the files to install).
#ifndef MyVersion
  #error MyVersion is not defined: run tools/package.ps1
#endif

[Setup]
AppId={{6F2B7A52-3C0E-4B8D-9C57-2D8E1A4F7B90}
AppName=TuringCheck
AppVersion={#MyVersion}
AppPublisher=TDLC
AppPublisherURL=https://github.com/TDLCTV/TuringCheck
DefaultDirName={autopf}\TuringCheck
DefaultGroupName=TuringCheck
DisableProgramGroupPage=yes
; Installs for the current user without administrator rights; "for all users" can be chosen.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile={#Stage}\LICENSE
SetupIconFile=..\app\icons\icon.ico
UninstallDisplayIcon={app}\TuringCheck.exe
OutputDir=..\dist
OutputBaseFilename=TuringCheck-{#MyVersion}-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#Stage}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{group}\TuringCheck"; Filename: "{app}\TuringCheck.exe"
Name: "{autodesktop}\TuringCheck"; Filename: "{app}\TuringCheck.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\TuringCheck.exe"; Description: "{cm:LaunchProgram,TuringCheck}"; Flags: nowait postinstall skipifsilent
