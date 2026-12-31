# Lanza una técnica suelta en PPSSPP con la prueba «libre» (LIBRE=150 sh prueba_city.sh ...) y guarda sus tiempos o sus fotos.
#   .\medir_tecnicas.ps1 -Ppsspp <carpeta portátil de PPSSPP> -Pbp <EBOOT.PBP> -Nombre <n> -P1 10 [-Forma 0] [-Tecnica blast2_1] [-Guion "J ..."]
#     -Mods <carpeta de mods/Rendimiento> -Salida <carpeta> [-Fotos]
# Cada nombre usa su propia copia de PPSSPP: se pueden lanzar varios a la vez. Escrito por Claude, 29-12-2026.
param([string]$Ppsspp,[string]$Pbp,[string]$Nombre,[string]$P1,[int]$Forma=0,[string]$Tecnica="",[string]$Guion="",[string]$P2="14",
      [string]$Mods,[string]$Salida,[switch]$Fotos,[int]$Max=60)
$raiz = Split-Path (Split-Path (Split-Path $PSScriptRoot))
$q = "$Salida\pp_$Nombre"; $g = "$q\memstick\PSP\GAME"; $d = "$g\BudokaiTenkaichi 3"
if (!(Test-Path $q)) {
    New-Item -ItemType Directory "$g\BT3CITY","$d\mods","$q\memstick\PSP\SYSTEM" -Force | Out-Null
    Copy-Item "$Ppsspp\PPSSPPWindows64.exe" $q; Copy-Item "$Ppsspp\assets" $q -Recurse; Copy-Item "$Ppsspp\memstick\PSP\SYSTEM\*.ini" "$q\memstick\PSP\SYSTEM"
}
$ini = "$q\memstick\PSP\SYSTEM\ppsspp.ini"
(Get-Content $ini) -replace '^SoftwareRenderer = .*', "SoftwareRenderer = $([bool]$Fotos)" | Set-Content $ini -Encoding utf8
New-Item -ItemType Junction -Path "$d\data" -Target "$raiz\RESULTADO\PSP\GAME\BudokaiTenkaichi 3\data" | Out-Null
New-Item -ItemType Junction -Path "$d\mods\Rendimiento" -Target $Mods | Out-Null
try {
    Copy-Item $Pbp "$g\BT3CITY\EBOOT.PBP" -Force
    $t = if ($Tecnica) { "p1_tecnica = $Tecnica`n" } else { "" }
    [IO.File]::WriteAllText("$d\pruebas.txt", "[t]`nauto = si`np1 = $P1`np1_forma = $Forma`np2 = $P2`nmapa = 1`nready = no`ndebug = no`nmodo = pasivo`np1_ki = max`np1_blast = max`np1_infinito = si`n$t")
    [IO.File]::WriteAllText("$d\guion.txt", "A 7`nT 0`n$($Guion -replace ';',"`n")`nN 400`n")
    foreach ($f in 'prueba_city.txt','prueba_registro.txt','imagenes.bin') { if (Test-Path "$d\$f") { [IO.File]::Delete("$d\$f") } }
    $x = Start-Process "$q\PPSSPPWindows64.exe" -ArgumentList "`"$g\BT3CITY\EBOOT.PBP`"" -PassThru; $ini0 = Get-Date
    while (!(Test-Path "$d\prueba_city.txt") -and ((Get-Date) - $ini0).TotalSeconds -lt $Max -and !$x.HasExited) { Start-Sleep -Milliseconds 400 }
    Start-Sleep 3
    if (!$x.HasExited) { Stop-Process -Id $x.Id }; Start-Sleep 1
    foreach ($f in 'prueba_city.txt','prueba_registro.txt','imagenes.bin') { if (Test-Path "$d\$f") { Copy-Item "$d\$f" "$Salida\${Nombre}_$f" -Force } }
    "$Nombre $([int]((Get-Date) - $ini0).TotalSeconds) s, tiempos: $(Test-Path "$d\prueba_city.txt")"
} finally { [IO.Directory]::Delete("$d\data"); [IO.Directory]::Delete("$d\mods\Rendimiento") }
