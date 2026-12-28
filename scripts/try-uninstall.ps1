# What an uninstall leaves behind, looked at closely: pictures and window states over time. For CI's throwaway Windows only.
param([Parameter(Mandatory)][string]$Installer, [Parameter(Mandatory)][string]$Shots)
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
# a plain restart of Explorer first: does its taskbar come back by itself on this machine at all?
Stop-Process -Name explorer -Force; Start-Sleep 15; if (-not (Up explorer)) { Start-Process explorer }; Start-Sleep 10; Look '1-explorer-restarted'
Run @('install', 'all', '--yes') 420; Start-Sleep 20; Look '2-installed'; Ifeo | Tee-Object -Append (Join-Path $Shots 'look.txt')
Run @('rollback', '--yes') 300; Look '3-uninstalled'; Ifeo | Tee-Object -Append (Join-Path $Shots 'look.txt')
Start-Sleep 30; Look '4-later'
Stop-Process -Name explorer -Force; Start-Sleep 12; Look '5-explorer-killed'; if (-not (Up explorer)) { Start-Process explorer }; Start-Sleep 15; Look '6-explorer-again'
Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Level = 1, 2; StartTime = (Get-Date).AddMinutes(-20) } -ErrorAction SilentlyContinue | Select-Object -First 12 TimeCreated, ProviderName, Message | Format-List | Out-String | Set-Content (Join-Path $Shots 'errors.txt')
Copy-Item "$env:ProgramData\serene-setup\install.log" $Shots -ErrorAction SilentlyContinue
