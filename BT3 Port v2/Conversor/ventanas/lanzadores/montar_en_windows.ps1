# Monta el APK en Windows y, con -Probar, lo prueba en un emulador. Lo lanza "Montar en Windows.bat".
# Todo va a una carpeta de herramientas; no toca el PATH ni pide administrador. Las licencias del SDK las acepta quien lo ejecuta.
param([string]$Herramientas = "$env:USERPROFILE\src\bt3-apps", [switch]$Probar)
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = 'Tls12'
$ProgressPreference = 'SilentlyContinue'
$apps = $PSScriptRoot
$sdk = "$Herramientas\android-sdk"
$salida = "$(Split-Path $apps)\salida"

function Find-Java {
    foreach ($d in @(Get-ChildItem "$Herramientas\jdk" -Directory -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName }) + @("$Herramientas\jdk", $env:JAVA_HOME)) {
        if ($d -and (Test-Path "$d\bin\javac.exe")) { return $d }
    }
}
function Find-Python {
    if (Test-Path "$Herramientas\py313\python\python.exe") { return "$Herramientas\py313\python\python.exe" }
    $c = Get-Command python.exe -ErrorAction SilentlyContinue | Where-Object { $_.Source -notmatch 'WindowsApps' } | Select-Object -First 1
    if ($c) { return $c.Source }
}
function Test-Salida([string]$que) { if ($LASTEXITCODE -ne 0) { throw "Ha fallado: $que" } }

$java = Find-Java
if (-not $java) { throw "Falta un JDK 17. Extrae el zip de https://adoptium.net/temurin/releases/?version=17 en $Herramientas\jdk" }
$python = Find-Python
if (-not $python) { throw "Falta Python 3.12 o posterior: https://www.python.org/downloads" }
$env:JAVA_HOME = $java

$gestor = "$sdk\cmdline-tools\latest\bin\sdkmanager.bat"
if (-not (Test-Path $gestor)) {
    Write-Host "Hace falta el SDK de Android, de Google. Sus condiciones: https://developer.android.com/studio/terms"
    if ((Read-Host "Si las has leido y las aceptas, escribe ACEPTO para descargarlo") -cne 'ACEPTO') { Write-Host 'No se ha descargado nada.'; exit 1 }
    New-Item -ItemType Directory -Force "$sdk\cmdline-tools" | Out-Null
    $zip = "$Herramientas\commandlinetools-win-17093898_latest.zip"
    Invoke-WebRequest -UseBasicParsing 'https://dl.google.com/android/repository/commandlinetools-win-17093898_latest.zip' -OutFile $zip
    if ((Get-FileHash $zip -Algorithm SHA1).Hash -ne '967ec3b35648fec8bb5720e2745b04073767a1ce') { Remove-Item $zip; throw 'La descarga de Google no tiene la suma esperada.' }
    Expand-Archive $zip "$sdk\cmdline-tools" -Force
    Rename-Item "$sdk\cmdline-tools\cmdline-tools" latest
    Remove-Item $zip
}
Write-Host "Ahora Google ensena sus licencias. Aceptalas o no, una a una, con y / n:"
& $gestor "--sdk_root=$sdk" --licenses
Test-Salida 'las licencias'
$piezas = @('platform-tools', 'platforms;android-34', 'build-tools;35.0.0', 'ndk;27.3.13750724')
if ($Probar) { $piezas += @('emulator', 'system-images;android-34;default;x86_64') }
# entre comillas: sdkmanager.bat parte los nombres por el punto y coma, y lo que no encuentra no lo da como error
& $gestor "--sdk_root=$sdk" ($piezas | ForEach-Object { '"' + $_ + '"' })
Test-Salida 'la descarga del SDK'
foreach ($p in $piezas) { if (-not (Test-Path "$sdk\$($p -replace ';', '\')")) { throw "No se ha descargado: $p" } }

$abis = @('arm64-v8a'); if ($Probar) { $abis += 'x86_64' }
foreach ($abi in $abis) {
    & $python -B "$apps\android\montar_apk.py" --abi $abi --sdk $sdk --java $java --clave "$Herramientas\depuracion.keystore" --obra "$Herramientas\obra" --salida $salida
    Test-Salida "montar el APK de $abi"
}
if ($Probar) {
    $env:ANDROID_HOME = $sdk
    $env:ANDROID_AVD_HOME = "$Herramientas\avd"
    New-Item -ItemType Directory -Force $env:ANDROID_AVD_HOME | Out-Null
    & $python -B "$apps\android\probar_emulador.py" "$salida\BT3 PSP Converter - emulador x86_64.apk" --sdk $sdk --fotos "$salida\prueba"
    Test-Salida 'la prueba en el emulador'
}
Write-Host "Hecho: $salida\BT3 PSP Converter - Android (experimental).apk"
