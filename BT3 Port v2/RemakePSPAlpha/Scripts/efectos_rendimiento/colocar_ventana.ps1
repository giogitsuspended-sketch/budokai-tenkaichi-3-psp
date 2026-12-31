# Coloca la ventana de una copia portable de PPSSPP en su hueco de la pantalla, para ver varias pruebas a la vez. Antes de lanzarla:
#   .\colocar_ventana.ps1 -Ppsspp <carpeta portable> -Hueco 0 -De 4
# Reparte la pantalla principal en una rejilla de `De` huecos (1; 2 en dos columnas; 3 y 4 en 2 x 2; hasta 6 en 3 x 2). Escrito por Claude, a petición del usuario.
param([string]$Ppsspp,[int]$Hueco=0,[int]$De=1)
Add-Type -AssemblyName System.Windows.Forms
$a = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
$col = if ($De -le 1) { 1 } elseif ($De -le 4) { 2 } else { 3 }
$fil = [Math]::Max(1, [Math]::Ceiling($De / $col))
$w = [int][Math]::Floor($a.Width / $col); $h = [int][Math]::Floor($a.Height / $fil)
# la proporción de la PSP (480 x 272), con unos 60 puntos de barra de título y menú
$ancho = [Math]::Min($w, [int](($h - 60) * 480 / 272)); $alto = [int]($ancho * 272 / 480) + 60
$x = $a.X + ($Hueco % $col) * $w; $y = $a.Y + [int][Math]::Floor($Hueco / $col) * $h
$ini = "$Ppsspp\memstick\PSP\SYSTEM\ppsspp.ini"
if (!(Test-Path $ini)) { return }
$t = Get-Content $ini
foreach ($p in @(@('WindowX',$x),@('WindowY',$y),@('WindowWidth',$ancho),@('WindowHeight',$alto),@('FullScreen','False'))) {
    if ($t -match "^$($p[0]) = ") { $t = $t -replace "^$($p[0]) = .*", "$($p[0]) = $($p[1])" }
    else { $t = $t -replace '^\[General\]$', "[General]`n$($p[0]) = $($p[1])" }
}
$t | Set-Content $ini -Encoding utf8
"hueco $Hueco de ${De}: $x,$y  $ancho x $alto"
