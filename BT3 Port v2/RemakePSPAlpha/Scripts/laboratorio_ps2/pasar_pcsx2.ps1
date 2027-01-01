# Pasa las ranuras 2..9 preparadas por lab.py en una copia portátil de PCSX2 (nunca la del usuario) por PINE, y guarda cada una en su sitio.
#   .\pasar_pcsx2.ps1 -Pcsx2 <carpeta portátil> -Iso <iso> -Desde 2 -Hasta 9 -Segundos 9      Escrito por Claude.
param([string]$Pcsx2,[string]$Iso,[int]$Desde=2,[int]$Hasta=9,[int]$Segundos=9)
$ini = "$Pcsx2\inis\PCSX2.ini"
$t = Get-Content $ini
$t = $t -replace '^EnablePINE = .*','EnablePINE = true' -replace '^ConfirmShutdown = .*','ConfirmShutdown = false' -replace '^OutputMuted = .*','OutputMuted = true' -replace '^NominalScalar = .*','NominalScalar = 2'
$t | Set-Content $ini -Encoding utf8
function Pine([byte[]]$m) {
    $c = New-Object Net.Sockets.TcpClient('127.0.0.1',28011); $s = $c.GetStream(); $s.ReadTimeout = 15000
    $b = [BitConverter]::GetBytes([int]($m.Length + 4)) + $m; $s.Write($b,0,$b.Length)
    $r = New-Object byte[] 64; $n = $s.Read($r,0,64); $c.Close(); return ($r[0..($n-1)] -join ' ')
}
$base = Get-ChildItem "$Pcsx2\sstates\*.$('{0:d2}' -f $Desde).p2s" | Select-Object -First 1
$x = Start-Process "$Pcsx2\pcsx2-qt.exe" -ArgumentList "-batch","-fastboot","-statefile","`"$($base.FullName)`"","--","`"$Iso`"" -PassThru
try {
    $ok = $false
    for ($i = 0; $i -lt 40 -and !$ok; $i++) { Start-Sleep -Milliseconds 500; try { $e = Pine ([byte[]](15)); $ok = $true } catch {} }
    "PINE $ok ($e)"; Start-Sleep 4
    for ($k = $Desde; $k -le $Hasta; $k++) {
        $a = Pine ([byte[]](10,$k)); Start-Sleep $Segundos; $g = Pine ([byte[]](9,$k)); Start-Sleep -Milliseconds 1500
        "ranura $k carga ($a) guarda ($g)"
    }
} finally { if (!$x.HasExited) { Stop-Process -Id $x.Id } }
