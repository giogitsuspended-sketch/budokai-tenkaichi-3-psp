# Lanza BT3Assets\psp\EBOOT.PBP en PPSSPP, envía pulsaciones, guarda capturas de la ventana en BT3Assets\capturas\
# y cierra. PPSSPP: $env:PPSSPP o <carpeta padre del proyecto>\ppsspp_win\PPSSPPWindows64.exe.
#
# -Teclas: fichas separadas por espacios (configuración de teclas por defecto de PPSSPP):
#   {UP} {DOWN} {LEFT} {RIGHT} = cruceta   z = X   x = O   a = []   s = /\   q = L   w = R   v = SELECT   {SPACE} = START
#   i j k l = stick analógico (arriba, izquierda, abajo, derecha)
#   tecla        pulsar 120 ms
#   tecla:ms     mantener la tecla ms milisegundos
#   a+b:ms       mantener varias a la vez (p. ej. i+z:1500 = stick arriba + dash)
#   tecla:ms!    mantener y capturar mientras se mantiene (al final del tiempo)
#   foto         capturar en ese momento
#   espera:ms    esperar
# Las capturas se llaman <Salida sin .png>_1.png, _2.png...; además se guarda <Salida> al terminar.
#
# -Prueba <nombre>: arranca directamente la prueba rápida <nombre> de BT3Assets\psp\pruebas.txt (Logic/src/interfaz/
#   pruebas.rs): escribe BT3Assets\psp\auto.txt con el nombre y lo borra al cerrar PPSSPP. Las -Teclas empiezan ya
#   dentro del combate (después de -Segundos). Después de las -Teclas espera la señal de fin de los ataques
#   (BT3Assets\psp\fin_prueba.txt, la escribe el juego cuando el combate queda quieto 1 s tras un ataque del P1) como
#   mucho -Maximo segundos desde el arranque (0 = no esperar), captura <Salida> y cierra PPSSPP.
param([int]$Segundos = 9, [string]$Teclas = "", [string]$Salida = "captura.png", [string]$Prueba = "", [int]$Maximo = 90)
$raiz = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path))
$ppsspp = if ($env:PPSSPP) { $env:PPSSPP } else { Join-Path (Split-Path -Parent $raiz) "ppsspp_win\PPSSPPWindows64.exe" }
$eboot = Join-Path $raiz "BT3Assets\psp\EBOOT.PBP"
$auto = Join-Path $raiz "BT3Assets\psp\auto.txt"
$fin = Join-Path $raiz "BT3Assets\psp\fin_prueba.txt"
if (Test-Path $fin) { Remove-Item $fin }
$inicio = Get-Date
if ($Prueba) { [IO.File]::WriteAllText($auto, $Prueba) }
$capturas = Join-Path $raiz "BT3Assets\capturas"
New-Item -ItemType Directory -Force $capturas | Out-Null
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public class W { [StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Ri, B; }
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
 [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
 [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra); }
"@
[W]::SetProcessDPIAware() | Out-Null
$p = Start-Process $ppsspp -ArgumentList "`"$eboot`"" -PassThru
# con -Prueba y sin -Teclas no hace falta esperar -Segundos: se espera directamente la señal de fin (más abajo)
if (-not ($Prueba -and -not $Teclas -and $Maximo -gt 0)) { Start-Sleep -Seconds $Segundos }
else { while (-not (Test-Path $fin) -and ((Get-Date) - $inicio).TotalSeconds -lt $Maximo) { Start-Sleep -Milliseconds 250 } }
$p.Refresh(); $h = $p.MainWindowHandle
[W]::SetForegroundWindow($h) | Out-Null; Start-Sleep -Milliseconds 500
$base = [IO.Path]::GetFileNameWithoutExtension($Salida)
$n = 0
function Capturar([string]$nombre) {
  $r = New-Object W+R; [W]::GetWindowRect($h, [ref]$r) | Out-Null
  $bmp = New-Object System.Drawing.Bitmap ($r.Ri - $r.L), ($r.B - $r.T)
  $g = [System.Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc(); [W]::PrintWindow($h, $dc, 2) | Out-Null; $g.ReleaseHdc($dc)
  $out = Join-Path $capturas $nombre; $bmp.Save($out); $g.Dispose(); $bmp.Dispose()
  "captura -> $out"
}
$vk = @{ "{UP}" = 0x26; "{DOWN}" = 0x28; "{LEFT}" = 0x25; "{RIGHT}" = 0x27; "{SPACE}" = 0x20;
         "z" = 0x5A; "x" = 0x58; "a" = 0x41; "s" = 0x53; "q" = 0x51; "w" = 0x57; "v" = 0x56; "i" = 0x49; "j" = 0x4A; "k" = 0x4B; "l" = 0x4C }
function Tecla([byte]$c, [bool]$abajo) {
  $ext = if ($c -ge 0x25 -and $c -le 0x28) { 1 } else { 0 }
  [W]::keybd_event($c, 0, $(if ($abajo) { $ext } else { $ext -bor 2 }), [UIntPtr]::Zero)
}
if ($Teclas) {
  foreach ($f in $Teclas.Split(" ", [StringSplitOptions]::RemoveEmptyEntries)) {
    [W]::SetForegroundWindow($h) | Out-Null
    if ($f -eq "foto") { $n++; Capturar ("{0}_{1}.png" -f $base, $n); continue }
    if ($f.StartsWith("espera:")) { Start-Sleep -Milliseconds ([int]$f.Substring(7)); continue }
    if ($f.StartsWith("doble:")) {
      # doble toque rápido (60 ms pulsada, 60 ms suelta, 60 ms pulsada)
      $c = [byte]$vk[$f.Substring(6)]
      Tecla $c $true; Start-Sleep -Milliseconds 60; Tecla $c $false; Start-Sleep -Milliseconds 60
      Tecla $c $true; Start-Sleep -Milliseconds 60; Tecla $c $false; Start-Sleep -Milliseconds 250
      continue
    }
    $foto = $f.EndsWith("!"); $f = $f.TrimEnd("!")
    $partes = $f.Split(":"); $ms = if ($partes.Length -gt 1) { [int]$partes[1] } else { 120 }
    $codigos = $partes[0].Split("+") | ForEach-Object { [byte]$vk[$_] }
    foreach ($c in $codigos) { Tecla $c $true }
    Start-Sleep -Milliseconds $ms
    if ($foto) { $n++; Capturar ("{0}_{1}.png" -f $base, $n) }
    foreach ($c in $codigos) { Tecla $c $false }
    Start-Sleep -Milliseconds 250
  }
  Start-Sleep -Seconds 1
}
if ($Prueba -and $Maximo -gt 0) {
  while (-not (Test-Path $fin) -and ((Get-Date) - $inicio).TotalSeconds -lt $Maximo) { Start-Sleep -Milliseconds 250 }
  if (Test-Path $fin) { "señal de fin: " + (Get-Content $fin -Raw).Trim() + (" ({0:n1} s)" -f ((Get-Date) - $inicio).TotalSeconds) }
  else { "sin señal de fin en $Maximo s" }
}
Capturar $Salida
Stop-Process -Id $p.Id -Force
if ($Prueba -and (Test-Path $auto)) { Remove-Item $auto }
if ($Prueba -and (Test-Path $fin)) { Remove-Item $fin }

