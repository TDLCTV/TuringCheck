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

[UninstallDelete]
Type: dirifempty; Name: "{app}"

[Icons]
Name: "{group}\TuringCheck"; Filename: "{app}\TuringCheck.exe"
Name: "{autodesktop}\TuringCheck"; Filename: "{app}\TuringCheck.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\TuringCheck.exe"; Description: "{cm:LaunchProgram,TuringCheck}"; Flags: nowait postinstall skipifsilent
; An update asked from TuringCheck itself is silent: the program opens again when it is done.
; It opens with the rights of the user: with those of an administrator, Windows blocks files dropped from the Explorer.
Filename: "{app}\TuringCheck.exe"; Flags: nowait runasoriginaluser; Check: AskedToRelaunch

[CustomMessages]
english.DeleteData=Also delete your TuringCheck settings and the files attached to your notes?%n%n%1%n%nThe checklists stay in your projects.
french.DeleteData=Supprimer aussi vos paramètres TuringCheck et les fichiers joints à vos notes ?%n%n%1%n%nLes checklists restent dans vos projets.

[Code]
{ Closes the programs started from the installation folder: politely first, so that the note being written is saved.
  Copies of TuringCheck in other folders are left alone. }
procedure CloseOwnPrograms;
var
  Folder, Script: String;
  Code: Integer;
begin
  Folder := AddBackslash(ExpandConstant('{app}'));
  StringChangeEx(Folder, #39, #39#39, True);
  Script := '$d=''' + Folder + ''';' +
    'function Own{Get-Process TuringCheck,turingcheck-mcp -ErrorAction SilentlyContinue|Where-Object{$_.Path -and $_.Path.StartsWith($d,[StringComparison]::OrdinalIgnoreCase)}};' +
    'Own|ForEach-Object{[void]$_.CloseMainWindow()};' +
    'for($i=0;$i -lt 20 -and (Own|Where-Object{$_.Name -eq ''TuringCheck''});$i++){Start-Sleep -Milliseconds 200};' +
    'Own|Stop-Process -Force -ErrorAction SilentlyContinue;Start-Sleep -Milliseconds 500';
  Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "' + Script + '"', '', SW_HIDE, ewWaitUntilTerminated, Code);
end;

{ True when TuringCheck itself started this installer (/RELAUNCH=1). }
function AskedToRelaunch: Boolean;
begin
  Result := WizardSilent and (ExpandConstant('{param:RELAUNCH|0}') = '1');
end;

{ An update replaces the programs: they must not be running. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  CloseOwnPrograms;
  Result := '';
end;

{ Closes the programs before their files are deleted, then offers to delete the data (kept in a silent uninstall). }
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Data: String;
begin
  if CurUninstallStep = usUninstall then
    CloseOwnPrograms;
  if CurUninstallStep = usPostUninstall then
  begin
    Data := ExpandConstant('{userappdata}\TuringCheck');
    if DirExists(Data) and not UninstallSilent then
      if MsgBox(FmtMessage(CustomMessage('DeleteData'), [Data]), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
        DelTree(Data, True, True, True);
  end;
end;
