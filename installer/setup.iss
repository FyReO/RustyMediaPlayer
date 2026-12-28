; Inno Setup script. Built by .github/workflows/release.yml
#define Exe "RustyMediaPlayer.exe"
#ifndef Version
  #define Version "0.1.0"
#endif

[Setup]
AppId={{7E4B1C52-93A7-4F0E-B8D1-5A6C2E9F4D31}
AppName=RustyMediaPlayer
AppVersion={#Version}
DefaultDirName={localappdata}\Programs\RustyMediaPlayer
PrivilegesRequired=lowest
DisableProgramGroupPage=yes
DisableWelcomePage=no
LicenseFile=..\LICENSE
SetupIconFile=..\icon.ico
UninstallDisplayIcon={app}\{#Exe}
WizardStyle=modern
WizardImageFile=wizard.bmp
WizardSmallImageFile=wizard-small.bmp
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
ChangesAssociations=yes
Compression=lzma2
SolidCompression=yes
OutputDir=..\dist
OutputBaseFilename=RustyMediaPlayer-Setup

[Tasks]
Name: "openwith"; Description: "Add RustyMediaPlayer to ""Open with"" and Default apps"; GroupDescription: "Video files:"
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Shortcuts:"; Flags: unchecked

[Files]
Source: "..\target\release\{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\libmpv-2.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\RustyMediaPlayer"; Filename: "{app}\{#Exe}"
Name: "{autodesktop}\RustyMediaPlayer"; Filename: "{app}\{#Exe}"; Tasks: desktopicon

[Run]
Filename: "ms-settings:defaultapps?registeredAppUser=RustyMediaPlayer"; Description: "Choose RustyMediaPlayer as my default video player (opens Windows Settings)"; Flags: postinstall shellexec skipifsilent unchecked; Tasks: openwith
Filename: "{app}\{#Exe}"; Description: "Start RustyMediaPlayer"; Flags: postinstall nowait skipifsilent
Filename: "{app}\{#Exe}"; Flags: nowait; Check: Relaunch

[Code]
function Has(Flag: String): Boolean;
begin
  Result := Pos(Flag, Uppercase(GetCmdTail)) > 0;
end;

function Relaunch: Boolean;
begin
  Result := Has('/RELAUNCH');
end;

{ During a silent update, give the closing player a moment to exit. }
function InitializeSetup: Boolean;
var I: Integer;
begin
  Result := True;
  if not WizardSilent then exit;
  I := 0;
  while CheckForMutexes('RustyMediaPlayerRunning') and (I < 40) do
  begin
    Sleep(250);
    I := I + 1;
  end;
  if Has('/KEEPOPEN') and CheckForMutexes('RustyMediaPlayerRunning') then Result := False;
end;

[Registry]
Root: HKA; Subkey: "Software\Classes\RustyMediaPlayer.Video"; ValueType: string; ValueName: ""; ValueData: "Video"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\RustyMediaPlayer.Video\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#Exe},0"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\RustyMediaPlayer.Video\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#Exe}"" ""%1"""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\Applications\{#Exe}"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "RustyMediaPlayer"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\Applications\{#Exe}\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#Exe}"" ""%1"""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RustyMediaPlayer\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "RustyMediaPlayer"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RustyMediaPlayer\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "A small, fast video player with trim and crop"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "RustyMediaPlayer"; ValueData: "Software\RustyMediaPlayer\Capabilities"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\.mp4\OpenWithProgids"; ValueType: string; ValueName: "RustyMediaPlayer.Video"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\Applications\{#Exe}\SupportedTypes"; ValueType: string; ValueName: ".mp4"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RustyMediaPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mp4"; ValueData: "RustyMediaPlayer.Video"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\.mkv\OpenWithProgids"; ValueType: string; ValueName: "RustyMediaPlayer.Video"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\Applications\{#Exe}\SupportedTypes"; ValueType: string; ValueName: ".mkv"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RustyMediaPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mkv"; ValueData: "RustyMediaPlayer.Video"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\.avi\OpenWithProgids"; ValueType: string; ValueName: "RustyMediaPlayer.Video"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\Applications\{#Exe}\SupportedTypes"; ValueType: string; ValueName: ".avi"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RustyMediaPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".avi"; ValueData: "RustyMediaPlayer.Video"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\.mov\OpenWithProgids"; ValueType: string; ValueName: "RustyMediaPlayer.Video"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\Applications\{#Exe}\SupportedTypes"; ValueType: string; ValueName: ".mov"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RustyMediaPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mov"; ValueData: "RustyMediaPlayer.Video"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\.webm\OpenWithProgids"; ValueType: string; ValueName: "RustyMediaPlayer.Video"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\Applications\{#Exe}\SupportedTypes"; ValueType: string; ValueName: ".webm"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RustyMediaPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".webm"; ValueData: "RustyMediaPlayer.Video"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\.wmv\OpenWithProgids"; ValueType: string; ValueName: "RustyMediaPlayer.Video"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\Applications\{#Exe}\SupportedTypes"; ValueType: string; ValueName: ".wmv"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RustyMediaPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".wmv"; ValueData: "RustyMediaPlayer.Video"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\.flv\OpenWithProgids"; ValueType: string; ValueName: "RustyMediaPlayer.Video"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\Applications\{#Exe}\SupportedTypes"; ValueType: string; ValueName: ".flv"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RustyMediaPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".flv"; ValueData: "RustyMediaPlayer.Video"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\.m4v\OpenWithProgids"; ValueType: string; ValueName: "RustyMediaPlayer.Video"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\Applications\{#Exe}\SupportedTypes"; ValueType: string; ValueName: ".m4v"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RustyMediaPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".m4v"; ValueData: "RustyMediaPlayer.Video"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\.ts\OpenWithProgids"; ValueType: string; ValueName: "RustyMediaPlayer.Video"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\Applications\{#Exe}\SupportedTypes"; ValueType: string; ValueName: ".ts"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RustyMediaPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".ts"; ValueData: "RustyMediaPlayer.Video"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\.mpg\OpenWithProgids"; ValueType: string; ValueName: "RustyMediaPlayer.Video"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\Applications\{#Exe}\SupportedTypes"; ValueType: string; ValueName: ".mpg"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RustyMediaPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mpg"; ValueData: "RustyMediaPlayer.Video"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\.mpeg\OpenWithProgids"; ValueType: string; ValueName: "RustyMediaPlayer.Video"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\Classes\Applications\{#Exe}\SupportedTypes"; ValueType: string; ValueName: ".mpeg"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
Root: HKA; Subkey: "Software\RustyMediaPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mpeg"; ValueData: "RustyMediaPlayer.Video"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: openwith
