# What the search finds besides files, tried with real keys: open windows, copied texts, a look at a file, the shared recent files.
# Part of try-install.ps1, which has the functions used here.
Add-Type 'using System; using System.Runtime.InteropServices; public static class F { [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow(); [DllImport("shell32.dll", CharSet = CharSet.Unicode)] public static extern void SHAddToRecentDocs(uint f, string p); }'
function Card { [K]::FindWindow('serene_launcher', [NullString]::Value) }
function Search([string]$text) {
    [K]::Chord(0x12, 0x20); Start-Sleep 2 # Alt+Space
    if (-not [K]::IsWindowVisible((Card))) { [K]::Chord(0x12, 0x20); Start-Sleep 2 }
    [K]::Chord(0x11, 0x41); if ($text) { [System.Windows.Forms.SendKeys]::SendWait($text) } else { [K]::Chord(0x2E) }
    Start-Sleep 3
}
function Away { foreach ($n in 1..2) { if ([K]::IsWindowVisible((Card))) { [K]::Chord(0x1B); Start-Sleep 1 } } }

$doc = Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'serenelooktest.txt'
Set-Content $doc "The first line of the file`r`nand the second one"
Start-Process notepad $doc; Start-Sleep 4
$note = [F]::GetForegroundWindow()
[K]::Click($s.Width / 2, 60); Set-Clipboard 'copied words 4711'; Start-Sleep 1; Set-Clipboard 'something else'; Start-Sleep 1

Search 'clip:4711'; Expect 'the search opens with Alt+Space' ([K]::IsWindowVisible((Card))); Shot '21-search-copied'
[K]::Chord(0x0D); Start-Sleep 2; Expect 'the search finds a copied text, and Enter copies it again' ((Get-Clipboard) -eq 'copied words 4711'); Away

[K]::ShowWindow($note, 6) | Out-Null; Start-Sleep 1
Search 'serenelooktest'; Shot '21-search-window'
$seen = [K]::FindWindow('SereneLook', [NullString]::Value); Expect 'nothing is looked at unasked' ($seen -eq [IntPtr]::Zero)
foreach ($n in 1..6) { # past the open window, to the file itself
    [K]::Chord(0x11, 0x20); Start-Sleep 2; $seen = [K]::FindWindow('SereneLook', [NullString]::Value)
    if ($seen -ne [IntPtr]::Zero) { break }
    [K]::Chord(0x28); Start-Sleep -Milliseconds 300
}
Shot '21-search-look'; Expect 'Ctrl+Space looks at a file' ($seen -ne [IntPtr]::Zero)
[K]::Chord(0x1B); Start-Sleep 1
Expect 'Esc takes the look away and leaves the search' ([K]::FindWindow('SereneLook', [NullString]::Value) -eq [IntPtr]::Zero -and [K]::IsWindowVisible((Card))); Away
Search 'serenelooktest'; [K]::Chord(0x0D); Start-Sleep 2; Shot '21-search-went'
Expect 'a found window comes to the front' ([F]::GetForegroundWindow() -eq $note); Away
Stop-Process -Name notepad -Force -ErrorAction SilentlyContinue

# a file that another program opened: Windows notes it, and the empty search shows it
$other = Join-Path $env:PUBLIC 'serenerecent.txt'; Set-Content $other 'x'
[F]::SHAddToRecentDocs(3, $other); Start-Sleep 3 # what Windows does when a program opens it
Write-Host "Windows' recent files: $((Get-ChildItem ([Environment]::GetFolderPath('Recent')) -ErrorAction SilentlyContinue).Name -join ', ')"
Search ''; Shot '21-search-recent'; Away

# a program that says on its taskbar button how far it is: the quick panel shows it, and shutting down asks with it
$work = Join-Path $env:RUNNER_TEMP 'work.ps1'
Set-Content $work @'
Add-Type -AssemblyName System.Windows.Forms
Add-Type 'using System; using System.Runtime.InteropServices;
[ComImport, Guid("ea1afb91-9e28-4b86-90e9-9e9f8a5eefaf"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] public interface IBar {
 void HrInit(); void AddTab(IntPtr h); void DeleteTab(IntPtr h); void ActivateTab(IntPtr h); void SetActiveAlt(IntPtr h); void MarkFullscreenWindow(IntPtr h, bool f);
 void SetProgressValue(IntPtr h, ulong done, ulong all); void SetProgressState(IntPtr h, int s); }
[ComImport, Guid("56fdf344-fd6d-11d0-958a-006097c9a090")] public class Bar { }
public static class P { public static void Say(IntPtr h) { var b = (IBar)new Bar(); b.HrInit(); b.SetProgressState(h, 2); b.SetProgressValue(h, 43, 100); } }'
$f = New-Object System.Windows.Forms.Form; $f.Text = 'Copying films'
$t = New-Object System.Windows.Forms.Timer; $t.Interval = 1500; $t.Add_Tick({ [P]::Say($f.Handle) }); $t.Start()
[System.Windows.Forms.Application]::Run($f)
'@
$busy = Start-Process powershell -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $work; Start-Sleep 7
[K]::Click($s.Width - 130, $s.Height - 24); Start-Sleep 3; Shot '22-panel-working'; [K]::Click($s.Width / 2, 60); Start-Sleep 1
Stop-Process $busy -Force -ErrorAction SilentlyContinue
