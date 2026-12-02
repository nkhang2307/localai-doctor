#ifndef AppVersion
  #error AppVersion is required
#endif
#ifndef SourcePath
  #error SourcePath is required
#endif
#ifndef OutputPath
  #error OutputPath is required
#endif
#ifndef AppArch
  #error AppArch is required
#endif
[Setup]
AppId=LocalAI.Doctor
AppName=LocalAI Doctor
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\LocalAI Doctor
DefaultGroupName=LocalAI Doctor
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
UninstallDisplayIcon={app}\localai-doctor.ico
SetupIconFile=localai-doctor.ico
OutputDir={#OutputPath}
OutputBaseFilename=localai-doctor-windows-{#AppArch}-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
#if AppArch == "arm64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif
[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked
[Files]
Source: "{#SourcePath}\localai-doctor-gui.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourcePath}\localai-doctor.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourcePath}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "localai-doctor.ico"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{group}\LocalAI Doctor"; Filename: "{app}\localai-doctor-gui.exe"; IconFilename: "{app}\localai-doctor.ico"
Name: "{userdesktop}\LocalAI Doctor"; Filename: "{app}\localai-doctor-gui.exe"; IconFilename: "{app}\localai-doctor.ico"; Tasks: desktopicon
[Run]
Filename: "{app}\localai-doctor-gui.exe"; Description: "Launch LocalAI Doctor"; Flags: nowait postinstall skipifsilent
