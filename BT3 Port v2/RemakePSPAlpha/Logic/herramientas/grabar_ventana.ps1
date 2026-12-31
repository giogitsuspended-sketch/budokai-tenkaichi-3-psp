# Graba fotogramas de la ventana de un proceso (por defecto PCSX2) a PNG, para comparar secuencias con el port.
# Uso: grabar_ventana.ps1 -Segundos 8 -CadaMs 150 -Salida <carpeta> [-Proceso pcsx2-qt]
param([double]$Segundos = 8, [int]$CadaMs = 150, [string]$Salida, [string]$Proceso = "pcsx2-qt")
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Ventana {
  [StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Rt, B; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
}
"@
[Ventana]::SetProcessDPIAware() | Out-Null
$p = Get-Process $Proceso -ErrorAction Stop | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
$r = New-Object Ventana+R
[Ventana]::GetWindowRect($p.MainWindowHandle, [ref]$r) | Out-Null
$w = $r.Rt - $r.L; $h = $r.B - $r.T
New-Item -ItemType Directory -Force $Salida | Out-Null
$bmp = New-Object System.Drawing.Bitmap $w, $h
$g = [System.Drawing.Graphics]::FromImage($bmp)
$reloj = [Diagnostics.Stopwatch]::StartNew(); $n = 0
while ($reloj.Elapsed.TotalSeconds -lt $Segundos) {
    # PrintWindow (PW_RENDERFULLCONTENT): la ventana aunque otra la tape
    $dc = $g.GetHdc(); [Ventana]::PrintWindow($p.MainWindowHandle, $dc, 2) | Out-Null; $g.ReleaseHdc($dc)
    $n++
    $bmp.Save((Join-Path $Salida ("{0:D3}_{1:D5}ms.png" -f $n, [int]$reloj.Elapsed.TotalMilliseconds)), [System.Drawing.Imaging.ImageFormat]::Png)
    $resto = $n * $CadaMs - $reloj.ElapsedMilliseconds
    if ($resto -gt 0) { Start-Sleep -Milliseconds $resto }
}
"$n fotogramas -> $Salida"
