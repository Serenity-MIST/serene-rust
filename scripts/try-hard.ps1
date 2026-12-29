# What a desk is like in real life: another resolution and scale, a second monitor that comes and goes, waking from sleep, a full
# disk. For CI's throwaway Windows only (branch `try`).
param([Parameter(Mandatory)][string]$Installer, [Parameter(Mandatory)][string]$Shots)
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'this changes the whole system: it runs on a throwaway CI machine only' }
New-Item -ItemType Directory -Force $Shots | Out-Null
$Installer = (Resolve-Path $Installer).Path; $Shots = (Resolve-Path $Shots).Path
$script:bad = @()
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Collections.Generic; using System.Runtime.InteropServices; using System.Text;
public static class H {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] public struct DEVMODE {
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string name; public ushort spec, drv, size, extra; public uint fields; public int x, y; public uint orient, fixedOut;
    public short color, duplex, yres, tt, collate; [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string form; public ushort log; public uint bpp, w, h, flags, hz, a, b, c, d, e, f, g, i; }
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] public struct DD { public int cb; [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string name;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)] public string text; public int state; [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)] public string id, key; }
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool EnumDisplayDevices(string d, uint i, ref DD dd, uint f);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool EnumDisplaySettings(string d, int i, ref DEVMODE m);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int ChangeDisplaySettingsEx(string d, ref DEVMODE m, IntPtr h, uint f, IntPtr l);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);
  [DllImport("user32.dll")] static extern int GetDisplayConfigBufferSizes(uint f, out uint p, out uint m);
  [DllImport("user32.dll")] static extern int QueryDisplayConfig(uint f, ref uint p, byte[] ps, ref uint m, byte[] ms, IntPtr t);
  [DllImport("user32.dll")] static extern int DisplayConfigGetDeviceInfo(int[] h);
  [DllImport("user32.dll")] static extern int DisplayConfigSetDeviceInfo(int[] h);
  [DllImport("user32.dll")] public static extern int SetDisplayConfig(uint a, IntPtr b, uint c, IntPtr d, uint f);
  delegate bool MonProc(IntPtr m, IntPtr dc, ref RECT r, IntPtr l); delegate bool WndProc(IntPtr h, IntPtr l);
  public struct RECT { public int l, t, r, b; }
  [DllImport("user32.dll")] static extern bool EnumDisplayMonitors(IntPtr dc, IntPtr c, MonProc p, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(WndProc p, IntPtr l);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out int pid);
  [DllImport("shcore.dll")] static extern int GetDpiForMonitor(IntPtr m, int t, out uint x, out uint y);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool GetMonitorInfo(IntPtr m, int[] i);
  [DllImport("user32.dll")] static extern bool SendNotifyMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
  [DllImport("user32.dll")] static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, IntPtr l, uint f, uint t, out IntPtr r);
  public static void Click(int x, int y) { SetCursorPos(x, y); System.Threading.Thread.Sleep(150); mouse_event(2, 0, 0, 0, UIntPtr.Zero); mouse_event(4, 0, 0, 0, UIntPtr.Zero); }
  public static int Mode(string d, uint w, uint h) { var m = new DEVMODE(); m.size = (ushort)Marshal.SizeOf(m); if (!EnumDisplaySettings(d, -1, ref m)) return -99; m.w = w; m.h = h; m.fields = 0x180000; return ChangeDisplaySettingsEx(d, ref m, IntPtr.Zero, 1, IntPtr.Zero); }
  public static string[] Devices() { var l = new List<string>(); for (uint i = 0; ; i++) { var d = new DD(); d.cb = Marshal.SizeOf(d); if (!EnumDisplayDevices(null, i, ref d, 0)) break; l.Add(d.name + "|" + d.text + "|" + d.state); } return l.ToArray(); }
  // left,top,right,bottom of each monitor, of its work area, and its scale
  public static string[] Monitors() { var l = new List<string>(); EnumDisplayMonitors(IntPtr.Zero, IntPtr.Zero, (IntPtr m, IntPtr dc, ref RECT r, IntPtr x) => { var i = new int[10]; i[0] = 40; GetMonitorInfo(m, i); uint a, b; GetDpiForMonitor(m, 0, out a, out b);
    l.Add(string.Format("{0},{1},{2},{3} work {4},{5},{6},{7} dpi {8}", i[1], i[2], i[3], i[4], i[5], i[6], i[7], i[8], a)); return true; }, IntPtr.Zero); return l.ToArray(); }
  // the shown windows of one program: class left,top,right,bottom
  public static string[] Windows(int[] pids) { var l = new List<string>(); EnumWindows((h, x) => { int p; GetWindowThreadProcessId(h, out p); if (Array.IndexOf(pids, p) < 0 || !IsWindowVisible(h)) return true; RECT r; GetWindowRect(h, out r); if (r.r - r.l < 3 || r.b - r.t < 3) return true; var s = new StringBuilder(80); GetClassName(h, s, 80);
    l.Add(string.Format("{0} {1},{2},{3},{4}", s, r.l, r.t, r.r, r.b)); return true; }, IntPtr.Zero); return l.ToArray(); }
  // the scale of every monitor, in steps from the recommended one; returns what Windows answered
  public static string Scale(int step) { uint p, m; GetDisplayConfigBufferSizes(2, out p, out m); var ps = new byte[p * 72]; var ms = new byte[m * 64]; int rc = QueryDisplayConfig(2, ref p, ps, ref m, ms, IntPtr.Zero); var o = "query " + rc;
    for (int i = 0; i < p; i++) { int lo = BitConverter.ToInt32(ps, i * 72), hi = BitConverter.ToInt32(ps, i * 72 + 4), id = BitConverter.ToInt32(ps, i * 72 + 8);
      var g = new int[] { -3, 32, lo, hi, id, 0, 0, 0 }; int a = DisplayConfigGetDeviceInfo(g); var s = new int[] { -4, 24, lo, hi, id, Math.Min(step, g[7]) }; int b = DisplayConfigSetDeviceInfo(s); o += string.Format("; steps {0}..{1} now {2} ({3}), set {4}", g[5], g[7], g[6], a, b); } return o; }
  public static void Tell(uint m, int w) { SendNotifyMessage((IntPtr)0xffff, m, (IntPtr)w, IntPtr.Zero); }
  // false when a window of the program does not answer within 3 s
  public static bool Answers(int[] pids) { bool ok = true; EnumWindows((h, x) => { int p; GetWindowThreadProcessId(h, out p); if (Array.IndexOf(pids, p) < 0) return true; IntPtr r; if (SendMessageTimeout(h, 0, IntPtr.Zero, IntPtr.Zero, 2, 3000, out r) == IntPtr.Zero) ok = false; return true; }, IntPtr.Zero); return ok; }
}
'@
[H]::SetProcessDpiAwarenessContext([IntPtr]-4) | Out-Null
function Expect([string]$what, [bool]$ok) { Write-Host ("{0}  {1}" -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what); if (-not $ok) { $script:bad += $what } }
function Rects { [H]::Monitors() | ForEach-Object { $n = [regex]::Matches($_, '-?\d+') | ForEach-Object { [int]$_.Value }; [pscustomobject]@{ L = $n[0]; T = $n[1]; R = $n[2]; B = $n[3]; WB = $n[7]; Dpi = $n[8] } } }
function Shot([string]$name) {
    $m = @(Rects); $l = ($m.L | Measure-Object -Minimum).Minimum; $t = ($m.T | Measure-Object -Minimum).Minimum
    $bmp = New-Object System.Drawing.Bitmap ((($m.R | Measure-Object -Maximum).Maximum - $l)), ((($m.B | Measure-Object -Maximum).Maximum - $t)); $g = [System.Drawing.Graphics]::FromImage($bmp)
    try { $g.CopyFromScreen($l, $t, 0, 0, $bmp.Size); $bmp.Save("$Shots\$name.png") } catch { Write-Host "no picture ${name}: $_" } finally { $g.Dispose(); $bmp.Dispose() }
}
function Ids([string]$n) { [int[]]@((Get-Process $n -ErrorAction SilentlyContinue).Id) }
$start = @{}
# After every change: the same programs still run and answer, each monitor has a bar on its lower edge that the work area leaves free, the desktop covers all.
function Fine([string]$when) {
    Write-Host "-- $when"; [H]::Monitors() | ForEach-Object { Write-Host "   monitor $_" }
    $bars = [H]::Windows((Ids serenebar)); $desk = [H]::Windows((Ids serene-desktop)); ($bars + $desk) | ForEach-Object { Write-Host "   $_" }
    foreach ($p in 'serenebar', 'serene-desktop') { $i = Ids $p; Expect "${when}: $p did not end" ("$i" -eq $start[$p]); Expect "${when}: $p answers" ([H]::Answers($i)) }
    $m = @(Rects)
    foreach ($r in $m) {
        $on = @($bars | Where-Object { $n = [regex]::Matches(($_ -split ' ')[-1], '-?\d+') | ForEach-Object { [int]$_.Value }; $n[0] -eq $r.L -and $n[2] -eq $r.R -and [math]::Abs($n[3] - $r.B) -le 1 })
        Expect "${when}: a taskbar over the whole width of $($r.L),$($r.T)" ($on.Count -ge 1)
        Expect "${when}: windows leave it free there ($($r.B - $r.WB) px)" ($r.B - $r.WB -gt 20 -and $r.B - $r.WB -lt 120 * $r.Dpi / 96)
    }
    $l = ($m.L | Measure-Object -Minimum).Minimum; $t = ($m.T | Measure-Object -Minimum).Minimum; $x = ($m.R | Measure-Object -Maximum).Maximum; $b = ($m.B | Measure-Object -Maximum).Maximum
    Expect "${when}: the desktop covers everything" (@($desk | Where-Object { $_ -match " $l,$t,$x,$b$" }).Count -ge 1)
}
function Panels([string]$name) { # Start opens where it belongs
    $r = @(Rects)[0]; $k = $r.Dpi / 96
    [H]::Click($r.L + 26 * $k, $r.B - 24 * $k); Start-Sleep 3; Shot "$name-start"; [H]::Windows((Ids serenebar)) | ForEach-Object { Write-Host "   start: $_" }
    Expect "${name}: Start opens" (@([H]::Windows((Ids serenebar)) | Where-Object { $_ -match '^serenebar_fly' }).Count -ge 1); [H]::Click($r.L + 26 * $k, $r.B - 24 * $k); Start-Sleep 1
}

$p = Start-Process $Installer -ArgumentList 'install', 'all', '--yes' -PassThru -RedirectStandardOutput "$Shots\installer.out" -RedirectStandardError "$Shots\installer.err"; $null = $p.Handle
if (-not $p.WaitForExit(300000)) { $p.Kill(); Expect 'the install ends' $false }
Expect "the install succeeds ($($p.ExitCode))" ($p.ExitCode -eq 0)
Start-Sleep 20
foreach ($n in 'serenebar', 'serene-desktop') { $start[$n] = "$(Ids $n)" }
[H]::Devices() | ForEach-Object { Write-Host "device $_" }
$main = ([H]::Devices() | Where-Object { [int]($_ -split '\|')[2] -band 4 } | Select-Object -First 1).Split('|')[0]
Fine 'at first'; Shot '01-first'

Write-Host "`nresolution: $([H]::Mode($main, 1366, 768))"; Start-Sleep 5; Fine 'small screen'; Shot '02-1366'
Write-Host "`nresolution: $([H]::Mode($main, 1920, 1080))"; Start-Sleep 5; Fine 'big screen'; Shot '03-1920'
foreach ($s in 2, 0) { Write-Host "`nscale: $([H]::Scale($s))"; Start-Sleep 6; Fine "scale step $s"; Shot "04-scale-$s"; Panels "04-scale-$s" }

# a second monitor: a driver for one that is not there (amyuni's, signed)
try {
    $zip = "$env:RUNNER_TEMP\usbmmidd.zip"; Invoke-WebRequest 'https://www.amyuni.com/downloads/usbmmidd_v2.zip' -OutFile $zip -UseBasicParsing; Write-Host "driver $((Get-FileHash $zip).Hash)"
    Expand-Archive $zip "$env:RUNNER_TEMP\idd" -Force; $d = (Get-ChildItem "$env:RUNNER_TEMP\idd" -Recurse -Filter deviceinstaller64.exe).DirectoryName
    $sig = Get-AuthenticodeSignature (Get-ChildItem $d -Recurse -Filter '*.cat' | Select-Object -First 1).FullName; Write-Host "signed: $($sig.Status) $($sig.SignerCertificate.Subject)"
    if ($sig.Status -ne 'Valid') { throw 'the driver is not signed' }
    Push-Location $d
    & .\deviceinstaller64.exe install usbmmidd.inf usbmmidd; & .\deviceinstaller64.exe enableidd 1; Start-Sleep 6
    [H]::SetDisplayConfig(0, [IntPtr]::Zero, 0, [IntPtr]::Zero, 0x84) | Out-Null; Start-Sleep 6 # extend
    $two = @(Rects).Count; Write-Host "monitors: $two"
    if ($two -lt 2) { Write-Host 'no second monitor on this machine: not tried' } else {
        Fine 'second monitor'; Shot '05-two'
        Write-Host "scale: $([H]::Scale(1))"; Start-Sleep 6; Fine 'two monitors, bigger scale'; Shot '06-two-scale'; Panels '06-two'; [H]::Scale(0) | Out-Null; Start-Sleep 4
        & .\deviceinstaller64.exe enableidd 0; Start-Sleep 8; Fine 'second monitor gone'; Shot '07-one-again'
        & .\deviceinstaller64.exe enableidd 1; Start-Sleep 8; Fine 'second monitor back'; Shot '08-two-again'
        & .\deviceinstaller64.exe enableidd 0; Start-Sleep 6
    }
    Pop-Location
} catch { Write-Host "no second monitor: $_" }

# asleep and awake again, three times: all that Windows tells a program about it
foreach ($i in 1..3) { [H]::Tell(0x218, 4); Start-Sleep 1; [H]::Tell(0x218, 0x12); [H]::Tell(0x218, 7); [H]::Tell(0x7E, 32); Start-Sleep 3 }
Fine 'awake again'; Panels '09-awake'

# a full disk: the settings stay, nothing ends, and with room again all goes on
$set = @(Get-ChildItem $env:APPDATA -File -Filter '*.txt') + @(Get-ChildItem "$env:APPDATA\Serene", "$env:APPDATA\Serene Files", "$env:ProgramData\Serene" -File -Recurse -ErrorAction SilentlyContinue | Where-Object { $_.Extension -in '.txt', '.json' }) | Where-Object Length -gt 0
$fill = @(); foreach ($unit in 1GB, 64MB, 1MB, 64KB, 4KB) { $free = (Get-PSDrive C).Free; $size = [math]::Floor($free / $unit) * $unit; if ($size -gt 0) { $f = "C:\fill-$unit.bin"; fsutil file createnew $f $size | Out-Null; $fill += $f } }
Write-Host "free: $((Get-PSDrive C).Free) bytes; $($set.Count) files of settings"
Start-Process "$env:ProgramFiles\serene-files\serene-files.exe" -ArgumentList '--set', 'show_hidden', 'true'; Start-Sleep 4
Panels '10-full'; Fine 'full disk'
$lost = @($set | Where-Object { -not (Test-Path $_.FullName) -or (Get-Item $_.FullName).Length -eq 0 }); $lost | ForEach-Object { Write-Host "   lost: $($_.FullName)" }
Expect 'full disk: no settings are lost' ($lost.Count -eq 0)
Expect 'full disk: nothing half written is left' (@(Get-ChildItem $env:APPDATA -File -Filter '*.tmp').Count -eq 0)
$fill | ForEach-Object { Remove-Item $_ -Force }
Start-Sleep 3; Fine 'room again'; Shot '11-room'
if ($script:bad) { Write-Host "`nFailed: $($script:bad -join '; ')"; exit 1 }
