# Mide cada escenario del índice (assets/escenarios.bin) en PPSSPP: abre Mapa > Elegir mapa, elige el escenario,
# entra en Test de batalla > Oponente pasivo y espera la línea "rendimiento <nombre>: FPS .. Map .. C .. RAM .." que el
# port escribe en BT3Assets/psp/registro.txt 360 cuadros después de cargarlo (main.rs, medir_esc). Guarda una captura por
# escenario (BT3Assets\capturas\esc_NN.png) y escribe la tabla en Docs\escenarios\RENDIMIENTO_ESCENARIOS.md
# (✔ / ✘ contra 1000 µs de CPU del cuadro, REGLAS_DEL_PROYECTO.md §7).
#
#   probar_escenarios.ps1 [-Desde 0] [-Hasta 34] [-SinTabla]
#
# Una ejecución de PPSSPP por escenario: la lista de mapas recuerda su página, así cada prueba empieza igual.
# Escrito por Claude (equipo de escenarios), Docs/port/EXPORTAR_TODO_PLAN.md tarea 11.
param([int]$Desde = 0, [int]$Hasta = 34, [switch]$SinTabla)
$raiz = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path))
$probar = Join-Path $raiz "Logic\herramientas\probar_ppsspp.ps1"
$registro = Join-Path $raiz "BT3Assets\psp\registro.txt"
$indice = Join-Path $raiz "BT3Assets\psp\assets\escenarios.bin"
$POR_PAGINA = 26          # interfaz/indices.rs
$MAPAS_FIJOS = 1          # graficos/escena.rs MAPAS (la Llanura va antes que los escenarios del juego)

# escenarios.bin "BT3E" v1: cabecera de 16 bytes (magia, versión, n, 0), registros de 48 bytes
# {u8 esc, u8 banderas, u16 0, u32 bytes, char[40] nombre}
$b = [IO.File]::ReadAllBytes($indice)
if ([Text.Encoding]::ASCII.GetString($b, 0, 4) -ne "BT3E") { throw "escenarios.bin no es BT3E" }
$n = [BitConverter]::ToUInt32($b, 8)
$filas = @()
for ($i = 0; $i -lt $n; $i++) {
  $o = 16 + $i * 48
  $esc = $b[$o]
  if ($esc -lt $Desde -or $esc -gt $Hasta) { continue }
  $bytes = [BitConverter]::ToUInt32($b, $o + 4)
  $nombre = [Text.Encoding]::ASCII.GetString($b, $o + 8, 40).Split([char]0)[0]
  # ruta: Principal > Mapa (1 abajo) > Elegir mapa; línea global g del escenario, por páginas
  $g = $MAPAS_FIJOS + $i
  # primero la Llanura (línea 0): así el escenario se carga de nuevo aunque sea el del arranque (e00)
  $t = "{DOWN} z espera:300 z espera:300 z espera:1000"
  $pag = [Math]::Floor($g / $POR_PAGINA)
  for ($p = 0; $p -lt $pag; $p++) {
    # "Siguiente >" va tras los elementos de la página (y tras "< Anterior" desde la 2.ª)
    $abajo = $POR_PAGINA + $(if ($p -gt 0) { 1 } else { 0 })
    $t += (" {DOWN}" * $abajo) + " z espera:300"
  }
  $t += (" {DOWN}" * ($g % $POR_PAGINA)) + " z espera:300 x x {DOWN} {DOWN} z espera:300 z espera:6000 foto"
  $antes = if (Test-Path $registro) { (Get-Content $registro).Count } else { 0 }
  & $probar -Segundos 9 -Teclas $t -Salida ("esc_{0:d2}.png" -f $esc) | Out-Null
  $lineas = if (Test-Path $registro) { Get-Content $registro } else { @() }
  $med = $lineas | Select-Object -Skip ([Math]::Min($antes, $lineas.Count)) | Where-Object { $_ -like "rendimiento *" } | Select-Object -Last 1
  if (-not $med) { $med = $lineas | Where-Object { $_ -like "rendimiento $nombre*" } | Select-Object -Last 1 }
  $v = @{}
  if ($med) {
    $partes = ($med -split ": ", 2)[1] -split " "
    for ($k = 0; $k + 1 -lt $partes.Count; $k += 2) { $v[$partes[$k]] = $partes[$k + 1] }
  }
  $fila = [pscustomobject]@{ Esc = $esc; Nombre = $nombre; Reserva = $bytes; FPS = $v["FPS"]; Map = $v["Map"];
                             S = $v["S"]; P = $v["P"]; C = $v["C"]; G = $v["G"]; Tm = $v["Tm"]; RAM = $v["RAM"] }
  "{0:d2} {1}: {2}" -f $esc, $nombre, $(if ($med) { $med } else { "SIN MEDIDA" })
  $filas += $fila
}
if ($SinTabla) { return }
$md = Join-Path $raiz "Docs\escenarios\RENDIMIENTO_ESCENARIOS.md"
$e00 = $filas | Where-Object { $_.Esc -eq 0 -and $_.Map } | Select-Object -First 1
$s = @"
# Rendimiento por escenario

Generado por ``Logic/herramientas/probar_escenarios.ps1`` (PPSSPP, $(Get-Date -Format yyyy-MM-dd)). Cada escenario:
elegido en Mapa > Elegir mapa, luego Test de batalla > Oponente pasivo (cámara de la pelea, Goku (Early) contra Goku,
quietos); la línea "rendimiento" del registro 360 cuadros después de cargarlo. Campos del OSD (main.rs): Map = µs del
terreno, S = µs del cielo, P = µs de las poses, **C = µs de CPU del cuadro** (regla: ≤ 1000 en la PSP real,
REGLAS_DEL_PROYECTO.md §7), G = µs del GE, Tm = triángulos del terreno, RAM = KB ocupados. Δ e00 = (Map + S) menos
el del Yermo (e00, el escenario ya medido en la PSP real): lo que cada escenario cuesta de más o de menos.

PPSSPP no mide la CPU igual que la PSP real (en PPSSPP la pelea sola ya pasa de 1000 µs): la columna "C ≤ 1000" de
PPSSPP no decide; decide la medida en la PSP real (Docs/port/GUION_PSP_REAL.md), que se añade abajo.

| Esc | Nombre | Reserva (B) | FPS | Map | S | P | C | G | Tm | RAM KB | Δ e00 (µs) | C ≤ 1000 (PPSSPP) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
"@
$s += "`n"
foreach ($f in $filas) {
  $ok = if ($f.C) { if ([int]$f.C -le 1000) { "✔" } else { "✘" } } else { "sin medida" }
  $d = if ($e00 -and $f.Map) { ([int]$f.Map + [int]$f.S) - ([int]$e00.Map + [int]$e00.S) } else { "" }
  $s += "| {0} | {1} | {2} | {3} | {4} | {5} | {6} | {7} | {8} | {9} | {10} | {11} | {12} |`n" -f $f.Esc, $f.Nombre,
        $f.Reserva, $f.FPS, $f.Map, $f.S, $f.P, $f.C, $f.G, $f.Tm, $f.RAM, $d, $ok
}
$s += "`n## PSP real`n`n(pendiente: Docs/port/GUION_PSP_REAL.md)`n"
[IO.File]::WriteAllText($md, $s, (New-Object Text.UTF8Encoding $false))
"tabla -> $md"
