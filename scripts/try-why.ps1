# Watches what is in front while Start opens and while a "Save as" window is there. For CI's throwaway Windows only (branch `try`).
param([Parameter(Mandatory)][string]$Installer, [Parameter(Mandatory)][string]$Shots)
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'this changes the whole system: it runs on a throwaway CI machine only' }
New-Item -ItemType Directory -Force $Shots | Out-Null; $Shots = (Resolve-Path $Shots).Path; $Installer = (Resolve-Path $Installer).Path
Add-Type @'
using System; using System.Text; using System.Diagnostics; using System.Runtime.InteropServices; using System.Collections.Generic;
public static class Y {
  [StructLayout(LayoutKind.Sequential)] public struct CD { public IntPtr id; public int n; public IntPtr p; }
  delegate bool E(IntPtr h, IntPtr l); public struct R { public int l, t, r, b; }
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out int p);
  [DllImport("user32.dll")] static extern bool EnumWindows(E e, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr h, E e, IntPtr l);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] static extern int GetDlgCtrlID(IntPtr h);
  [DllImport("user32.dll")] static extern IntPtr GetParent(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string t);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
  [DllImport("user32.dll")] static extern void keybd_event(byte k, byte s, uint f, UIntPtr e);
  public static void Front(IntPtr h) { keybd_event(0x12, 0, 0, UIntPtr.Zero); SetForegroundWindow(h); keybd_event(0x12, 0, 2, UIntPtr.Zero); }
  public static void Click(int x, int y) { SetCursorPos(x, y); System.Threading.Thread.Sleep(150); mouse_event(2, 0, 0, 0, UIntPtr.Zero); mouse_event(4, 0, 0, 0, UIntPtr.Zero); }
  public static string Name(IntPtr h) { if (h == IntPtr.Zero) return "none"; var c = new StringBuilder(80); GetClassName(h, c, 80); var t = new StringBuilder(80); GetWindowText(h, t, 80); int p; GetWindowThreadProcessId(h, out p); string n = "?"; try { n = Process.GetProcessById(p).ProcessName; } catch { } R r; GetWindowRect(h, out r); return string.Format("{0} [{1}] '{2}' {3},{4},{5},{6} id {7}", n, c, t, r.l, r.t, r.r, r.b, GetDlgCtrlID(h)); }
  public static string[] Shown(string who) { var l = new List<string>(); EnumWindows((h, x) => { if (IsWindowVisible(h)) { var n = Name(h); if (n.StartsWith(who)) l.Add(n); } return true; }, IntPtr.Zero); return l.ToArray(); }
  public static string[] All(string cls) { var l = new List<string>(); EnumWindows((h, x) => { var n = Name(h); if (n.Contains("[" + cls + "]")) l.Add((IsWindowVisible(h) ? "shown " : "hidden ") + n); return true; }, IntPtr.Zero); return l.ToArray(); }
  public static string[] Edits(IntPtr d) { var l = new List<string>(); EnumChildWindows(d, (h, x) => { var n = Name(h); if (n.Contains("[Edit]")) l.Add(n + " in " + Name(GetParent(h))); return true; }, IntPtr.Zero); return l.ToArray(); }
}
'@
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$s = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
function Shot($n) { $b = New-Object System.Drawing.Bitmap $s.Width, $s.Height; $g = [System.Drawing.Graphics]::FromImage($b); $g.CopyFromScreen(0, 0, 0, 0, $b.Size); $b.Save("$Shots\$n.png") }
function Watch([string]$what, [int]$n) { Write-Host "== $what"; $was = ''; foreach ($i in 1..$n) { $now = "front: $([Y]::Name([Y]::GetForegroundWindow()))`n      bar: " + (([Y]::Shown('serenebar')) -join "`n           "); if ($now -ne $was) { Write-Host ("{0,5} {1}" -f ($i * 100), $now); $was = $now }; Start-Sleep -Milliseconds 80 } }
$p = Start-Process $Installer -ArgumentList 'install', 'all', '--yes' -PassThru -RedirectStandardOutput "$Shots\i.out" -RedirectStandardError "$Shots\i.err"; $p.WaitForExit(300000) | Out-Null; Start-Sleep 25
Get-Process SystemPropertiesAdvanced, SystemPropertiesPerformance -ErrorAction SilentlyContinue | Stop-Process -Force
Get-Process WindowsTerminal, conhost -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | ForEach-Object { [Y]::ShowWindow($_.MainWindowHandle, 6) | Out-Null }; Start-Sleep 2
Watch 'before' 1; [Y]::Click(26, $s.Height - 24); Watch 'first click on Start' 40; Shot 'start-1'; [Y]::Click(26, $s.Height - 24); Watch 'second' 15; [Y]::Click(26, $s.Height - 24); Watch 'third' 25; Shot 'start-3'
[Y]::Click($s.Width / 2, 200); Watch 'the desktop' 10; [Y]::Click(26, $s.Height - 24); Watch 'after the desktop' 25; [Y]::Click($s.Width / 2, 200); Start-Sleep 1
Start-Process "$env:ProgramFiles\serene-files\serene-files.exe" -ArgumentList "`"$env:PUBLIC\Videos`""; Start-Sleep 6; [Y]::All('ArkeWindow') | ForEach-Object { Write-Host "arke: $_" }
& "$env:ProgramFiles\serene-files\serene-files.exe" --api '{"v":1,"cmd":"state","selection":false}' | Out-String | Write-Host
Set-Content "$env:RUNNER_TEMP\save.ps1" "Add-Type -AssemblyName System.Windows.Forms; `$d = New-Object System.Windows.Forms.SaveFileDialog; `$d.InitialDirectory = 'C:\Windows'; `$d.FileName = 'name.txt'; [void]`$d.ShowDialog()"
$a = Start-Process powershell -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-STA', '-ExecutionPolicy', 'Bypass', '-File', "$env:RUNNER_TEMP\save.ps1"; Watch 'Save as' 70
$d = [Y]::FindWindow('#32770', 'Save As'); [Y]::Edits($d) | ForEach-Object { Write-Host "edit: $_" }; [Y]::Front($d); Watch 'put in front' 40; [Y]::All('SereneDialogJump') | ForEach-Object { Write-Host "jump: $_" }; Shot 'save'
