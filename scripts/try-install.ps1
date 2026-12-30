# Installs Serene Shell on this machine, takes pictures of what it shows, then uninstalls it. For CI's throwaway Windows only.
param([Parameter(Mandatory)][string]$Installer, [Parameter(Mandatory)][string]$Shots, [switch]$Look, [switch]$Phone, [int]$Half) # Look: only the pictures of Start, the panel and a drag; Phone: only try-link.ps1; Half 1 or 2: half of it, two machines are done sooner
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
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr p, IntPtr a, string c, string t);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, string l, uint f, uint t, out IntPtr r);
  public static void ModeChanged() { IntPtr r; SendMessageTimeout((IntPtr)0xffff, 0x1A, IntPtr.Zero, "ImmersiveColorSet", 2, 3000, out r); }
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern uint RegisterWindowMessage(string s);
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  public static void StyleChanged() { PostMessage((IntPtr)0xffff, RegisterWindowMessage("SereneStyleChanged"), IntPtr.Zero, IntPtr.Zero); }
  public static void Close(string title) { var h = FindWindow(null, title); if (h != IntPtr.Zero) PostMessage(h, 0x10, IntPtr.Zero, IntPtr.Zero); }
  public static bool Drawn() { return FindWindowEx(FindWindow("Shell_TrayWnd", null), IntPtr.Zero, "Windows.UI.Composition.DesktopWindowContentBridge", null) != IntPtr.Zero; }
  public static string Tray() { var h = FindWindow("Shell_TrayWnd", null); if (h == IntPtr.Zero) return "none"; var r = new int[4]; GetWindowRect(h, r); return (IsWindowVisible(h) ? "shown " : "hidden ") + string.Join(",", r); }
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
  public static void Front(IntPtr h) { keybd_event(0x12, 0, 0, UIntPtr.Zero); SetForegroundWindow(h); keybd_event(0x12, 0, 2, UIntPtr.Zero); }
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
# What each program really takes: private = its own, working = with what it shares.
function Memory([string]$file) { Get-Process | Sort-Object ProcessName | Format-Table ProcessName, Id, @{ n = 'WorkingMB'; e = { [int]($_.WorkingSet64 / 1MB) } }, @{ n = 'PrivateMB'; e = { [int]($_.PrivateMemorySize64 / 1MB) } }, @{ n = 'CpuS'; e = { [math]::Round($_.CPU, 1) } } -AutoSize | Out-String | Set-Content (Join-Path $Shots $file) }
# No version may get heavier unnoticed: what a part may have of its own at most, in MB. A part that needs more needs a reason.
$most = @{ serenebar = 30; 'serene-desktop' = 25; 'serene-files' = 60; 'serene-index' = 90; serenekeys = 5; 'serene-link' = 10; 'serene-launcher' = 12; 'serene-session' = 8; 'view-bar-spotify' = 10 }
function Light([string]$when, [int]$all, [int]$bar = $most.serenebar) {
    $sum = 0
    foreach ($g in Get-Process | Where-Object { $most.ContainsKey($_.ProcessName) } | Group-Object ProcessName) {
        $mb = [int](($g.Group | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB); $sum += $mb; $may = if ($g.Name -eq 'serenebar') { $bar } else { $most[$g.Name] }
        Expect "${when}: $($g.Name) takes $mb MB of at most $may" ($mb -le $may)
    }
    Expect "${when}: all of ours take $sum MB of at most $all" ($sum -le $all)
}
function Up([string]$n) { [bool](Get-Process $n -ErrorAction SilentlyContinue) }

Shot '00-before'
Write-Host "Windows taskbar before: $([K]::Tray())"
$w = Start-Process $Installer -PassThru; Start-Sleep 6; Shot '00-installer'; Stop-Process $w -Force -ErrorAction SilentlyContinue; Start-Sleep 1
Run @('install', 'all', '--yes') 420
Start-Sleep 25
Get-Process WindowsTerminal, conhost -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | ForEach-Object { [K]::ShowWindow($_.MainWindowHandle, 6) | Out-Null }; Start-Sleep 2
Shot '01-desktop'
$pf = $env:ProgramFiles
foreach ($f in 'serenebar\serenebar.exe', 'serene-files\serene-files.exe', 'serene-desktop\serene-desktop.exe', 'serene-settings\serene-settings.exe', 'serenetasks\serene-tasks.exe') { Expect "$f is installed" (Test-Path "$pf\$f") }
foreach ($f in 'serenetools', 'serenephotos', 'serene-diskmap', 'serene-shortcuts', 'purge', 'debloat') { Expect "$f is not installed" (-not (Test-Path "$pf\$f")) }
Expect 'the taskbar runs' (Up serenebar)
Expect 'the desktop runs' (Up serene-desktop)
Memory 'processes.txt'; Light 'at rest' 140

# an icon is dragged over the desktop: what hangs on the pointer is no bigger than the icon, and the place it goes to is marked
function Drag {
    [K]::SetCursorPos(32, 96) | Out-Null; Start-Sleep -Milliseconds 300; [K]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 200
    foreach ($i in 1..24) { [K]::SetCursorPos(32 + $i * 10, 96 + $i * 18) | Out-Null; Start-Sleep -Milliseconds 40 }
    Start-Sleep 1; Shot '13-dragging'
    [K]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep 2; Shot '14-dropped'
}
$s = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
# the machine's own message about its paging file: it takes the focus, and lies where the icon is dragged
[K]::Close('System Properties'); Get-Process SystemPropertiesAdvanced, SystemPropertiesPerformance -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; Start-Sleep 1
# a click: our keyboard hook takes no notice of a Win key that a program presses
# The buttons are in the middle, so Start's place goes with their number: clicks from the left on the empty bar, until one meets it.
function Fly { $f = [K]::FindWindow('serenebar_fly', [NullString]::Value); if ($f -ne [IntPtr]::Zero -and [K]::IsWindowVisible($f)) { $f } }
function OpenStart { for ($x = [int]($s.Width / 2) - 220; $x -lt $s.Width / 2; $x += 14) { [K]::Click($x, $s.Height - 24); Start-Sleep -Milliseconds 700; if (Fly) { $script:startX = $x + 8; return } } }
OpenStart; Start-Sleep 4; Shot '02-start'; Expect 'the first click opens Start and it stays' ([bool](Fly)); [K]::Click($startX, $s.Height - 24); Start-Sleep 1
[K]::Click($s.Width - 130, $s.Height - 24); Start-Sleep 3; Shot '02-panel'; [K]::Click($s.Width / 2, 200); Start-Sleep 1
if ($Look) { Drag; return }
$filesExe = "$pf\serene-files\serene-files.exe"; $mode = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
# one pixel of the screen
Add-Type -ReferencedAssemblies System.Drawing @'
using System; using System.Runtime.InteropServices; using System.Diagnostics;
public static class T {
  [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr h);
  [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr h, IntPtr d);
  [DllImport("gdi32.dll")] static extern uint GetPixel(IntPtr d, int x, int y);
  public static uint At(int x, int y) { var d = GetDC(IntPtr.Zero); var c = GetPixel(d, x, y); ReleaseDC(IntPtr.Zero, d); return c; }
  public static double Until(int x, int y, uint not, Action go) { var w = Stopwatch.StartNew(); go(); while (At(x, y) == not && w.ElapsedMilliseconds < 5000) { } return w.Elapsed.TotalMilliseconds; }
}
'@
# the search window, with real keys
function Card { [K]::FindWindow('serene_launcher', [NullString]::Value) }
function Search([string]$text) {
    [K]::Chord(0x12, 0x20); Start-Sleep 2 # Alt+Space
    if (-not [K]::IsWindowVisible((Card))) { [K]::Chord(0x12, 0x20); Start-Sleep 2 }
    [K]::Chord(0x11, 0x41); if ($text) { [System.Windows.Forms.SendKeys]::SendWait($text) } else { [K]::Chord(0x2E) }
    Start-Sleep 3
}
function Away { foreach ($n in 1..2) { if ([K]::IsWindowVisible((Card))) { [K]::Chord(0x1B); Start-Sleep 1 } } }

if ($Phone) { . "$PSScriptRoot\try-link.ps1"; Link-End; if ($script:bad) { exit 1 }; return }
if ($Half -ne 2) { # ---- part 1: the windows one opens
Expect 'an accent was taken from the wallpaper' ([bool](Get-Content "$env:ProgramData\Serene\wallpaper-accent.txt" -ErrorAction SilentlyContinue))
Start-Process "$pf\serene-desktop\serene-desktop.exe" -ArgumentList 'C:\Windows'; Start-Sleep 12; Shot '03-files'
Expect 'folders open in Serene Files' (Up serene-files)
Memory 'processes-with-files.txt'; Light 'with a folder open' 200
Get-Process serene-files -ErrorAction SilentlyContinue | ForEach-Object { $_.CloseMainWindow() | Out-Null }; Start-Sleep 4
Expect 'Serene Files is gone after its last window' (-not (Up serene-files))
# the whole computer is searched through the search service: Serene Files has no index of its own then
Start-Process "$pf\serene-files\serene-files.exe" -ArgumentList '--search', 'notepad.exe'; Start-Sleep 10; Shot '03-search'
Get-Process serene-files -ErrorAction SilentlyContinue | ForEach-Object { $_.CloseMainWindow() | Out-Null }; Start-Sleep 2
# an option of the file manager, changed the way Settings does it: with no window open, and with one
$filesSet = "$env:APPDATA\Serene Files\settings.json"
Get-Process serene-files -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1
function Option([string]$value) { $p = Start-Process $filesExe -ArgumentList '--set', 'show_hidden', $value -PassThru; if (-not $p.WaitForExit(15000)) { $p.Kill(); return $false }; Start-Sleep 3; (Get-Content $filesSet -Raw | ConvertFrom-Json).show_hidden -eq ($value -eq 'true') }
Expect 'an option of the file manager is changed while it is closed' (Option 'true')
Start-Process $filesExe -ArgumentList 'C:\Windows'; Start-Sleep 6
Expect 'and while it is open' (Option 'false')
Get-Process serene-files -ErrorAction SilentlyContinue | Stop-Process -Force
# an earlier version started it at sign-in: such a start ends at once and takes its shortcut along
$link = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Startup\Serene Files.lnk"; Set-Content $link 'x'
Start-Process $filesExe -ArgumentList '--background'; Start-Sleep 5
Expect 'Serene Files does not stay in memory from sign-in' (-not (Up serene-files) -and -not (Test-Path $link))
# a file that no program is known for: the question which one to take is a window one can see
$odd = Join-Path $env:RUNNER_TEMP 'something.unknowntype'; Set-Content $odd 'text'
Start-Process "$pf\serene-desktop\serene-desktop.exe" -ArgumentList '--choose-app', "`"$odd`""; Start-Sleep 5; Shot '17-choose-app'
$ask = Get-Process serene-desktop -ErrorAction SilentlyContinue | Where-Object MainWindowTitle -eq 'Choose an app'
Expect 'asking which program opens a file shows a window' ([bool]$ask)
$ask | Stop-Process -Force
Start-Process taskmgr; Start-Sleep 6; Shot '04-tasks'
Expect 'Task Manager opens ours' (Up serene-tasks)
Get-Process serene-tasks -ErrorAction SilentlyContinue | Stop-Process -Force
# Windows' app mode is switched while Settings is open: it has to follow
Set-ItemProperty $mode AppsUseLightTheme 1 -Type DWord; [K]::ModeChanged()
Start-Process "$pf\serene-settings\serene-settings.exe"; Start-Sleep 6; Shot '05-settings-light'
Set-ItemProperty $mode AppsUseLightTheme 0 -Type DWord; [K]::ModeChanged(); Start-Sleep 3; Shot '05-settings-dark'
Expect 'Settings opens' (Up serene-settings)
Get-Process serene-settings -ErrorAction SilentlyContinue | Stop-Process -Force
foreach ($page in 'display', 'personal', 'wallpaper', 'files', 'about', 'health', 'phone', 'serenebar/taskbar', 'serenebar/position', 'serenebar/menu', 'defaultapps') {
    Start-Process "$pf\serene-settings\serene-settings.exe" $page; Start-Sleep 5; Shot "05-settings-$($page.Replace('/', '-'))"
    Get-Process serene-settings -ErrorAction SilentlyContinue | Stop-Process -Force
}
# PC care with something to find: a program that keeps the processor busy without a window
$busy = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile', '-Command', 'while (1) {}'
Start-Process "$pf\serene-settings\serene-settings.exe" 'care'; Start-Sleep 14; Shot '05-settings-care'
Expect 'the page PC care stays open while it measures' (Up serene-settings)
# the first finding put right, then taken back; what else is found moves the rows, so this is only told
$busy.Refresh(); $was = $busy.PriorityClass
[K]::Click(600, 375); Start-Sleep 14; Shot '05-settings-care-fixed'; $busy.Refresh(); $slow = $busy.PriorityClass
Start-Process "$pf\serene-settings\serene-settings.exe" 'fixes'; Start-Sleep 5; Shot '05-settings-fixes'
[K]::Click(600, 190); Start-Sleep 8; Shot '05-settings-fixes-undone'; $busy.Refresh()
"PC care: $was, put right $slow, undone $($busy.PriorityClass)"
$busy | Stop-Process -Force; Get-Process serene-settings -ErrorAction SilentlyContinue | Stop-Process -Force
$s = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
[K]::Click($s.Width - 60, $s.Height - 20); Start-Sleep 3; Shot '06-calendar'; [K]::Chord(0x1B); Start-Sleep 1

# how long from the click until it is on the screen
function Quick([string]$what, [int]$cx, [int]$px, [int]$py) {
    $all = foreach ($n in 1..6) {
        [K]::Click($s.Width / 2, 150); Start-Sleep -Milliseconds 900
        [K]::SetCursorPos($cx, $s.Height - 22) | Out-Null; Start-Sleep -Milliseconds 400
        $was = [T]::At($px, $py)
        [T]::Until($px, $py, $was, [Action]{ [K]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); [K]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero) })
        Start-Sleep -Milliseconds 500
    }
    [K]::Click($s.Width / 2, 150); Start-Sleep 1
    $line = "$what is on the screen after " + (($all | ForEach-Object { [int]$_ }) -join ', ') + ' ms'
    Write-Host $line; $line | Add-Content (Join-Path $Shots 'speed.txt')
    Expect "$what opens at once" (($all | Sort-Object)[2] -lt 200)
}
OpenStart; Start-Sleep 1; Quick 'Start' $startX ([int]($s.Width / 2)) ($s.Height - 160)
Quick 'the quick panel' ($s.Width - 130) ($s.Width - 120) ($s.Height - 120)
Quick 'the calendar' ($s.Width - 60) ($s.Width - 120) ($s.Height - 200)
Memory 'processes-after-use.txt'; Light 'after use' 200 45
# the same with a program drawn by GPUI, to compare with: the menu of an empty place in Serene Files
Start-Process $filesExe -ArgumentList "$env:PUBLIC\Videos"; Start-Sleep 5
$fw = (Get-Process serene-files -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1)
if ($fw) {
    [K]::ShowWindow($fw.MainWindowHandle, 3) | Out-Null; Start-Sleep 2; $x = [int]($s.Width * 0.6); $y = [int]($s.Height * 0.6)
    $all = foreach ($n in 1..6) {
        [K]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 500; $was = [T]::At($x + 60, $y + 12)
        [T]::Until($x + 60, $y + 12, $was, [Action]{ [K]::mouse_event(8, 0, 0, 0, [UIntPtr]::Zero); [K]::mouse_event(16, 0, 0, 0, [UIntPtr]::Zero) })
        Start-Sleep -Milliseconds 400; if ($n -eq 1) { Shot '19-gpui-menu' }; [K]::Chord(0x1B); Start-Sleep -Milliseconds 500
    }
    $line = 'to compare, a menu drawn by GPUI is on the screen after ' + (($all | ForEach-Object { [int]$_ }) -join ', ') + ' ms'; Write-Host $line; $line | Add-Content (Join-Path $Shots 'speed.txt')
}
Get-Process serene-files -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1

if (Test-Path phone-test\phone.exe) { . "$PSScriptRoot\try-link.ps1" }
. "$PSScriptRoot\try-search.ps1"
if (Test-Path phone-test\phone.exe) { Link-End }
} # ---- end of part 1
function Resting { try { [System.Threading.EventWaitHandle]::OpenExisting('Global\SereneFullScreen', 'Synchronize').Dispose(); $true } catch { $false } }
if ($Half -eq 1) { if ($script:bad) { Write-Host "`nFailed: $($script:bad -join '; ')"; exit 1 }; return }
# ---- part 2: living with it, and uninstalling
# Serene Files, unpinned once and pinned again, is there after the taskbar starts anew
$band = "$env:APPDATA\serenebar-taskband"; New-Item -ItemType Directory -Force "$band\pinned" | Out-Null
$l = (New-Object -ComObject WScript.Shell).CreateShortcut("$band\pinned\Serene Files (2).lnk"); $l.TargetPath = $filesExe; $l.Save()
[IO.File]::WriteAllText("$band\unpinned.txt", "serene:file-manager|`n")
Stop-Process -Name serenebar -Force; Start-Sleep 14; Shot '40-pinned-again'
Expect 'a file manager that was pinned again stays pinned' ("$(Get-Content "$band\pins.log" -Raw)" -like '*serene-files.exe*' -and "$(Get-Content "$band\unpinned.txt" -Raw)" -notlike '*file-manager*')
Write-Host "the pins: $(Get-Content "$band\pins.log" -Raw)"; Write-Host "unpinned: $(Get-Content "$band\unpinned.txt" -Raw)"
Drag

# "Save as" of any program: a click on the button under it goes to the folder that is open in Serene Files, and the name stays
$there = Join-Path $env:PUBLIC 'Jump here'; New-Item -ItemType Directory -Force $there | Out-Null
if ($Half -eq 2) { # the very first window shows the welcome page: that one is over before
    Start-Process $filesExe -ArgumentList 'C:\Windows'; Start-Sleep 8; Get-Process serene-files -ErrorAction SilentlyContinue | ForEach-Object { $_.CloseMainWindow() | Out-Null }; Start-Sleep 4; Get-Process serene-files -ErrorAction SilentlyContinue | Stop-Process -Force
}
Start-Process $filesExe -ArgumentList "`"$there`""; Start-Sleep 6
$save = Join-Path $env:RUNNER_TEMP 'save.ps1'; $saved = Join-Path $env:RUNNER_TEMP 'saved.txt'
Set-Content $save "Add-Type -AssemblyName System.Windows.Forms; `$d = New-Object System.Windows.Forms.SaveFileDialog; `$d.InitialDirectory = 'C:\Windows'; `$d.FileName = 'name.txt'; [void]`$d.ShowDialog(); `$d.FileName | Set-Content '$saved'"
$asks = Start-Process powershell -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-STA', '-ExecutionPolicy', 'Bypass', '-File', $save; Start-Sleep 7
$dlg = [K]::FindWindow('#32770', 'Save As'); [K]::Front($dlg); Start-Sleep 3
$jump = [K]::FindWindow('SereneDialogJump', [NullString]::Value); $r = New-Object int[] 4; [K]::GetWindowRect($jump, $r) | Out-Null; Shot '20-dialog-jump'
Expect 'a "Save as" window offers the folder open in Serene Files' ($jump -ne [IntPtr]::Zero -and [K]::IsWindowVisible($jump))
[K]::Click(($r[0] + $r[2]) / 2, ($r[1] + $r[3]) / 2); Start-Sleep 4; Shot '20-dialog-jumped'; [K]::Chord(0x0D); Start-Sleep 3
Expect 'and a click goes there with the name kept' ((Get-Content $saved -ErrorAction SilentlyContinue) -eq (Join-Path $there 'name.txt'))
Stop-Process $asks -Force -ErrorAction SilentlyContinue; Get-Process serene-files -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1

# Windows is switched to light and back: Start and the panel go with it
$was = (Get-ItemProperty $mode -ErrorAction SilentlyContinue).AppsUseLightTheme
function Ground { $r = New-Object int[] 4; [K]::GetWindowRect((Fly), $r) | Out-Null; $c = [T]::At($r[0] + 14, [int](($r[1] + $r[3]) / 2)); $c -band 0xFF }
foreach ($light in 1, 0) {
    $name = ('dark', 'light')[$light]
    Set-ItemProperty $mode AppsUseLightTheme $light -Type DWord; [K]::ModeChanged(); Start-Sleep 4
    OpenStart; Start-Sleep 2; Shot "18-$name-start"; $g = if (Fly) { Ground } else { -1 }; [K]::Click($startX, $s.Height - 24); Start-Sleep 1
    Expect "Start is $name when Windows is ($g)" $(if ($light) { $g -gt 200 } else { $g -ge 0 -and $g -lt 80 })
    [K]::Click($s.Width - 130, $s.Height - 24); Start-Sleep 3; Shot "18-$name-panel"; [K]::Click($s.Width / 2, 150); Start-Sleep 1
}
if ($null -ne $was) { Set-ItemProperty $mode AppsUseLightTheme $was -Type DWord } else { Remove-ItemProperty $mode AppsUseLightTheme -ErrorAction SilentlyContinue }
[K]::ModeChanged(); Start-Sleep 4

# a pin of ours is there again after Explorer ran, as it does for a moment at every sign-in
$band = "$env:APPDATA\serenebar-taskband"; $theirs = "$env:APPDATA\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar"
New-Item -ItemType Directory -Force "$band\pinned", $theirs | Out-Null
$sh = New-Object -ComObject WScript.Shell
foreach ($l in @("$band\pinned\Write.lnk", "$env:SystemRoot\System32\charmap.exe"), @("$theirs\Theirs.lnk", "$env:SystemRoot\System32\eudcedit.exe")) { $k = $sh.CreateShortcut($l[0]); $k.TargetPath = $l[1]; $k.Save() }
Start-Process explorer; Start-Sleep 12
Write-Host "in Windows' own folder after Explorer ran: $((Get-ChildItem $theirs).Name -join ', ')"
Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue # its window would lie over the live wallpaper below
Stop-Process -Name serenebar -Force; Start-Sleep 14
Expect 'a pinned app is still pinned after a restart' ((Get-Content "$band\pins.log" -Raw) -match 'charmap')
$story = Get-Content "$env:LOCALAPPDATA\Serene\story.log" -Raw -ErrorAction SilentlyContinue; Set-Content (Join-Path $Shots 'story.txt') $story
Expect 'the log tells of every start and of the pins' ($story -match 'taskbar: starts' -and $story -match 'desktop: starts' -and $story -match 'pins: read: ours: [^;]*Write')
Remove-Item "$band\pinned\Write.lnk", "$theirs\Theirs.lnk" -ErrorAction SilentlyContinue

# a program that changes its own icon while it runs, as a music player with themes does: the taskbar follows
$app = Join-Path $env:RUNNER_TEMP 'icon.ps1'
Set-Content $app @'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
function Plain([string]$c) { $b = New-Object System.Drawing.Bitmap 32, 32; $g = [System.Drawing.Graphics]::FromImage($b); $g.Clear($c); [System.Drawing.Icon]::FromHandle($b.GetHicon()) }
$f = New-Object System.Windows.Forms.Form; $f.Text = 'Icon'; $f.Icon = Plain 'Magenta'; $f.Add_Shown({ $f.WindowState = 'Minimized'; $f.WindowState = 'Normal' })
$next = "$PSCommandPath.next"; $t = New-Object System.Windows.Forms.Timer; $t.Interval = 200; $t.Add_Tick({ if (Test-Path $next) { $t.Stop(); $f.Icon = Plain 'Lime' } }); $t.Start()
[System.Windows.Forms.Application]::Run($f)
'@
function OnBar([string]$color) {
    $b = New-Object System.Drawing.Bitmap $s.Width, 40; $g = [System.Drawing.Graphics]::FromImage($b)
    $g.CopyFromScreen(0, $s.Height - 40, 0, 0, $b.Size); $want = [System.Drawing.Color]::FromName($color); $n = 0
    for ($x = 0; $x -lt $b.Width; $x += 2) { foreach ($y in 16, 20, 24) { $c = $b.GetPixel($x, $y); if ([math]::Abs($c.R - $want.R) + [math]::Abs($c.G - $want.G) + [math]::Abs($c.B - $want.B) -lt 60) { $n++ } } }
    $n -ge 12
}
Remove-Item "$app.next" -ErrorAction SilentlyContinue
$own = Start-Process powershell -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $app
$end = (Get-Date).AddSeconds(20); while ((Get-Date) -lt $end -and -not ($first = OnBar 'Magenta')) { Start-Sleep -Milliseconds 300 }
Expect 'the taskbar shows the icon a program gave its window' $first; Shot '16-own-icon'
Set-Content "$app.next" '' # only now the other one, however long the program took to start
$end = (Get-Date).AddSeconds(14); while ((Get-Date) -lt $end -and -not ($then = OnBar 'Lime')) { Start-Sleep -Milliseconds 300 }
Expect 'and the new one when the program changes it' $then; Shot '16-own-icon-changed'
Stop-Process $own -Force -ErrorAction SilentlyContinue; Start-Sleep 2

# a live wallpaper, attached the way Wallpaper Engine does it: ask "Progman" for a window behind the icons and draw in there
$live = Join-Path $env:RUNNER_TEMP 'live.ps1'
Set-Content $live @'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type 'using System; using System.Runtime.InteropServices; public static class W {
 [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string t);
 [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr p, IntPtr a, string c, string t);
 [DllImport("user32.dll")] public static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, IntPtr l, uint f, uint t, out IntPtr r);
 [DllImport("user32.dll")] public static extern IntPtr SetParent(IntPtr c, IntPtr p);
 [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int t, bool r); }'
$none = [NullString]::Value # a plain $null arrives as an empty title
$p = [W]::FindWindow('Progman', $none); $r = [IntPtr]::Zero
[void][W]::SendMessageTimeout($p, 0x052C, [IntPtr]0xD, [IntPtr]1, 0, 1000, [ref]$r)
$w = [W]::FindWindowEx($p, [IntPtr]::Zero, 'WorkerW', $none)
"Progman $p, WorkerW $w" | Set-Content "$env:RUNNER_TEMP\live.txt"
$f = New-Object System.Windows.Forms.Form
$f.FormBorderStyle = 'None'; $f.ShowInTaskbar = $false; $f.BackColor = 'DarkOrange'
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$f.Add_Shown({ [void][W]::SetParent($f.Handle, $w); [void][W]::MoveWindow($f.Handle, 0, 0, $b.Width, $b.Height, $true) })
[System.Windows.Forms.Application]::Run($f)
'@
function Orange([int]$x, [int]$y) { $c = [T]::At($x, $y); ($c -band 0xFF) -gt 250 -and [math]::Abs((($c -shr 8) -band 0xFF) - 140) -lt 4 -and (($c -shr 16) -band 0xFF) -lt 4 } # the compositor rounds
Get-Process SystemPropertiesAdvanced, SystemPropertiesPerformance -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
$wall = Start-Process powershell -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $live
Start-Sleep 9; Shot '11-live-wallpaper'
Write-Host (Get-Content "$env:RUNNER_TEMP\live.txt" -ErrorAction SilentlyContinue)
Expect 'a live wallpaper shows on the desktop' (Orange ($s.Width / 2) 150)
$icon = 0; foreach ($x in 8..58) { if (-not (Orange $x 32)) { $icon++ } }
Expect 'the icons stay in front of it' ($icon -gt 8 -and $icon -lt 48)
$bar = 0; foreach ($x in 0..100) { if (-not (Orange ([int]($s.Width / 2) - 200 + $x * 4) ($s.Height - 24))) { $bar++ } }
Expect 'the taskbar stays with a live wallpaper' ($bar -gt 12)
Expect 'a live wallpaper is not taken for a game' (-not (Resting))
Stop-Process $wall -Force -ErrorAction SilentlyContinue; Start-Sleep 4; Shot '12-after-live-wallpaper'
Expect 'the usual wallpaper is back after it' (-not (Orange ($s.Width / 2) 150))

# what dies comes back by itself
foreach ($n in 'serenebar', 'serene-desktop') {
    $old = @((Get-Process $n -ErrorAction SilentlyContinue).Id)
    Stop-Process -Name $n -Force -ErrorAction SilentlyContinue
    $w = [Diagnostics.Stopwatch]::StartNew(); $back = $false
    while ($w.Elapsed.TotalSeconds -lt 30 -and -not $back) { Start-Sleep -Milliseconds 200; $back = [bool](Get-Process $n -ErrorAction SilentlyContinue | Where-Object Id -notin $old) }
    Write-Host ("$n was back after {0:n1} s" -f $w.Elapsed.TotalSeconds)
    Expect "$n comes back after a crash" ($back -and $w.Elapsed.TotalSeconds -lt 12)
}
Start-Sleep 5; Shot '10-after-crash'

# a full screen window, as a game has: our taskbar goes, the file index is told to rest, and both end with it
Expect 'nothing rests on the desktop' (-not (Resting))
$game = Start-Process powershell -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-Command', "Add-Type -AssemblyName System.Windows.Forms, System.Drawing; `$f = New-Object System.Windows.Forms.Form; `$f.FormBorderStyle = 'None'; `$f.BackColor = 'DarkGreen'; `$f.StartPosition = 'Manual'; `$f.Bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds; `$f.TopMost = `$true; `$f.Add_Shown({ `$f.Activate() }); [System.Windows.Forms.Application]::Run(`$f)"
Start-Sleep 7; [K]::Click($s.Width / 2, $s.Height / 2); Start-Sleep 3; Shot '08-fullscreen'
$cpu = (Get-Process serenebar, serene-desktop, serene-index, serene-launcher, serene-session, serenekeys -ErrorAction SilentlyContinue | Measure-Object CPU -Sum).Sum
Expect 'the file index rests during a full screen window' (Resting)
Start-Sleep 20
$used = (Get-Process serenebar, serene-desktop, serene-index, serene-launcher, serene-session, serenekeys -ErrorAction SilentlyContinue | Measure-Object CPU -Sum).Sum - $cpu
Write-Host ("our programs used {0:n2} s of processor time in 20 s behind a full screen window" -f $used)
Expect 'our programs are quiet behind a full screen window' ($used -lt 0.6)
Stop-Process $game -Force; Start-Sleep 4; Shot '09-after-fullscreen'
Expect 'the rest is over with it' (-not (Resting))

# a part is started anew, and "Rest Serene" lets the others rest as a game does
$old = "$((Get-Process serenekeys).Id)"; Run @('part', 'restart', 'serenekeys') 60
Expect 'a part is started anew from the health page' ((Up serenekeys) -and "$((Get-Process serenekeys).Id)" -ne $old)
New-Item 'HKCU:\Software\Serene\Rest' -Force | Out-Null; [K]::StyleChanged(); Start-Sleep 3; Expect 'Serene rests when it is told to' (Resting)
Remove-Item 'HKCU:\Software\Serene\Rest'; [K]::StyleChanged(); Start-Sleep 3; Expect 'and works again afterwards' (-not (Resting))

# each switch for a part of Windows, on and off again
$ifeo = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options'
function Blocked([string]$exe) { [bool](Get-ItemProperty "$ifeo\$exe" -Name Debugger -ErrorAction SilentlyContinue) }
foreach ($part in @(@('start', 'StartMenuExperienceHost.exe'), @('search', 'SearchHost.exe'), @('widgets', 'Widgets.exe'), @('phonelink', 'PhoneExperienceHost.exe'), @('taskmanager', 'taskmgr.exe'))) {
    $was = Blocked $part[1]
    Run @('windows', $part[0], 'on') 60; Expect "Windows' $($part[0]) comes back on" (-not (Blocked $part[1]))
    Run @('windows', $part[0], 'off') 60; Expect "Windows' $($part[0]) goes off" (Blocked $part[1])
    if (-not $was) { Run @('windows', $part[0], 'on') 60 }
}

Copy-Item "$env:ProgramData\serene-setup\install.log" $Shots -ErrorAction SilentlyContinue
Copy-Item "$env:LOCALAPPDATA\Serene Files\*.log" $Shots -ErrorAction SilentlyContinue
# Serene Files made itself the program for folders (its setting writes this): Windows has to have them back afterwards
$verb = 'HKCU:\Software\Classes\Folder\shell\open\command'
New-Item $verb -Force | Out-Null; Set-ItemProperty $verb '(default)' "`"$pf\serene-files\serene-files.exe`" `"%1`""; Set-ItemProperty $verb DelegateExecute ''
Run @('rollback', '--yes') 300
Expect 'folders open in Windows again' (-not (Test-Path $verb) -or (Get-ItemProperty $verb).'(default)' -notmatch 'serene')
Copy-Item "$env:ProgramData\serene-setup\install.log" (Join-Path $Shots 'uninstall.log') -ErrorAction SilentlyContinue
Start-Sleep 12
Shot '07-after-uninstall'
Expect 'the taskbar is gone' (-not (Up serenebar))
Expect 'Windows Explorer is back' (Up explorer)
$tray = [K]::Tray(); Write-Host "Windows taskbar after: $tray"
Expect 'the Windows taskbar is shown' ($tray -match '^shown \S*,(\d+),\d+,\d+$' -and [int]$Matches[1] -lt $s.Height - 10)
Expect 'the Windows taskbar is drawn' ([K]::Drawn())
Expect 'Windows'' Start is running' (Up StartMenuExperienceHost)
Expect 'Task Manager is Windows'' again' (-not (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\taskmgr.exe' -Name Debugger -ErrorAction SilentlyContinue))
if ($script:bad) { Write-Host "`nFailed: $($script:bad -join '; ')"; exit 1 }
