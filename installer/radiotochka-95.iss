[Setup]
AppId={{8F9D4A12-1995-4C98-9026-RADIOTOCHKA95}
AppName=Радіо-Точка 95 — Суспільне Радіо
AppVersion=1.3.1
AppPublisher=Suspilne Retro 90s
DefaultDirName={autopf}\Radiotochka95
DefaultGroupName=Радіо-Точка 95
AllowNoIcons=yes
OutputDir=..\dist
OutputBaseFilename=Radiotochka95-Setup
SetupIconFile=..\assets\radiotochka.ico
UninstallDisplayIcon={app}\radiotochka-95.exe
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=classic
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest

[Languages]
Name: "ukrainian"; MessagesFile: "compiler:Languages\Ukrainian.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\release\radiotochka-95.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\radiotochka.ico"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "..\assets\logo.png"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "..\assets\geocities\*.gif"; DestDir: "{app}\assets\geocities"; Flags: ignoreversion

[Icons]
Name: "{group}\Радіо-Точка 95 — Суспільне Радіо"; Filename: "{app}\radiotochka-95.exe"; IconFilename: "{app}\assets\radiotochka.ico"
Name: "{group}\Видалити Радіо-Точка 95"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Радіо-Точка 95"; Filename: "{app}\radiotochka-95.exe"; IconFilename: "{app}\assets\radiotochka.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\radiotochka-95.exe"; Description: "{cm:LaunchProgram,Радіо-Точка 95}"; Flags: nowait postinstall skipifsilent

[Code]
procedure CurStepChanged(CurStep: TSetupStep);
var
  LangCode: String;
begin
  if CurStep = ssPostInstall then
  begin
    if ActiveLanguage = 'russian' then
      LangCode := 'ru'
    else
      LangCode := 'uk';
    SaveStringToFile(ExpandConstant('{app}\lang.txt'), LangCode, False);
  end;
end;
