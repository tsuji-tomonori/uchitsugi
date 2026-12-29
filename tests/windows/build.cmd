@echo off
setlocal
rem Called from native\windows\build.cmd in an x64 Visual Studio prompt.
set "FX=%WINDIR%\Microsoft.NET\Framework64\v4.0.30319"
set "REF=%ProgramFiles(x86)%\Reference Assemblies\Microsoft\Framework\.NETFramework\v4.8"
cl %CFLAGS% /LD tests\windows\profile.cpp %LIBS% /link /OUT:%BUILD%\ProfileTest.dll || exit /b 1
"%FX%\csc.exe" /nologo /optimize+ /platform:x64 /codepage:65001 /out:%BUILD%\Editor.exe ^
 /reference:"%REF%\PresentationCore.dll" /reference:"%REF%\PresentationFramework.dll" ^
 /reference:"%REF%\WindowsBase.dll" /reference:"%REF%\System.Xaml.dll" tests\windows\Editor.cs
exit /b %errorlevel%
