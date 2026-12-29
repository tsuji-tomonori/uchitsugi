#define UchiImage Copy(GetSHA256OfFile(AddBackslash(SourcePath) + "..\..\target\windows\Uchitsugi.dll"), 1, 16)
[Setup]
AppId={{89ad8059-7066-43cb-8eb9-0e9036c5b73f}
AppName=打継 (Uchitsugi IME)
AppVersion=0.2.0
AppPublisher=Uchitsugi
AppSupportURL=https://github.com/tsuji-tomonori/uchitsugi
DefaultDirName={autopf}\Uchitsugi
DisableDirPage=yes
UsePreviousAppDir=no
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
MinVersion=10.0
OutputDir=..\..\dist
OutputBaseFilename=Uchitsugi-Setup-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=no
RestartApplications=no
UninstallDisplayName=打継 (Uchitsugi IME)
InfoAfterFile=windows.txt

[Languages]
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Files]
Source: "..\..\target\windows\Settings.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\target\windows\Uchitsugi.dll"; DestDir: "{app}\versions\{#UchiImage}"; Flags: regserver 64bit uninsrestartdelete
Source: "..\..\target\x86_64-pc-windows-msvc\release\uchitsugi.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\tools\try.html"; DestDir: "{app}"; Flags: ignoreversion
Source: "windows.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\target\notices\THIRD-PARTY.txt"; DestDir: "{app}\NOTICES"; Flags: ignoreversion
Source: "..\..\target\notices\Mozc-LICENSE.txt"; DestDir: "{app}\NOTICES"; Flags: ignoreversion
Source: "..\..\target\notices\dependencies.json"; DestDir: "{app}\NOTICES"; Flags: ignoreversion
Source: "..\..\target\notices\uchitsugi.cdx.json"; DestDir: "{app}\NOTICES"; Flags: ignoreversion
Source: "..\..\target\notices\COPYRIGHT-library.html"; DestDir: "{app}\NOTICES"; Flags: ignoreversion skipifsourcedoesntexist

[Run]
Filename: "{app}\Settings.exe"; Parameters: "--enable-quiet"; Flags: runasoriginaluser waituntilterminated skipifsilent

[UninstallRun]
Filename: "{app}\Settings.exe"; Parameters: "--disable-quiet"; Flags: waituntilterminated; RunOnceId: "DisableUchitsugi"

[Icons]
Name: "{commonprograms}\Uchitsugi\打継の登録状態"; Filename: "{app}\Settings.exe"; Parameters: "--status"
Name: "{commonprograms}\Uchitsugi\打継の動作確認"; Filename: "{app}\try.html"
Name: "{commonprograms}\Uchitsugi\打継を有効にする"; Filename: "{app}\Settings.exe"; Parameters: "--enable"
Name: "{commonprograms}\Uchitsugi\打継を無効にする"; Filename: "{app}\Settings.exe"; Parameters: "--disable"
Name: "{commonprograms}\Uchitsugi\Uchitsugi IME"; Filename: "{app}\windows.txt"
Name: "{commonprograms}\Uchitsugi\Uninstall Uchitsugi IME"; Filename: "{uninstallexe}"
