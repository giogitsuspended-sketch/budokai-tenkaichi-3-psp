# Test de habilidades: prueba todas las habilidades (ranuras 0..4: blast1_1, blast1_2, blast2_1, blast2_2, ultimate) de
# cada forma de cada personaje en PPSSPP y guarda capturas a -Fps imágenes por segundo mientras dura cada una.
#
#   <Destino>\<Personaje>\<habilidad> (<id>)\frame_0001.jpg ...   (formas que no son la base: "<Personaje> - <Forma>")
#                                            tipo.txt              (rayo, rush, agarre, habilidad normal...)
#                                            resultado.txt         (ok / no disponible: <motivo> / tiempo agotado)
#   <Destino>\registro_test.txt                                    (una línea por habilidad)
#
# Destino por defecto: "Test de Habilidades" en el Escritorio. Cómo funciona: escribe BT3Assets\psp\auto.txt con una
# prueba "bateria = si" (Logic/src/interfaz/pruebas.rs; no toca pruebas.txt) y lanza PPSSPP. El juego encadena un
# combate por habilidad (sin Ready / Fight, ki y barras infinitos, la técnica pulsada sola) y escribe
# BT3Assets\psp\estado_prueba.txt al empezar ("inicio N" + personaje, forma, habilidad, id, tipo) y al acabar cada una
# ("fin N" + resultado; tope de 20 s por habilidad) y "terminado" al final. Este script solo lee ese archivo y captura
# la ventana. Si el juego no da señales en -SinRespuesta segundos (cuelgue), cierra PPSSPP y sigue por el personaje
# siguiente.
#
#   test_habilidades.ps1 [-Desde 0] [-Hasta -1] [-SoloBase] [-Ranura -1] [-Fps 5] [-Destino <carpeta>] [-Rival 0] [-Mapa 0]
#                        [-Calidad 85] [-SinRespuesta 90] [-Png]
#   -Desde / -Hasta: índices del plantel (0 = el primero; -1 = hasta el último). -SoloBase: solo la forma base.
#   -Ranura: solo esa habilidad (0..4: blast1_1, blast1_2, blast2_1, blast2_2, ultimate; -1 = las cinco).
param(
  [int]$Desde = 0,
  [int]$Hasta = -1,
  [switch]$SoloBase,
  [int]$Ranura = -1,
  [int]$Fps = 5,
  [string]$Destino = (Join-Path ([Environment]::GetFolderPath('Desktop')) 'Test de Habilidades'),
  [int]$Rival = 0,
  [string]$Mapa = "0",
  [int]$Calidad = 85,
  [int]$SinRespuesta = 90,
  [switch]$Png
)
$raiz = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path))
$ppsspp = if ($env:PPSSPP) { $env:PPSSPP } else { Join-Path (Split-Path -Parent $raiz) "ppsspp_win\PPSSPPWindows64.exe" }
$psp = Join-Path $raiz "BT3Assets\psp"
$eboot = Join-Path $psp "EBOOT.PBP"
$auto = Join-Path $psp "auto.txt"
$estado = Join-Path $psp "estado_prueba.txt"
$registroJuego = Join-Path $psp "registro.txt"
foreach ($f in @($ppsspp, $eboot)) { if (-not (Test-Path $f)) { throw "No existe $f" } }
New-Item -ItemType Directory -Force $Destino | Out-Null
$registroTest = Join-Path $Destino "registro_test.txt"

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public class VentanaTH {
 [StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Ri, B; }
 [StructLayout(LayoutKind.Sequential)] public struct P { public int X, Y; }
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
 [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out R r);
 [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref P p);
 [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
 [DllImport("user32.dll")] public static extern bool SetProcessDPIAware(); }
"@
[VentanaTH]::SetProcessDPIAware() | Out-Null
$codec = [System.Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() | Where-Object { $_.MimeType -eq "image/jpeg" }
$param = New-Object System.Drawing.Imaging.EncoderParameters 1
$param.Param[0] = New-Object System.Drawing.Imaging.EncoderParameter ([System.Drawing.Imaging.Encoder]::Quality), ([long]$Calidad)
$ext = if ($Png) { "png" } else { "jpg" }

function Anotar([string]$linea) {
  $l = "{0:yyyy-MM-dd HH:mm:ss}  {1}" -f (Get-Date), $linea
  Add-Content -Path $registroTest -Value $l -Encoding UTF8
  $l
}

# Nombre válido de carpeta de Windows
function Limpiar([string]$s) {
  $s = ($s -replace '[\\/:*?"<>|]', '_').Trim()
  while ($s.EndsWith(".")) { $s = $s.Substring(0, $s.Length - 1) }
  if (-not $s) { $s = "_" }
  $s
}

# Captura el área de juego (sin título ni menú) de la ventana $h en $ruta
function Capturar([IntPtr]$h, [string]$ruta) {
  $w = New-Object VentanaTH+R; [VentanaTH]::GetWindowRect($h, [ref]$w) | Out-Null
  $c = New-Object VentanaTH+R; [VentanaTH]::GetClientRect($h, [ref]$c) | Out-Null
  $o = New-Object VentanaTH+P; [VentanaTH]::ClientToScreen($h, [ref]$o) | Out-Null
  $ancho = $w.Ri - $w.L; $alto = $w.B - $w.T
  if ($ancho -le 0 -or $alto -le 0 -or $c.Ri -le 0 -or $c.B -le 0) { return $false }
  $bmp = New-Object System.Drawing.Bitmap $ancho, $alto
  $g = [System.Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc()
  [VentanaTH]::PrintWindow($h, $dc, 2) | Out-Null
  $g.ReleaseHdc($dc); $g.Dispose()
  $x = [Math]::Max(0, $o.X - $w.L); $y = [Math]::Max(0, $o.Y - $w.T)
  $cw = [Math]::Min($c.Ri, $ancho - $x); $ch = [Math]::Min($c.B, $alto - $y)
  $rec = New-Object System.Drawing.Rectangle $x, $y, $cw, $ch
  $cliente = $bmp.Clone($rec, $bmp.PixelFormat)
  if ($Png) { $cliente.Save($ruta, [System.Drawing.Imaging.ImageFormat]::Png) } else { $cliente.Save($ruta, $codec, $param) }
  $cliente.Dispose(); $bmp.Dispose()
  $true
}

# Una línea de estado_prueba.txt -> @{ evento; n; ... }:
#   inicio|n|indice|forma_indice|personaje|forma|habilidad|id|tipo
#   fin|n|resultado
#   terminado
function Leer-Evento([string]$l) {
  $c = $l.Split("|")
  switch ($c[0]) {
    "inicio" {
      if ($c.Length -lt 9) { return $null }
      @{ evento = "inicio"; n = $c[1]; indice = $c[2]; forma_indice = $c[3]; personaje = $c[4]; forma = $c[5];
         habilidad = $c[6]; id = $c[7]; tipo = $c[8] }
    }
    "fin" { @{ evento = "fin"; n = $c[1]; resultado = $(if ($c.Length -gt 2) { $c[2] } else { "" }) } }
    "terminado" { @{ evento = "terminado" } }
    default { $null }
  }
}

function Escribir-Auto([int]$p) {
  $t = @(
    "[test_habilidades]",
    "p1 = $p",
    "p2 = $Rival",
    "modo = pasivo",
    "mapa = $Mapa",
    "ready = no",
    "debug = no",
    "p1_ki = max",
    "p1_blast = max",
    "p1_infinito = si",
    "bateria = si",
    "bateria_formas = $(if ($SoloBase) { 'no' } else { 'si' })"
  )
  if ($Hasta -ge 0) { $t += "bateria_hasta = $Hasta" }
  if ($Ranura -ge 0) { $t += "bateria_ranura = $Ranura" }
  [IO.File]::WriteAllText($auto, ($t -join "`r`n") + "`r`n")
}

$periodo = [int](1000 / [Math]::Max(1, $Fps))
$siguiente = $Desde
$terminado = $false
$t0 = Get-Date
Anotar ("Test de habilidades: personajes {0}..{1}, {2}, {3} fps -> {4}" -f $Desde, $(if ($Hasta -ge 0) { $Hasta } else { "ultimo" }),
  $(if ($SoloBase) { "solo forma base" } else { "todas las formas" }), $Fps, $Destino)

try {
  while (-not $terminado) {
    Escribir-Auto $siguiente
    if (Test-Path $estado) { Remove-Item $estado }
    $proc = Start-Process $ppsspp -ArgumentList "`"$eboot`"" -PassThru
    $h = [IntPtr]::Zero
    $limite = (Get-Date).AddSeconds(60)
    while ($h -eq [IntPtr]::Zero -and (Get-Date) -lt $limite) { Start-Sleep -Milliseconds 500; $proc.Refresh(); $h = $proc.MainWindowHandle }
    if ($h -eq [IntPtr]::Zero) { throw "PPSSPP no abrió ventana" }

    $procesadas = 0; $hubo = $false; $ultimoCambio = Get-Date
    $actual = $null; $carpeta = $null; $frame = 0; $indice = $siguiente
    $cuelgue = $false
    $sw = [Diagnostics.Stopwatch]::StartNew(); $tick = 0
    while ($true) {
      $texto = $null
      try { $texto = [IO.File]::ReadAllText($estado, [Text.Encoding]::UTF8) } catch { }
      $nuevas = @()
      if ($texto) {
        # solo las líneas completas (el juego escribe el salto de línea al final)
        $lineas = $texto -split "`r`n"
        $completas = $lineas.Length - 1
        if ($completas -gt $procesadas) { $nuevas = $lineas[$procesadas..($completas - 1)]; $procesadas = $completas }
      }
      foreach ($l in $nuevas) {
        $e = Leer-Evento $l
        if ($e) {
          $hubo = $true; $ultimoCambio = Get-Date
          if ($e.evento -eq "inicio" -and $e.n -ne $actual) {
            $actual = $e.n; $frame = 0
            if ($e.indice) { $indice = [int]$e.indice }
            $pers = if ($e.forma_indice -and $e.forma_indice -ne "0") { "{0} - {1}" -f $e.personaje, $e.forma } else { $e.personaje }
            $carpeta = Join-Path (Join-Path $Destino (Limpiar $pers)) (Limpiar ("{0} ({1})" -f $e.habilidad, $e.id))
            New-Item -ItemType Directory -Force $carpeta | Out-Null
            Get-ChildItem $carpeta -Filter "frame_*" -ErrorAction SilentlyContinue | Remove-Item
            [IO.File]::WriteAllText((Join-Path $carpeta "tipo.txt"), $e.tipo + "`r`n")
          } elseif ($e.evento -eq "fin" -and $e.n -eq $actual) {
            if ($carpeta) { [IO.File]::WriteAllText((Join-Path $carpeta "resultado.txt"), $e.resultado + "`r`n") }
            if ($carpeta) { Anotar ("[{0}] {1}  {2} frames  {3}" -f $actual, $carpeta.Substring($Destino.Length + 1), $frame, $e.resultado) | Out-Null }
            $actual = $null
          } elseif ($e.evento -eq "terminado") {
            $terminado = $true
            break
          }
        }
      }
      if ($terminado) { break }
      if ($actual -and $carpeta) {
        $frame++
        Capturar $h (Join-Path $carpeta ("frame_{0:d4}.{1}" -f $frame, $ext)) | Out-Null
      }
      if ($proc.HasExited) { $cuelgue = $true; Anotar "PPSSPP se cerró (personaje $indice)" | Out-Null; break }
      if (((Get-Date) - $ultimoCambio).TotalSeconds -gt $SinRespuesta) {
        # ¿la prueba no se lanzó porque ya no hay más personajes?
        if (-not $hubo -and (Test-Path $registroJuego) -and (Select-String -Path $registroJuego -Pattern "no existe el valor de p1" -Quiet)) {
          Anotar "no hay personaje ${siguiente}: fin del plantel" | Out-Null
          $terminado = $true
        } else {
          $cuelgue = $true
          Anotar "sin respuesta en $SinRespuesta s (personaje $indice)" | Out-Null
        }
        break
      }
      $tick++
      $espera = $tick * $periodo - $sw.ElapsedMilliseconds
      if ($espera -gt 0) { Start-Sleep -Milliseconds $espera } else { $tick = [int]($sw.ElapsedMilliseconds / $periodo) }
    }
    if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force; Start-Sleep -Seconds 1 }
    if ($cuelgue) {
      $siguiente = $indice + 1
      if ($Hasta -ge 0 -and $siguiente -gt $Hasta) { $terminado = $true }
      else { Anotar "se sigue por el personaje $siguiente" | Out-Null }
    }
  }
} finally {
  if (Test-Path $auto) { Remove-Item $auto }
  if (Test-Path $estado) { Remove-Item $estado }
}
Anotar ("Test de habilidades terminado en {0:n1} min" -f ((Get-Date) - $t0).TotalMinutes)
