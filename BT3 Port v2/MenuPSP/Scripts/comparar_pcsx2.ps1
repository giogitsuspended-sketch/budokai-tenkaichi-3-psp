# Captura el juego original en PCSX2 en las mismas situaciones que se prueban en el port, para compararlas.
#
# Usa una copia portátil propia (BT3Assets\herramientas\pcsx2): la primera vez la hace, con el programa instalado, la configuración y
# la BIOS del dueño, de donde solo lee. Sus tarjetas de memoria son nuevas. El menú principal se abre desde un estado guardado en
# la copia, y así no se pasa por las preguntas de la tarjeta. No toca la ventana que esté delante: las
# teclas se mandan a la suya, y lo que pasa en el juego se lee de su memoria (PINE), así que cada captura dice en qué cuadro de la
# película está. Solo cierra el proceso que abre.
#
# Deja en BT3Assets\comparacion\ps2\ una imagen de 512 x 448 por situación y estado.txt.
# -Situaciones: legal, titulo, press, menu_titulo, opciones, salida (separadas por comas; en ese orden), y las de la fase 2:
#   logotipo (el primero que sale al arrancar) y options (la pantalla de opciones, página a página, y sus avisos)
param([string]$Iso = "D:\Games\PS2\DBZ3_SLUS_21678.ISO", [string]$Programa = "C:\Program Files\PCSX2",
      [string]$Configuracion = "$env:USERPROFILE\Documents\PCSX2", [string]$Situaciones = "legal,titulo,press,menu_titulo,opciones,salida",
      [int[]]$CuadrosTitulo = @(60, 110, 160, 200, 230, 260), [int]$Puerto = 28012)
$ErrorActionPreference = "Stop"
$raiz = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$copia = Join-Path $raiz "BT3Assets\herramientas\pcsx2"
$ini = Join-Path $copia "inis\PCSX2.ini"
$salida = Join-Path $raiz "BT3Assets\comparacion\ps2"
New-Item -ItemType Directory -Force $salida | Out-Null

# ---- La copia ----

function Preparar {
  if (-not (Test-Path (Join-Path $copia "pcsx2-qt.exe"))) {
    New-Item -ItemType Directory -Force $copia, "$copia\inis", "$copia\bios" | Out-Null
    Copy-Item "$Programa\*" $copia -Recurse -Force
    Copy-Item "$Configuracion\inis\PCSX2.ini" $ini
    $bios = (Get-Content $ini | Where-Object { $_ -match '^Bios = ' } | Select-Object -First 1) -replace '^Bios = ', ''
    if (-not [IO.Path]::IsPathRooted($bios)) { $bios = Join-Path $Configuracion $bios }
    Copy-Item -LiteralPath (Get-ChildItem -LiteralPath $bios -File | ForEach-Object FullName) "$copia\bios"
  }
  Set-Content "$copia\portable.ini" "" -Encoding ascii     # con este archivo no usa Documentos\PCSX2
  Set-Content "$copia\portable.txt" "" -Encoding ascii
  $texto = [IO.File]::ReadAllText($ini)
  # sin sonido ni letreros, capturas de 512 x 448 sin tocar y PINE en un puerto que no es el de costumbre
  $valores = @{ Bios = "bios"; EnablePINE = "true"; PINESlot = "$Puerto"; ScreenshotSize = "2"; OsdShowIndicators = "false"
                OsdMessagesPos = "0"; StandardVolume = "0"; ConfirmShutdown = "false"; StartPaused = "false"; upscale_multiplier = "1" }
  foreach ($c in $valores.Keys) {
    $v = $valores[$c]
    $texto = [regex]::Replace($texto, "(?m)^$c = [^\r\n]*", { param($m) "$c = $v" })
  }
  [IO.File]::WriteAllText($ini, $texto)
}

Add-Type @"
using System; using System.IO; using System.Net.Sockets; using System.Runtime.InteropServices; using System.Text;
public class Ventana2 {
 public delegate bool Cb(IntPtr h, IntPtr l);
 [DllImport("user32.dll")] public static extern bool EnumWindows(Cb f, IntPtr l);
 [DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr p, Cb f, IntPtr l);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
 [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
 [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
 [DllImport("user32.dll")] public static extern uint MapVirtualKey(uint c, uint t);
 // Las ventanas visibles del proceso, y las que tienen dentro: Qt atiende la tecla en la que dibuja el juego
 public static void Tecla(uint pid, int vk, bool abajo) {
   int ext = (vk >= 0x25 && vk <= 0x28) ? 1 << 24 : 0;
   int scan = (int)MapVirtualKey((uint)vk, 0) << 16;
   IntPtr l = (IntPtr)((abajo ? 1 : unchecked((int)0xC0000001)) | ext | scan);
   Cb una = null;
   una = (h, p) => { PostMessage(h, abajo ? 0x100u : 0x101u, (IntPtr)vk, l); return true; };
   EnumWindows((h, p) => { uint q; GetWindowThreadProcessId(h, out q);
     if (q == pid && IsWindowVisible(h)) { bool hijas = false; EnumChildWindows(h, (c, z) => { hijas = true; una(c, z); return true; }, IntPtr.Zero);
       if (!hijas) una(h, p); } return true; }, IntPtr.Zero); }
 public static string Titulos(uint pid) { var r = new StringBuilder();
   EnumWindows((h, p) => { uint q; GetWindowThreadProcessId(h, out q); if (q == pid && IsWindowVisible(h)) { var t = new StringBuilder(256); GetWindowText(h, t, 256); r.Append("[" + t + "] "); } return true; }, IntPtr.Zero);
   return r.ToString(); }
}
public class Pine { TcpClient c; NetworkStream s;
 public Pine(int puerto) { c = new TcpClient("127.0.0.1", puerto); c.NoDelay = true; s = c.GetStream(); s.ReadTimeout = 3000; }
 byte[] Pedir(byte[] m) { var p = new byte[m.Length + 4]; BitConverter.GetBytes(p.Length).CopyTo(p, 0); m.CopyTo(p, 4); s.Write(p, 0, p.Length);
   var n = Leer(4); return Leer(BitConverter.ToInt32(n, 0) - 4); }
 byte[] Leer(int n) { var b = new byte[n]; int k = 0; while (k < n) { int r = s.Read(b, k, n - k); if (r <= 0) throw new IOException("PINE cerrado"); k += r; } return b; }
 public uint U32(uint dir) { var m = new byte[5]; m[0] = 2; BitConverter.GetBytes(dir).CopyTo(m, 1); var r = Pedir(m); return r[0] != 0 ? 0 : BitConverter.ToUInt32(r, 1); }
 public int S32(uint dir) { return unchecked((int)U32(dir)); }
 public float F32(uint dir) { return BitConverter.ToSingle(BitConverter.GetBytes(U32(dir)), 0); }
}
"@

$VK = @{ X = 0x5A; START = 0x0D; ARRIBA = 0x26; ABAJO = 0x28; IZQUIERDA = 0x25; DERECHA = 0x27; TRIANGULO = 0x56; PAUSA = 0x20; FOTO = 0x77; AVANZAR = 0x7A; TURBO = 0x09 }

# ---- El juego ----

# De menu_a.h: gMainMenu y gTitle, y dentro la película, cuya línea de tiempo principal dice en qué cuadro va
$MENU = 0x3B0E80; $TITULO = 0x3B0EB8
$OPCIONES = 0x3BC364; $LOGO = 0x3B590C; $FLUJO = 0x2FE940      # gOption (menu_x.h), gLogo (menu_i.h) y gMcFlow (mcflow_a.h)
function Pantalla {
  $o = $pine.U32($OPCIONES); $l = $pine.U32($LOGO)
  if ($o -gt 0x100000 -and $o -lt 0x2000000) {
    $raizPeli = $pine.U32($o + 8 + 0x20); $f = $pine.U32($FLUJO)
    return @{ cual = "options"; cuadro = $(if ($raizPeli) { $pine.U32($raizPeli + 0x0C) } else { 0 }); listo = $pine.U32($o + 0x10) -band 2
              fila = $pine.S32($o + 0x104); estado = $pine.S32($o + 0x108); pagina = $pine.S32($o + 0x10C); linea = $pine.S32($o + 0x12C)
              flujo = $(if ($f -gt 0x100000) { $pine.S32($f + 0x24) } else { 0 }); mensaje = $(if ($f -gt 0x100000) { $pine.S32($f + 0x30) } else { 0 }) }
  }
  if ($l -gt 0x100000 -and $l -lt 0x2000000) { return @{ cual = "logotipo"; quieto = $pine.S32($l + 0x10) } }
  $m = $pine.U32($MENU); $t = $pine.U32($TITULO)
  if ($t -gt 0x100000 -and $t -lt 0x2000000) {
    $raizPeli = $pine.U32($t + 0x0C + 0x20)
    return @{ cual = "titulo"; cuadro = $(if ($raizPeli) { $pine.U32($raizPeli + 0x0C) } else { 0 }); estado = $pine.U32($t + 0xB8)
              flags = $pine.U32($t + 0xA8); nube = $pine.F32($t + 0xC8); opciones = $pine.U32($t + 0xB4) }
  }
  if ($m -gt 0x100000 -and $m -lt 0x2000000) {
    $raizPeli = $pine.U32($m + 0x10 + 0x20)
    $n = $pine.U32($m + 0x144); $alto = $pine.U32($m + 0x148); $cursor = $pine.U32($m + 0x10C)
    return @{ cual = "menu"; cuadro = $(if ($raizPeli) { $pine.U32($raizPeli + 0x0C) } else { 0 }); flags = $pine.U32($m + 0x108); cursor = $cursor
              alto = $alto; opcion = $(if ($n) { $pine.U32($m + 0x118 + 4 * (($alto + $cursor + 1) % $n)) } else { 0 })
              guia = $pine.U32($m + 0x15C); linea = $pine.S32($m + 0x114); nube = $pine.F32($m + 0x180); listo = $pine.U32($m + 0x18) -band 2 }
  }
  return @{ cual = "otra" }
}
function Texto($p) { ($p.Keys | Sort-Object | ForEach-Object { "$_=$($p[$_])" }) -join " " }

function Pulsar([string]$cual, [int]$ms = 90) {
  [Ventana2]::Tecla([uint32]$proceso.Id, $VK[$cual], $true); Start-Sleep -Milliseconds $ms
  [Ventana2]::Tecla([uint32]$proceso.Id, $VK[$cual], $false)
}
function Esperar([scriptblock]$que, [int]$segundos, [string]$nombre) {
  $fin = (Get-Date).AddSeconds($segundos)
  while ((Get-Date) -lt $fin) {
    if ($proceso.HasExited) { throw "PCSX2 se ha cerrado esperando: $nombre" }
    $p = Pantalla; if (& $que $p) { return $p }; Start-Sleep -Milliseconds 4
  }
  throw "No llega a: $nombre. Estado: $(Texto (Pantalla)). Ventanas: $([Ventana2]::Titulos([uint32]$proceso.Id))"
}
# En pausa, para que la imagen y lo leído sean del mismo cuadro
function Foto([string]$nombre) {
  Pulsar PAUSA 40; Start-Sleep -Milliseconds 350
  $antes = Get-Date
  Pulsar FOTO 40; Start-Sleep -Milliseconds 100
  Pulsar AVANZAR 40; Start-Sleep -Milliseconds 100      # la captura se guarda al presentar el cuadro siguiente
  $p = Pantalla
  for ($i = 0; $i -lt 40; $i++) {
    Start-Sleep -Milliseconds 100
    $f = Get-ChildItem "$copia\snaps" -Filter *.png -ErrorAction SilentlyContinue | Where-Object LastWriteTime -ge $antes.AddSeconds(-1) | Sort-Object LastWriteTime | Select-Object -Last 1
    if ($f) { break }
  }
  if (-not $f) { throw "PCSX2 no ha guardado la captura de $nombre" }
  Start-Sleep -Milliseconds 300
  for ($i = 0; ; $i++) {        # puede estar escribiéndola todavía
    try { Move-Item $f.FullName (Join-Path $salida "$nombre.png") -Force; break } catch { if ($i -ge 20) { throw }; Start-Sleep -Milliseconds 200 }
  }
  "$nombre $(Texto $p)"
  Add-Content (Join-Path $salida "estado.txt") "$nombre $(Texto $p)" -Encoding ascii
  Pulsar PAUSA 40; Start-Sleep -Milliseconds 100
}

# Desde un estado guardado o, sin él, desde el disco
function Arrancar([string]$desde) {
  $argumentos = @("-batch", "-fastboot")
  if ($desde) { $argumentos += @("-statefile", "`"$desde`"") }
  $script:proceso = Start-Process (Join-Path $copia "pcsx2-qt.exe") -ArgumentList ($argumentos + @("--", "`"$Iso`"")) -PassThru
  $script:pine = $null
  for ($i = 0; $i -lt 60 -and -not $script:pine; $i++) { Start-Sleep -Milliseconds 500; try { $script:pine = New-Object Pine $Puerto } catch { } }
  if (-not $script:pine) { throw "PCSX2 no responde por PINE. Ventanas: $([Ventana2]::Titulos([uint32]$proceso.Id))" }
}
function Cerrar { if ($proceso -and -not $proceso.HasExited) { Stop-Process -Id $proceso.Id -Force; $proceso.WaitForExit() } }

Preparar
$lista = $Situaciones.Split(",")
$estado = Get-ChildItem "$copia\sstates\*.p2s" -ErrorAction SilentlyContinue | Sort-Object LastWriteTime | Select-Object -Last 1
if (($lista | Where-Object { $_ -in "opciones", "salida", "options" }) -and -not $estado) {
  throw @"
Falta el punto de partida del menú principal. Se hace una sola vez y a mano, con la copia de $copia`:
New Game; a «create a save file», Yes; a «Format memory card» (es la tarjeta vacía de la copia), Yes; y ya en el menú, F1.
Las preguntas empiezan en No: confirmar sin mirar vuelve al título.
"@
}
$proceso = $null
try {
  if ($lista -contains "logotipo") {
    Arrancar
    Esperar { param($p) $p.cual -eq "logotipo" -and $p.quieto -ge 20 -and $p.quieto -le 60 } 90 "un logotipo" | Out-Null
    Foto logotipo
    Cerrar
  }
  if ($lista | Where-Object { $_ -in "legal", "titulo", "press", "menu_titulo" }) {
    Remove-Item (Join-Path $salida "estado.txt") -ErrorAction SilentlyContinue
    Arrancar
    Start-Sleep -Seconds 14
    # START salta los logotipos y el vídeo. En el título no se confirma nada
    $limite = (Get-Date).AddSeconds(150)
    while ((Pantalla).cual -ne "titulo") {
      if ((Get-Date) -gt $limite) { throw "No llega al título. $(Texto (Pantalla))" }
      Pulsar START; Start-Sleep -Milliseconds 900
    }
    if ($lista -contains "legal") { Esperar { param($p) $p.flags -band 8 } 15 "texto legal" | Out-Null; Start-Sleep -Milliseconds 1200; Foto legal }
    if ($lista -contains "titulo") {
      foreach ($c in $CuadrosTitulo) { Esperar { param($p) $p.cual -eq "titulo" -and $p.cuadro -ge $c } 30 "cuadro $c del título" | Out-Null; Foto ("titulo_{0:d3}" -f $c) }
    }
    Esperar { param($p) $p.cual -eq "titulo" -and $p.estado -ge 1 } 40 "press start" | Out-Null
    if ($lista -contains "press") { Start-Sleep -Milliseconds 900; Foto press }
    if ($lista -contains "menu_titulo") {
      Pulsar START
      Esperar { param($p) $p.estado -eq 2 } 10 "menú del título" | Out-Null
      Start-Sleep -Milliseconds 1200; Foto menu_titulo
    }
    Cerrar
  }
  if ($lista | Where-Object { $_ -in "opciones", "salida", "options" }) {
    Arrancar $estado.FullName
    Esperar { param($p) $p.cual -eq "menu" -and $p.listo } 30 "menú principal" | Out-Null
    $nube = (Pantalla).nube                                 # la memoria ya está, pero la ventana tarda en atender
    Esperar { param($p) $p.nube -ne $nube } 15 "que el menú se mueva" | Out-Null
    Start-Sleep -Seconds 5
    if ($lista -contains "opciones") {
      for ($k = 0; $k -lt 9; $k++) {
        Foto ("opcion_{0}" -f (Pantalla).opcion)
        Pulsar ABAJO; Start-Sleep -Milliseconds 900
      }
    }
    if ($lista -contains "salida") { Pulsar X 60; Start-Sleep -Milliseconds 150; Foto menu_salida }
    if ($lista -contains "options") {
      # cada paso espera a que la pantalla atienda, y se mira que haya pasado lo que tenía que pasar
      function Dar([string]$tecla, [scriptblock]$hasta) {
        Esperar { param($p) $p.cual -eq "options" -and $p.listo -and -not $p.flujo } 15 "que atienda" | Out-Null
        Pulsar $tecla 60; Start-Sleep -Milliseconds 100
        if ($hasta) { Esperar $hasta 10 "respuesta a $tecla" | Out-Null }
      }
      function FotoQuieta([string]$nombre) { Start-Sleep -Milliseconds 1300; Foto $nombre }
      while ((Pantalla).opcion -ne 9) { Pulsar ABAJO; Start-Sleep -Milliseconds 700 }
      Pulsar X 60
      Esperar { param($p) $p.cual -eq "options" -and $p.listo } 20 "opciones" | Out-Null
      Dar ABAJO { param($p) $p.fila -eq 2 }; FotoQuieta op_inicio
      Dar X { param($p) $p.pagina -eq 1 }; FotoQuieta op_pantalla
      Dar X { param($p) $p.estado -eq 7 }; Dar DERECHA; FotoQuieta op_camara; Dar TRIANGULO { param($p) $p.estado -eq 2 }
      Dar TRIANGULO { param($p) $p.pagina -eq 0 }
      Dar ABAJO { param($p) $p.fila -eq 3 }; Dar X { param($p) $p.pagina -eq 2 }; FotoQuieta op_sonido
      Dar X { param($p) $p.estado -eq 12 }; FotoQuieta op_altavoz; Dar DERECHA; Dar X { param($p) $p.estado -eq 3 }
      Dar ABAJO { param($p) $p.fila -eq 13 }; Dar X { param($p) $p.estado -eq 13 }; FotoQuieta op_volumen; Dar TRIANGULO { param($p) $p.estado -eq 3 }
      Dar ABAJO { param($p) $p.fila -eq 14 }; Dar X { param($p) $p.estado -eq 14 }; FotoQuieta op_canciones; Dar TRIANGULO { param($p) $p.estado -eq 3 }
      Dar TRIANGULO { param($p) $p.pagina -eq 0 }
      Dar ABAJO { param($p) $p.fila -eq 4 }; Dar X { param($p) $p.pagina -eq 3 }; FotoQuieta op_control
      Dar X { param($p) $p.estado -eq 17 }; FotoQuieta op_teclas; Dar TRIANGULO { param($p) $p.estado -eq 4 }
      Dar TRIANGULO { param($p) $p.pagina -eq 0 }
      # guardar y cargar: solo hasta la pregunta, que se contesta con «No», donde empieza el cursor
      while ((Pantalla).fila -ne 1) { Dar ARRIBA }
      Dar X { param($p) $p.estado -eq 1 }; Dar DERECHA; Pulsar X 60
      Esperar { param($p) $p.flujo -eq 2 } 10 "pregunta de cargar" | Out-Null; FotoQuieta op_cargar
      Pulsar X 60; Esperar { param($p) $p.flujo -eq 0x16 } 10 "salir sin cargar" | Out-Null; Start-Sleep -Milliseconds 700
      Pulsar IZQUIERDA 60; Start-Sleep -Milliseconds 300; Pulsar X 60; Esperar { param($p) -not $p.flujo } 10 "fin de cargar" | Out-Null
      Dar TRIANGULO { param($p) $p.estado -eq 0 }
      Dar TRIANGULO { param($p) $p.fila -eq 5 }; Pulsar TRIANGULO 60
      Esperar { param($p) $p.flujo -eq 0x20 } 10 "pregunta de guardar" | Out-Null; FotoQuieta op_guardar
    }
  }
} finally { Cerrar }
