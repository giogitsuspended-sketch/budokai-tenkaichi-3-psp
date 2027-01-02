# Compila el actualizador con el compilador que trae Windows (.NET Framework 4).   powershell -ExecutionPolicy Bypass -File compilar.ps1 [salida.exe]
param([string]$Salida = (Join-Path $PSScriptRoot 'BT3 PSP Updater.exe'))
$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$icono = Join-Path $PSScriptRoot '..\MenuPSP\Logic\conversor\conversor.ico'
$idiomas = Get-ChildItem (Join-Path $PSScriptRoot 'idiomas') -Filter *.txt | ForEach-Object { "/resource:$($_.FullName),$($_.Name)" }
& $csc /nologo /target:winexe /platform:anycpu /optimize+ /warn:4 /codepage:65001 "/win32icon:$icono" "/out:$Salida" /r:System.dll /r:System.Core.dll /r:System.Drawing.dll /r:System.Windows.Forms.dll /r:System.Web.Extensions.dll /r:System.IO.Compression.dll $idiomas (Join-Path $PSScriptRoot 'actualizador.cs')
exit $LASTEXITCODE
