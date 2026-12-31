# Lanza el juego original (PS2) en PCSX2, envía pulsaciones, guarda capturas de la ventana en BT3Assets\capturas\ y
# cierra. Sirve para sacar referencias del original y compararlas con el port (probar_ppsspp.ps1).
# PCSX2: $env:PCSX2 o C:\Program Files\PCSX2\pcsx2-qt.exe. ISO: -Iso (por omisión D:\Games\PS2\DBZ3_SLUS_21678.ISO).
#
# Teclas del mando 1 en PCSX2 (Documents\PCSX2\inis\PCSX2.ini, [Pad1]):
#   z = X   x = O   c = []   v = /\   q = L1   e = R1   g = L2   t = R2   r = R3   w a s d = stick izquierdo
#   {UP} {DOWN} {LEFT} {RIGHT} = cruceta   {ENTER} = START   {BACK} = SELECT
#   atajos: {SPACE} = pausa   {F11} = avanzar un cuadro (con la pausa)   {TAB} = turbo
#           {F1} = guardar estado en la ranura actual   {F2} = ranura siguiente   {F3} = cargar estado
# -Teclas: fichas separadas por espacios, como probar_ppsspp.ps1:
#   tecla | tecla:ms | a+b:ms | tecla:ms! (captura mientras se mantiene) | foto | espera:ms
#   avance:N        con el juego en pausa, N cuadros adelante ({F11} N veces)
#   fotos:N:C       N capturas, avanzando C cuadros antes de cada una (con el juego en pausa)
#   combo:a+b:c     mantiene a+b, a los 150 ms toca c (120 ms) y suelta a+b 150 ms después (p. ej. combo:t+w:v =
#                   R2 + arriba + triángulo: el juego quiere R2 ya pulsado cuando llega el triángulo); combo:a+b:c:ms
#                   espera ms (en lugar de 150) antes del toque
# -Estado: archivo .p2s para empezar desde un estado guardado (si no, arranca el disco).
# Las capturas se llaman <Salida sin .png>_1.png, _2.png...; además se guarda <Salida> al terminar.
param([int]$Segundos = 20, [string]$Teclas = "", [string]$Salida = "pcsx2.png", [string]$Estado = "",
      [string]$Iso = "D:\Games\PS2\DBZ3_SLUS_21678.ISO")
$raiz = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path))
$pcsx2 = if ($env:PCSX2) { $env:PCSX2 } else { "C:\Program Files\PCSX2\pcsx2-qt.exe" }
$capturas = Join-Path $raiz "BT3Assets\capturas"
New-Item -ItemType Directory -Force $capturas | Out-Null
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public class W2 { [StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Ri, B; }
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
 [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
 [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
 public delegate bool Cb(IntPtr h, IntPtr l);
 [DllImport("user32.dll")] public static extern bool EnumWindows(Cb f, IntPtr l);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
 [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, System.Text.StringBuilder s, int n);
 [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
 // cierra los avisos "... Memory Card" de la instancia `pid` (salen si otra instancia de PCSX2 usa las tarjetas)
 public static int CerrarAvisos(uint pid) { int n = 0; EnumWindows((h, l) => { uint q; GetWindowThreadProcessId(h, out q);
   if (q == pid) { var t = new System.Text.StringBuilder(256); GetWindowText(h, t, 256);
     if (t.ToString().Contains("Memory Card")) { PostMessage(h, 0x10, IntPtr.Zero, IntPtr.Zero); n++; } } return true; }, IntPtr.Zero);
   return n; } }
"@
[W2]::SetProcessDPIAware() | Out-Null
$argumentos = @("-batch", "-fastboot")
if ($Estado) { $argumentos += @("-statefile", "`"$Estado`"") }
$argumentos += @("--", "`"$Iso`"")
$p = Start-Process $pcsx2 -ArgumentList $argumentos -PassThru
Start-Sleep -Seconds $Segundos
$p.Refresh(); $h = $p.MainWindowHandle
[W2]::CerrarAvisos([uint32]$p.Id) | Out-Null
Start-Sleep -Milliseconds 500
$base = [IO.Path]::GetFileNameWithoutExtension($Salida)
$n = 0
# Puede haber otra instancia de PCSX2 abierta (la del usuario) en el mismo sitio de la pantalla: las teclas solo se
# envían con la ventana de esta instancia delante (Enfocar) y la captura es de su ventana (PrintWindow con
# PW_RENDERFULLCONTENT), no de la pantalla.
function Enfocar {
  for ($k = 0; $k -lt 10; $k++) {
    if ([W2]::GetForegroundWindow() -eq $h) { return $true }
    [W2]::keybd_event(0x12, 0, 0, [UIntPtr]::Zero); [W2]::keybd_event(0x12, 0, 2, [UIntPtr]::Zero)  # Alt: permite el cambio
    [W2]::SetForegroundWindow($h) | Out-Null; Start-Sleep -Milliseconds 100
  }
  return ([W2]::GetForegroundWindow() -eq $h)
}
function Capturar([string]$nombre) {
  $r = New-Object W2+R; [W2]::GetWindowRect($h, [ref]$r) | Out-Null
  $bmp = New-Object System.Drawing.Bitmap ($r.Ri - $r.L), ($r.B - $r.T)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $dc = $g.GetHdc(); [W2]::PrintWindow($h, $dc, 2) | Out-Null; $g.ReleaseHdc($dc)
  $out = Join-Path $capturas $nombre; $bmp.Save($out); $g.Dispose(); $bmp.Dispose()
  "captura -> $out"
}
$vk = @{ "{UP}" = 0x26; "{DOWN}" = 0x28; "{LEFT}" = 0x25; "{RIGHT}" = 0x27; "{SPACE}" = 0x20; "{ENTER}" = 0x0D;
         "{BACK}" = 0x08; "{TAB}" = 0x09; "{F1}" = 0x70; "{F2}" = 0x71; "{F3}" = 0x72; "{F11}" = 0x7A }
foreach ($l in "zxcvqegtwasdr".ToCharArray()) { $vk["$l"] = [int][char]"$l".ToUpper() }
function Tecla([byte]$c, [bool]$abajo) {
  $ext = if ($c -ge 0x25 -and $c -le 0x28) { 1 } else { 0 }
  [W2]::keybd_event($c, 0, $(if ($abajo) { $ext } else { $ext -bor 2 }), [UIntPtr]::Zero)
}
function Pulsar([byte]$c, [int]$ms) {
  if (-not (Enfocar)) { $script:sinFoco = $true; return }
  Tecla $c $true; Start-Sleep -Milliseconds $ms; Tecla $c $false
}
$sinFoco = $false
if ($Teclas) {
  foreach ($f in $Teclas.Split(" ", [StringSplitOptions]::RemoveEmptyEntries)) {
    [W2]::CerrarAvisos([uint32]$p.Id) | Out-Null
    if ($f -eq "foto") { $n++; Capturar ("{0}_{1}.png" -f $base, $n); continue }
    if ($f.StartsWith("espera:")) { Start-Sleep -Milliseconds ([int]$f.Substring(7)); continue }
    if (-not (Enfocar)) { "sin foco en la ventana de PCSX2: se paran las pulsaciones"; $sinFoco = $true; break }
    if ($f.StartsWith("avance:")) {
      for ($k = 0; $k -lt [int]$f.Substring(7); $k++) { Pulsar 0x7A 40; Start-Sleep -Milliseconds 60 }
      continue
    }
    if ($f.StartsWith("combo:")) {
      $q = $f.Split(":"); $mant = $q[1].Split("+") | ForEach-Object { [byte]$vk[$_] }; $toque = [byte]$vk[$q[2]]
      foreach ($c in $mant) { Tecla $c $true }
      $antes = if ($q.Length -gt 3) { [int]$q[3] } else { 150 }
      Start-Sleep -Milliseconds $antes; Tecla $toque $true; Start-Sleep -Milliseconds 120; Tecla $toque $false
      Start-Sleep -Milliseconds 150; foreach ($c in $mant) { Tecla $c $false }
      continue
    }
    if ($f.StartsWith("fotos:")) {
      $q = $f.Split(":")
      for ($m = 0; $m -lt [int]$q[1]; $m++) {
        for ($k = 0; $k -lt [int]$q[2]; $k++) { Pulsar 0x7A 40; Start-Sleep -Milliseconds 60 }
        Start-Sleep -Milliseconds 150
        $n++; Capturar ("{0}_{1}.png" -f $base, $n) | Out-Null
      }
      "fotos -> $n"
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
Capturar $Salida
Stop-Process -Id $p.Id -Force
