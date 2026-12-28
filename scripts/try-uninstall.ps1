# What an uninstall leaves behind, looked at closely: pictures and window states over time. For CI's throwaway Windows only.
param([Parameter(Mandatory)][string]$Installer, [Parameter(Mandatory)][string]$Shots, [string]$Cure = 'desktop')
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'this changes the whole system: it runs on a throwaway CI machine only' }
New-Item -ItemType Directory -Force $Shots | Out-Null
$Installer = (Resolve-Path $Installer).Path
$script:bad = @()
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class K {
  [DllImport("user32.dll")] public static extern void keybd_event(byte k, byte s, uint f, UIntPtr e);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string t);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, int[] r);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out int v, int s);
  [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll")] public static extern IntPtr GetShellWindow();
  public delegate bool Each(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr p, Each e, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassName(IntPtr h, System.Text.StringBuilder b, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr p, IntPtr a, string c, string t);
  public static bool Drawn() { return FindWindowEx(FindWindow("Shell_TrayWnd", null), IntPtr.Zero, "Windows.UI.Composition.DesktopWindowContentBridge", null) != IntPtr.Zero; }
  public static string Look() {
    var h = FindWindow("Shell_TrayWnd", null); if (h == IntPtr.Zero) return "no taskbar window";
    int cloak; DwmGetWindowAttribute(h, 14, out cloak, 4); uint pid; GetWindowThreadProcessId(h, out pid); uint shell; GetWindowThreadProcessId(GetShellWindow(), out shell);
    var s = new System.Text.StringBuilder(Tray() + " cloaked=" + cloak + " ex=" + GetWindowLong(h, -20).ToString("x") + " style=" + GetWindowLong(h, -16).ToString("x") + " pid=" + pid + " shellpid=" + shell + "\n");
    EnumChildWindows(h, (c, l) => { var b = new System.Text.StringBuilder(99); GetClassName(c, b, 99); var r = new int[4]; GetWindowRect(c, r); s.Append("   " + b + " " + (IsWindowVisible(c) ? "v " : "- ") + string.Join(",", r) + "\n"); return true; }, IntPtr.Zero);
    return s.ToString();
  }
  public static string Tray() { var h = FindWindow("Shell_TrayWnd", null); if (h == IntPtr.Zero) return "none"; var r = new int[4]; GetWindowRect(h, r); return (IsWindowVisible(h) ? "shown " : "hidden ") + string.Join(",", r); }
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
  public static void Chord(params byte[] ks) {
    foreach (var k in ks) keybd_event(k, 0, 0, UIntPtr.Zero);
    System.Threading.Thread.Sleep(60);
    for (int i = ks.Length - 1; i >= 0; i--) keybd_event(ks[i], 0, 2, UIntPtr.Zero);
  }
  public static void Click(int x, int y) { SetCursorPos(x, y); System.Threading.Thread.Sleep(150); mouse_event(2, 0, 0, 0, UIntPtr.Zero); mouse_event(4, 0, 0, 0, UIntPtr.Zero); }
}
'@
function Shot([string]$name) {
    $b = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    try { $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size); $bmp.Save((Join-Path (Resolve-Path $Shots) "$name.png")) }
    catch { Write-Host "no picture ${name}: $_" } finally { $g.Dispose(); $bmp.Dispose() }
}
function Expect([string]$what, [bool]$ok) {
    Write-Host ("{0}  {1}" -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what)
    if (-not $ok) { $script:bad += $what }
}
function Run([string[]]$a, [int]$seconds) {
    $o = Join-Path $Shots 'installer.txt'
    $p = Start-Process $Installer -ArgumentList $a -PassThru -RedirectStandardOutput "$o.out" -RedirectStandardError "$o.err"
    if (-not $p.WaitForExit($seconds * 1000)) { $p.Kill(); Expect "'$a' ends in $seconds s" $false }
    Get-Content "$o.out", "$o.err" -ErrorAction SilentlyContinue | Tee-Object -Append $o
}
function Up([string]$n) { [bool](Get-Process $n -ErrorAction SilentlyContinue) }


function Look([string]$name) {
    Shot $name
    "=== $name $(Get-Date -Format HH:mm:ss)" | Tee-Object -Append (Join-Path $Shots 'look.txt')
    [K]::Look() | Tee-Object -Append (Join-Path $Shots 'look.txt')
    Get-Process explorer, StartMenuExperienceHost, ShellExperienceHost, SearchHost, ShellHost, serene* -ErrorAction SilentlyContinue | Format-Table ProcessName, Id, SessionId, StartTime -AutoSize | Out-String | Tee-Object -Append (Join-Path $Shots 'look.txt')
}
function Ifeo { foreach ($e in 'StartMenuExperienceHost.exe', 'SearchHost.exe', 'Widgets.exe', 'WidgetService.exe', 'taskmgr.exe') { "$e : $((Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\$e" -ErrorAction SilentlyContinue).Debugger)" } ; "AutoRestartShell $((Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon').AutoRestartShell)"; $b = (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StuckRects3' -ErrorAction SilentlyContinue).Settings; "StuckRects3 $(($b | ForEach-Object { $_.ToString('x2') }) -join ' ')" }
Look '0-before'; Ifeo | Tee-Object -Append (Join-Path $Shots 'look.txt')
Run @('install', 'all', '--yes') 420; Start-Sleep 20; Look '2-installed'; Ifeo | Tee-Object -Append (Join-Path $Shots 'look.txt')
# the uninstall, watched every second: which of Windows' own programs is there, since when, and is the taskbar drawn
$t0 = Get-Date
if ($Cure -eq 'desktop') { Stop-Process -Name serene-session, serene-desktop -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 500 }
$p = Start-Process $Installer -ArgumentList 'rollback', '--yes' -PassThru
$seen = @{}; $drawn = ''; $gone = $false; $cured = $false
while (((Get-Date) - $t0).TotalSeconds -lt 75) {
    $now = [int]((Get-Date) - $t0).TotalSeconds
    foreach ($q in Get-Process explorer, sihost, StartMenuExperienceHost, SearchHost, ShellExperienceHost, ShellHost, serenebar, serene-session, serene-desktop -ErrorAction SilentlyContinue) { if (-not $seen[$q.Id]) { $seen[$q.Id] = $q.ProcessName; "$now s: + $($q.ProcessName) $($q.Id)" | ForEach-Object { Write-Host $_; $_ } | Add-Content -Encoding utf8 (Join-Path $Shots 'watch.txt') } }
    foreach ($id in @($seen.Keys)) { if ($seen[$id] -and -not (Get-Process -Id $id -ErrorAction SilentlyContinue)) { "$now s: - $($seen[$id]) $id" | ForEach-Object { Write-Host $_; $_ } | Add-Content -Encoding utf8 (Join-Path $Shots 'watch.txt'); $seen[$id] = '' } }
    $d = "$([K]::Tray()) drawn=$([K]::Drawn())"; if ($d -ne $drawn) { $drawn = $d; "$now s: taskbar $d" | ForEach-Object { Write-Host $_; $_ } | Add-Content -Encoding utf8 (Join-Path $Shots 'watch.txt') }
    # the cure, as soon as the bar is gone: before Explorer starts
    if (-not $cured -and -not (Up serenebar) -and $now -ge 1) {
        $cured = $true
        switch ($Cure) {
            'sihost' { Stop-Process -Name sihost -Force }
            'activate' { Start-Process 'shell:AppsFolder\Microsoft.Windows.StartMenuExperienceHost_cw5n1h2txyewy!App' }
            'register' { Add-AppxPackage -DisableDevelopmentMode -Register 'C:\Windows\SystemApps\Microsoft.Windows.StartMenuExperienceHost_cw5n1h2txyewy\AppxManifest.xml' -ErrorAction SilentlyContinue }
        }
        "$now s: cure $Cure done" | ForEach-Object { Write-Host $_; $_ } | Add-Content -Encoding utf8 (Join-Path $Shots 'watch.txt')
    }
    if ($p.HasExited -and -not $gone) { $gone = $true; "$now s: the uninstall ended" | ForEach-Object { Write-Host $_; $_ } | Add-Content -Encoding utf8 (Join-Path $Shots 'watch.txt') }
    Start-Sleep 1
}
Look '3-uninstalled'; Ifeo | Tee-Object -Append (Join-Path $Shots 'look.txt')
1..2 | ForEach-Object { [K]::Click(312, 744); Start-Sleep 5; Look "4-start-clicked-$_"; Start-Sleep 5 }
foreach ($l in 'Microsoft-Windows-TWinUI/Operational', 'Microsoft-Windows-AppModel-Runtime/Admin', 'Microsoft-Windows-Shell-Core/Operational', 'Microsoft-Windows-Immersive-Shell/Operational', 'Application', 'System') {
    "=== $l" | Add-Content (Join-Path $Shots 'errors.txt')
    Get-WinEvent -FilterHashtable @{ LogName = $l; StartTime = $t0 } -MaxEvents 400 -ErrorAction SilentlyContinue | Where-Object { $_.Level -in 1, 2, 3 -or $_.Message -match 'StartMenu' } | Select-Object -Last 40 | ForEach-Object { "$([int]($_.TimeCreated - $t0).TotalSeconds) s $($_.Id) $($_.Message -replace '\s+', ' ')" } | Add-Content (Join-Path $Shots 'errors.txt')
}
Copy-Item "$env:ProgramData\serene-setup\install.log" $Shots -ErrorAction SilentlyContinue
