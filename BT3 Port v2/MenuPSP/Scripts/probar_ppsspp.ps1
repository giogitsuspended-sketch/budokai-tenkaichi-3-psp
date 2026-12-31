# Lanza BT3Assets\psp\EBOOT.PBP en la copia de PPSSPP del proyecto (BT3Assets\herramientas\ppsspp), envía pulsaciones, guarda
# capturas de la ventana en BT3Assets\capturas\ y la cierra. Al final escribe registro.txt, si es de esa ejecución.
#
# -Teclas: fichas separadas por espacios (configuración de teclas por defecto de PPSSPP):
#   {UP} {DOWN} {LEFT} {RIGHT} = cruceta   z = X   x = O   a = []   s = /\   q = L   w = R   v = SELECT   {SPACE} = START
#   i j k l = stick analógico (arriba, izquierda, abajo, derecha)
#   tecla        pulsar 120 ms
#   tecla:ms     mantener la tecla ms milisegundos
#   a+b:ms       mantener varias a la vez
#   tecla:ms!    mantener y capturar mientras se mantiene (al final del tiempo)
#   foto         capturar en ese momento
#   espera:ms    esperar
# Las capturas se llaman <Salida sin .png>_1.png, _2.png...; además se guarda <Salida> al terminar.
#
# La ventana se pone arriba a la derecha, con la imagen a 480 x 272, como la pantalla de la PSP (lo pidió el dueño).
# Las teclas van a la ventana que esté delante: si no es la de PPSSPP, se para sin enviarlas.
# -Audio: PPSSPP guarda lo que suena en memstick\PSP\AUDIO\, dentro de su carpeta.
# -Software: con el dibujo por software de PPSSPP, el que más se parece a la consola. Va más lento que a 60.
# -Programa: la carpeta de otro EBOOT, desde MenuPSP: Logic\salida\guardado-prueba, por ejemplo. De las pruebas enseña resultado.txt.
# Basado en RemakePSPAlpha\Logic\herramientas\probar_ppsspp.ps1.
param([double]$Segundos = 9, [string]$Teclas = "", [string]$Salida = "captura.png", [switch]$Software, [switch]$Audio,
      [string]$Programa = "BT3Assets\psp")
$ErrorActionPreference = "Stop"
$raiz = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$carpeta = Join-Path $raiz "BT3Assets\herramientas\ppsspp"
$ppsspp = Join-Path $carpeta "PPSSPPWindows64.exe"
$eboot = Join-Path $raiz "$Programa\EBOOT.PBP"
$registro = Join-Path $raiz "$Programa\registro.txt"
if ($Programa -like "*prueba*") { $registro = Join-Path $raiz "$Programa\resultado.txt" }
$capturas = Join-Path $raiz "BT3Assets\capturas"
foreach ($f in $ppsspp, $eboot) { if (-not (Test-Path $f)) { throw "No existe $f" } }
New-Item -ItemType Directory -Force $capturas | Out-Null
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public class W { [StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Ri, B; }
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
 [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out R r);
 [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int a, bool pintar);
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
 [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
 [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra); }
"@
[W]::SetProcessDPIAware() | Out-Null

$vk = @{ "{UP}" = 0x26; "{DOWN}" = 0x28; "{LEFT}" = 0x25; "{RIGHT}" = 0x27; "{SPACE}" = 0x20;
         "z" = 0x5A; "x" = 0x58; "a" = 0x41; "s" = 0x53; "q" = 0x51; "w" = 0x57; "v" = 0x56; "i" = 0x49; "j" = 0x4A; "k" = 0x4B; "l" = 0x4C }
$script:n = 0
$base = [IO.Path]::GetFileNameWithoutExtension($Salida)

function Capturar([string]$nombre) {
  $r = New-Object W+R; [W]::GetWindowRect($h, [ref]$r) | Out-Null
  $bmp = New-Object System.Drawing.Bitmap ($r.Ri - $r.L), ($r.B - $r.T)
  $g = [System.Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc(); [W]::PrintWindow($h, $dc, 2) | Out-Null; $g.ReleaseHdc($dc)
  $out = Join-Path $capturas $nombre; $bmp.Save($out); $g.Dispose(); $bmp.Dispose()
  "captura -> $out"
}
function CapturarNumerada { $script:n++; Capturar ("{0}_{1}.png" -f $base, $script:n) }
function Tecla([byte]$c, [bool]$abajo) {
  $ext = if ($c -ge 0x25 -and $c -le 0x28) { 1 } else { 0 }
  [W]::keybd_event($c, 0, $(if ($abajo) { $ext } else { $ext -bor 2 }), [UIntPtr]::Zero)
}
function Delante {
  for ($i = 0; $i -lt 10; $i++) {
    if ([W]::GetForegroundWindow() -eq $h) { return }
    [W]::SetForegroundWindow($h) | Out-Null; Start-Sleep -Milliseconds 100
  }
  throw "La ventana de PPSSPP no está delante: no se envían teclas"
}

# PPSSPP reescribe su configuración: se deja como estaba
$sistema = Join-Path $carpeta "memstick\PSP\SYSTEM"
$ini = Join-Path $sistema "ppsspp.ini"
New-Item -ItemType Directory -Force $sistema | Out-Null
$antes = if (Test-Path $ini) { [IO.File]::ReadAllBytes($ini) } else { $null }
[IO.File]::WriteAllText($ini, "[Graphics]`r`nSoftwareRenderer = $([bool]$Software)`r`nInternalResolution = 1`r`n[General]`r`nDumpAudio = $([bool]$Audio)`r`n")

# La imagen a 480 x 272: se mide lo que ocupan el marco y el menú, y se suma. La esquina, la del área de trabajo de la pantalla principal
function Colocar {
  Add-Type -AssemblyName System.Windows.Forms
  $area = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
  for ($i = 0; $i -lt 3; $i++) {        # el menú puede pasar a dos filas al estrechar la ventana
    $v = New-Object W+R; $c = New-Object W+R
    [W]::GetWindowRect($h, [ref]$v) | Out-Null; [W]::GetClientRect($h, [ref]$c) | Out-Null
    $w = 480 + ($v.Ri - $v.L) - $c.Ri; $a = 272 + ($v.B - $v.T) - $c.B
    [W]::MoveWindow($h, $area.Right - $w, $area.Top, $w, $a, $true) | Out-Null
    Start-Sleep -Milliseconds 100
  }
}

$inicio = Get-Date
$p = Start-Process $ppsspp -ArgumentList "`"$eboot`"" -PassThru
try {
  $h = [IntPtr]::Zero
  while ($h -eq [IntPtr]::Zero -and ((Get-Date) - $inicio).TotalSeconds -lt 15) { Start-Sleep -Milliseconds 50; $p.Refresh(); $h = $p.MainWindowHandle }
  if ($h -eq [IntPtr]::Zero) { throw "PPSSPP no ha abierto su ventana" }
  Colocar
  $resto = $Segundos * 1000 - ((Get-Date) - $inicio).TotalMilliseconds
  if ($resto -gt 0) { Start-Sleep -Milliseconds ([int]$resto) }
  foreach ($f in $Teclas.Split(" ", [StringSplitOptions]::RemoveEmptyEntries)) {
    if ($p.HasExited) { throw "PPSSPP se ha cerrado" }
    if ($f -eq "foto") { CapturarNumerada; continue }
    if ($f.StartsWith("espera:")) { Start-Sleep -Milliseconds ([int]$f.Substring(7)); continue }
    $foto = $f.EndsWith("!"); $partes = $f.TrimEnd("!").Split(":")
    $ms = if ($partes.Length -gt 1) { [int]$partes[1] } else { 120 }
    $nombres = $partes[0].Split("+")
    foreach ($t in $nombres) { if (-not $vk.ContainsKey($t)) { throw "Ficha desconocida: $f" } }
    Delante
    try {
      foreach ($t in $nombres) { Tecla $vk[$t] $true }
      Start-Sleep -Milliseconds $ms
      if ($foto) { CapturarNumerada }
    } finally { foreach ($t in $nombres) { Tecla $vk[$t] $false } }
    Start-Sleep -Milliseconds 250
  }
  Capturar $Salida
} finally {
  if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force; $p.WaitForExit() }
  if ($antes) { [IO.File]::WriteAllBytes($ini, $antes) } else { Remove-Item $ini -ErrorAction SilentlyContinue }
}
if ((Test-Path $registro) -and (Get-Item $registro).LastWriteTime -ge $inicio) { "--- $(Split-Path -Leaf $registro)"; Get-Content $registro }
else { "Esta ejecución no ha escrito registro.txt" }
