# Prueba de resistencia de cada forma del plantel (assets/roster.bin) en PPSSPP: por forma, una ejecución que elige el
# personaje, la forma y cada traje presente (Personaje > Transformacion / Color), entra en Test de batalla > Oponente
# pasivo, deja correr la animación de reposo y lanza cada técnica: L+O (Blast 1), L+/\ (Blast 2, r2), L+arriba+/\
# (Blast 2, r3), L+abajo+/\ (Ultimate, r4). Docs/port/CONTROL_BATALLA.md.
#
# Cuelgue = las dos últimas capturas (1 s de diferencia, con la animación de reposo en marcha) son idénticas, o el
# registro no llega a la carga de la forma. Una forma que cuelga va al resumen; su paquete de efectos se apunta a mano
# en Scripts/extraccion/efectos_omitidos.txt (y se repite exportar_todo.py para esa forma).
#
#   probar_formas.ps1 [-Desde 0] [-Hasta 999] [-Salida ruta.txt]
#
# Escrito por Claude (equipo de escenarios), Docs/port/EXPORTAR_TODO_PLAN.md tarea 11 paso 3.
param([int]$Desde = 0, [int]$Hasta = 999, [string]$Salida = "")
$raiz = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path))
$probar = Join-Path $raiz "Logic\herramientas\probar_ppsspp.ps1"
$capturas = Join-Path $raiz "BT3Assets\capturas"
$POR_PAGINA = 26          # interfaz/indices.rs
if (-not $Salida) { $Salida = Join-Path $raiz "BT3Assets\capturas\probar_formas.txt" }

# roster.bin "BT3R" v1: cabecera de 16 bytes (magia, versión, personajes, formas); personajes {u16 primera forma,
# u8 formas, u8 0, char[44]}; formas {u16 chara, u8 máscara de trajes, u8 existencias, char[44]}
$b = [IO.File]::ReadAllBytes((Join-Path $raiz "BT3Assets\psp\assets\roster.bin"))
if ([Text.Encoding]::ASCII.GetString($b, 0, 4) -ne "BT3R") { throw "roster.bin no es BT3R" }
$np = [BitConverter]::ToUInt32($b, 8)
$base = 16 + 48 * $np
function Nombre([int]$o) { [Text.Encoding]::ASCII.GetString($b, $o, 44).Split([char]0)[0] }
function Bits([int]$m) { $c = 0; for ($k = 0; $k -lt 4; $k++) { if ($m -band (1 -shl $k)) { $c++ } }; $c }

function Iguales([string]$a, [string]$c) {
  if (-not (Test-Path $a) -or -not (Test-Path $c)) { return $false }
  $x = [IO.File]::ReadAllBytes($a); $y = [IO.File]::ReadAllBytes($c)
  if ($x.Length -ne $y.Length) { return $false }
  for ($k = 0; $k -lt $x.Length; $k += 7) { if ($x[$k] -ne $y[$k]) { return $false } }
  $true
}

$res = @()
$num = 0
for ($i = 0; $i -lt $np; $i++) {
  $o = 16 + 48 * $i
  $f0 = [BitConverter]::ToUInt16($b, $o); $nf = $b[$o + 2]; $pers = Nombre ($o + 4)
  for ($k = 0; $k -lt $nf; $k++) {
    $num++
    if ($num - 1 -lt $Desde -or $num - 1 -gt $Hasta) { continue }
    $fo = $base + 48 * ($f0 + $k)
    $chara = [BitConverter]::ToUInt16($b, $fo); $trajes = Bits $b[$fo + 2]; $forma = Nombre ($fo + 4)
    # Principal > Personaje > (páginas) > personaje i
    $t = "z espera:300"
    for ($p = 0; $p -lt [Math]::Floor($i / $POR_PAGINA); $p++) {
      $t += (" {DOWN}" * ($POR_PAGINA + $(if ($p -gt 0) { 1 } else { 0 }))) + " z espera:300"
    }
    $t += (" {DOWN}" * ($i % $POR_PAGINA)) + " z espera:2500"
    # Transformacion (línea 2) > forma k
    $t += " {DOWN} {DOWN} z espera:300" + (" {DOWN}" * $k) + " z espera:2500 x espera:300"
    # Color (línea 4, el cursor sigue en 2) > cada traje
    $t += " {DOWN} {DOWN} z espera:300"
    for ($j = 0; $j -lt $trajes; $j++) { $t += $(if ($j -gt 0) { " {DOWN}" } else { "" }) + " z espera:2000" }
    # Volver al menu (línea 5) > Test de batalla (línea 3) > Oponente pasivo
    $t += " x espera:300 {DOWN} z espera:300 {DOWN} {DOWN} {DOWN} z espera:300 z espera:2500"
    # técnicas
    $t += " q+x:300 espera:3000 q+s:300 espera:3500 q+{UP}+s:300 espera:3500 q+{DOWN}+s:300 espera:6000 foto espera:1000 foto"
    $nom = "forma_{0:d3}" -f ($num - 1)
    & $probar -Segundos 9 -Teclas $t -Salida "$nom.png" | Out-Null
    $colgado = Iguales (Join-Path $capturas "${nom}_1.png") (Join-Path $capturas "${nom}_2.png")
    $linea = "{0:d3} c{1} {2} / {3} ({4} trajes): {5}" -f ($num - 1), $chara, $pers, $forma, $trajes, $(if ($colgado) { "CUELGA" } else { "ok" })
    $linea
    $res += $linea
    Remove-Item (Join-Path $capturas "${nom}_1.png") -ErrorAction SilentlyContinue
  }
}
[IO.File]::WriteAllLines($Salida, $res, (New-Object Text.UTF8Encoding $false))
"{0} formas; {1} cuelgan -> {2}" -f $res.Count, ($res | Where-Object { $_ -like "*CUELGA" }).Count, $Salida
