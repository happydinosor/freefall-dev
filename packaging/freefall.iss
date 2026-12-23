[Setup]
AppId=FreefallWindowsAgent
AppName=Freefall
AppVersion={#AppVersion}
VersionInfoVersion={#AppVersion}.0
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
DefaultDirName={localappdata}\Programs\Freefall
DisableProgramGroupPage=yes
OutputDir=..\out
OutputBaseFilename=Freefall-{#AppVersion}-Setup-x64
Compression=lzma2/fast
SolidCompression=yes
WizardStyle=modern
CloseApplications=no
RestartApplications=no
UninstallDisplayIcon={app}\Freefall.exe
UsePreviousTasks=no

[Tasks]
Name: desktopicon; Description: "Create a desktop shortcut"; Flags: unchecked
Name: autostart; Description: "Open Freefall visibly at sign in"; Flags: unchecked

[Files]
Source: "..\bundle\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{userprograms}\Freefall"; Filename: "{app}\Freefall.exe"
Name: "{userdesktop}\Freefall"; Filename: "{app}\Freefall.exe"; Tasks: desktopicon
Name: "{userstartup}\Freefall"; Filename: "{app}\Freefall.exe"; Tasks: autostart

[InstallDelete]
Type: files; Name: "{userstartup}\Freefall.lnk"; Tasks: not autostart; Check: IsUpgrade
Type: files; Name: "{userdesktop}\Freefall.lnk"; Tasks: not desktopicon; Check: IsUpgrade

[Code]
function IsUpgrade: Boolean;
begin
  Result := FileExists(ExpandConstant('{app}\build-manifest.json'));
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  if FileExists(ExpandConstant('{app}\Freefall.exe')) and not IsUpgrade then
    Result := 'Choose an empty directory. Portable and unrelated installations cannot be overwritten.';
end;
