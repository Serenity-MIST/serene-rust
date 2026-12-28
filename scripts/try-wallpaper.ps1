# Attaches a live wallpaper to our desktop the way Wallpaper Engine does it, five times, and logs what is seen when.
# For CI's throwaway Windows only.
param([Parameter(Mandatory)][string]$Installer, [Parameter(Mandatory)][string]$Shots)
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'this changes the whole system: it runs on a throwaway CI machine only' }
New-Item -ItemType Directory -Force $Shots | Out-Null
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -ReferencedAssemblies System.Drawing @'
using System; using System.Runtime.InteropServices; using System.Text;
public static class W {
 [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string t);
 [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr p, IntPtr a, string c, string t);
 [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
 [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
 [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr h, uint f);
 [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, int[] r);
 [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr h, uint f);
 [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr h);
 [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr h, IntPtr d);
 [DllImport("gdi32.dll")] static extern uint GetPixel(IntPtr d, int x, int y);
 public static string At(int x, int y) { var d = GetDC(IntPtr.Zero); var c = GetPixel(d, x, y); ReleaseDC(IntPtr.Zero, d); return c.ToString("X6"); }
 public static string Tree() { var s = new StringBuilder(); Walk(FindWindow("Progman", null), 0, s); return s.ToString(); }
 static void Walk(IntPtr h, int depth, StringBuilder o) {
  if (h == IntPtr.Zero || depth > 3) return;
  var c = new StringBuilder(64); var t = new StringBuilder(64); GetClassName(h, c, 64); GetWindowText(h, t, 64); var r = new int[4]; GetWindowRect(h, r);
  o.Append(' ', depth * 2).Append(h + " " + c + " '" + t + "' " + (IsWindowVisible(h) ? "shown " : "hidden ") + string.Join(",", r) + "\n");
  for (var k = GetWindow(h, 5); k != IntPtr.Zero; k = GetWindow(k, 2)) Walk(k, depth + 1, o); }
}
'@
function Shot([string]$name) {
    $b = [System.Windows.Forms.SystemInformation]::VirtualScreen; $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height; $g = [System.Drawing.Graphics]::FromImage($bmp)
    try { $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size); $bmp.Save((Join-Path (Resolve-Path $Shots) "$name.png")) } catch { } finally { $g.Dispose(); $bmp.Dispose() }
}
# not -Wait: that waits for the taskbar too, which the installer starts
$i = Start-Process (Resolve-Path $Installer).Path -ArgumentList 'install', 'all', '--yes' -PassThru
if (-not $i.WaitForExit(300000)) { throw 'the installer does not end' }
Start-Sleep 15
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 1
# the wallpaper program is taken out of try-install.ps1: both try the same one
$text = Get-Content "$PSScriptRoot\try-install.ps1" -Raw
$live = Join-Path $env:RUNNER_TEMP 'live.ps1'
Set-Content $live ([regex]::Match($text, "(?s)Set-Content \`$live @'\r?\n(.*?)\r?\n'@").Groups[1].Value)
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds; $bad = 0
foreach ($n in 1..5) {
    Remove-Item "$env:RUNNER_TEMP\live.txt" -ErrorAction SilentlyContinue
    $p = Start-Process powershell -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $live
    $t = [Diagnostics.Stopwatch]::StartNew(); $was = ''; $seen = $false
    while ($t.Elapsed.TotalSeconds -lt 20) {
        $now = "pixel $([W]::At($b.Width / 2, 150)) bar $([W]::At($b.Width / 2, $b.Height - 20)) script $(Test-Path "$env:RUNNER_TEMP\live.txt")"
        if ($now -ne $was) { Write-Host ("{0}: {1:n1} s {2}" -f $n, $t.Elapsed.TotalSeconds, $now); $was = $now }
        if (-not $seen -and $now -match 'pixel 00[89]' ) { $seen = $true; $t0 = $t.Elapsed.TotalSeconds }
        if ($seen -and $t.Elapsed.TotalSeconds -gt $t0 + 3) { break }
        Start-Sleep -Milliseconds 300
    }
    Shot "live-$n"; if (-not $seen) { $bad++ }
    if ($n -eq 1 -or -not $seen) { Write-Host ([W]::Tree()) }
    Stop-Process $p -Force -ErrorAction SilentlyContinue; Start-Sleep 3
}
Write-Host "not shown: $bad of 5"; exit $bad
