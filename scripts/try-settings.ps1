# Opens the GPUI Settings on every page and takes pictures. For CI's throwaway Windows only.
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Shots)
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'for a throwaway CI machine only' }
New-Item -ItemType Directory -Force $Shots | Out-Null
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class K {
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, int[] r);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  public static void Click(int x, int y) { SetCursorPos(x, y); System.Threading.Thread.Sleep(200); mouse_event(2, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(60); mouse_event(4, 0, 0, 0, UIntPtr.Zero); }
}
'@
function Shot([string]$name) {
    $b = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height; $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size); $bmp.Save((Join-Path (Resolve-Path $Shots) "$name.png")); $g.Dispose(); $bmp.Dispose()
}
$log = Join-Path $Shots 'log.txt'
function Say($t) { Write-Host $t; $t | Add-Content -Encoding utf8 $log }
Get-Process WindowsTerminal, conhost -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | ForEach-Object { [K]::ShowWindow($_.MainWindowHandle, 6) | Out-Null }
$mode = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
Set-ItemProperty $mode AppsUseLightTheme 0 -Type DWord
$env:RUST_BACKTRACE = '1'
$t = Get-Date
$p = Start-Process $Exe -PassThru -ArgumentList 'display' -RedirectStandardError (Join-Path $Shots 'stderr.txt')
while (-not $p.HasExited -and $p.MainWindowHandle -eq 0 -and ((Get-Date) - $t).TotalSeconds -lt 30) { Start-Sleep -Milliseconds 20; $p.Refresh() }
Say "window after $([int]((Get-Date) - $t).TotalMilliseconds) ms, exited: $($p.HasExited) $($p.ExitCode)"
Start-Sleep 4
New-Item -ItemType Directory -Force "$env:ProgramFiles\serenebar" | Out-Null; Set-Content "$env:ProgramFiles\serenebar\serenebar.exe" 'x' # the taskbar's page is there with the taskbar only
foreach ($page in 'serenebar/taskbar', 'serenebar/position', 'serenebar/buttons', 'serenebar/clock', 'serenebar/menu', 'serenebar/more', 'health', 'care', 'fixes', 'display', 'sound', 'power', 'network', 'bluetooth', 'apps', 'defaultapps', 'update', 'personalization', 'personalization-background', 'serenebar', 'contextmenu', 'security', 'shortcuts', 'serene', 'about') {
    if ($p.HasExited) { Say "gone before $page, code $($p.ExitCode)"; break }
    Start-Process $Exe -ArgumentList $page -Wait; Start-Sleep 2; Shot "page-$($page.Replace('/', '-'))"; $p.Refresh()
    Say "$page  private $([int]($p.PrivateMemorySize64 / 1MB)) MB, working $([int]($p.WorkingSet64 / 1MB)) MB, cpu $([math]::Round($p.TotalProcessorTime.TotalSeconds, 1)) s"
}
if (-not $p.HasExited) {
    # an open list, a card, light mode
    Start-Process $Exe -ArgumentList 'display' -Wait; Start-Sleep 1
    $r = New-Object int[] 4; [K]::GetWindowRect($p.MainWindowHandle, $r) | Out-Null; Say "window $($r -join ',')"
    [K]::Click($r[2] - 90, $r[1] + 400); Start-Sleep 2; Shot 'list'
    Start-Process $Exe -ArgumentList 'security' -Wait; Start-Sleep 1; [K]::Click($r[0] + 420, $r[1] + 160); Start-Sleep 2; Shot 'card'
    $c = $p.TotalProcessorTime.TotalSeconds; Start-Sleep 10; $p.Refresh(); Say "idle: $([math]::Round($p.TotalProcessorTime.TotalSeconds - $c, 2)) s of processor time in 10 s"
    Set-ItemProperty $mode AppsUseLightTheme 1 -Type DWord
    $p.Kill(); Start-Sleep 1
    $p = Start-Process $Exe -PassThru -ArgumentList 'sound'; Start-Sleep 5; Shot 'light'
}
