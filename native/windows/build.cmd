@echo off
setlocal
cd /d "%~dp0..\.."
if defined VSCMD_VER goto :compiler
for /f "usebackq tokens=*" %%i in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VS=%%i"
if not defined VS exit /b 1
call "%VS%\Common7\Tools\VsDevCmd.bat" -arch=x64 -host_arch=x64 || exit /b 1
:compiler
if /i not "%VSCMD_ARG_TGT_ARCH%" == "x64" exit /b 1
set "RUSTFLAGS=-Ctarget-feature=+crt-static"
set "TRIPLE=x86_64-pc-windows-msvc"
set "BUILD=target\windows"
if not exist "%BUILD%" mkdir "%BUILD%"
if not exist dist mkdir dist
cargo build --locked --offline --release --workspace --target %TRIPLE% || exit /b 1
python tools\notices.py || exit /b 1
set "CFLAGS=/nologo /std:c++17 /utf-8 /EHsc /W4 /O2 /MT /guard:cf /DUNICODE /D_UNICODE /D_WIN32_WINNT=0x0A00 /Inative\include /Fo%BUILD%\\"
set "LIBS=ole32.lib oleaut32.lib user32.lib gdi32.lib advapi32.lib uuid.lib kernel32.lib bcrypt.lib ntdll.lib userenv.lib ws2_32.lib ncrypt.lib dbghelp.lib shell32.lib secur32.lib synchronization.lib"
set "RUST=target\%TRIPLE%\release\uchitsugi_native.lib"
powershell -NoProfile -File native\windows\icon.ps1 || exit /b 1
rc /nologo /fo%BUILD%\resources.res native\windows\resources.rc || exit /b 1
cl %CFLAGS% /Zs native\windows\check.cpp || exit /b 1
cl %CFLAGS% /LD native\windows\service.cpp native\windows\registration.cpp %BUILD%\resources.res %RUST% %LIBS% /link /guard:cf /DEF:native\windows\uchitsugi.def /OUT:%BUILD%\Uchitsugi.dll || exit /b 1
cl %CFLAGS% tests\native.cpp %RUST% %LIBS% /link /OUT:%BUILD%\bridge.exe || exit /b 1
%BUILD%\bridge.exe || exit /b 1
cl %CFLAGS% native\windows\settings.cpp %LIBS% /link /SUBSYSTEM:WINDOWS /OUT:%BUILD%\Settings.exe || exit /b 1
cl %CFLAGS% native\windows\smoke.cpp %LIBS% /link /OUT:%BUILD%\smoke.exe || exit /b 1
if "%RUNNER_ENVIRONMENT%"=="github-hosted" (
    call tests\windows\build.cmd || exit /b 1
)
set "ISCC=%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
if not exist "%ISCC%" set "ISCC=ISCC.exe"
"%ISCC%" native\windows\setup.iss || exit /b 1
powershell -NoProfile -Command "$f = Get-Item dist\Uchitsugi-Setup-x64.exe; ((Get-FileHash $f).Hash.ToLower() + '  ' + $f.Name) | Set-Content ($f.FullName + '.sha256') -Encoding ascii" || exit /b 1
