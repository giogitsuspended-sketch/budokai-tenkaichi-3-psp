@echo off
rem Compila BT3Extractor.exe con el compilador de C# de .NET Framework 4 (viene con Windows; no hay que instalar nada).
cd /d "%~dp0"
"%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /optimize+ /target:exe /platform:x64 /out:BT3Extractor.exe /r:System.Windows.Forms.dll BT3Extractor.cs
if errorlevel 1 exit /b 1
echo BT3Extractor.exe compilado.
