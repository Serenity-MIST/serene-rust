# The phone on the computer, with a made-up phone (plugins/serene-link/examples/phone.rs) in place of a real one: its state, files, messages
# and the copied text, both ways. Part of try-install.ps1, which has the functions used here; try-phone.sh tests the real app.
$home_ = Join-Path $env:RUNNER_TEMP 'phone'; $root = "$home_\storage"
New-Item -ItemType Directory -Force "$root\DCIM", "$root\Download", "$root\Music" | Out-Null
Set-Content "$root\DCIM\rome holiday.jpg" 'x'; Set-Content "$root\Download\from the phone.txt" 'written on the phone' -NoNewline
$link = "$pf\serenebar\serene-link.exe"; $key = 'HKCU:\Software\Serene\Link'
Expect 'Serene Link is installed and rests without a phone' ((Test-Path $link) -and -not (Up serene-link))
Expect 'the phone may reach this computer in the home network only' ([bool](Get-NetFirewallRule -DisplayName 'Serene Link' -ErrorAction SilentlyContinue | Get-NetFirewallAddressFilter | Where-Object RemoteAddress -eq 'LocalSubnet'))
if (Test-Path phone-test\serene-link.exe) { Copy-Item phone-test\serene-link.exe $link -Force } # a newer one than in the installer, while it is being written
function Heard([string]$what, [int]$seconds = 10) { foreach ($n in 1..($seconds * 2)) { if ((Get-Content "$home_\heard.txt" -Raw -ErrorAction SilentlyContinue) -like "*$what*") { return $true }; Start-Sleep -Milliseconds 500 }; $false }
function Said([string]$line) { [IO.File]::AppendAllText("$home_\ask.txt", "$line`n"); Start-Sleep 1 }

$fake = Start-Process (Resolve-Path 'phone-test\phone.exe') -ArgumentList "`"$root`"", "`"$env:LOCALAPPDATA\Serene\link`"" -PassThru -WindowStyle Hidden; Start-Sleep 2
Start-Process $link; $on = Heard 'connected 200' 15; Start-Sleep 2
Expect 'a paired phone connects' $on
$now = Get-ItemProperty $key -ErrorAction SilentlyContinue
Expect "it is known with its name and battery ($($now.Name), $($now.Battery) %)" ($now.Name -eq 'Pixel 9' -and $now.Online -eq 1 -and $now.Battery -eq 73)
$mb = [int]((Get-Process serene-link -ErrorAction SilentlyContinue | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB); Expect "Serene Link takes $mb MB of at most 10" ($mb -gt 0 -and $mb -le 10)
[K]::Click($s.Width - 130, $s.Height - 24); Start-Sleep 3; Shot '30-phone-panel'; [K]::Click($s.Width / 2, 60); Start-Sleep 1
Start-Process "$pf\serene-settings\serene-settings.exe" 'phone'; Start-Sleep 5; Shot '30-phone-settings'; Get-Process serene-settings -ErrorAction SilentlyContinue | Stop-Process -Force

Set-Clipboard 'copied on the computer'; Expect 'a text copied here is on the phone' (Heard 'copied on the computer')
Said 'POST /clip {"text":"copied on the phone"}'; Expect 'a text of the phone is here' ((Get-Clipboard) -eq 'copied on the phone')
Add-Type 'using System; using System.Runtime.InteropServices; public static class Q { [DllImport("shell32.dll")] static extern int SHQueryUserNotificationState(out int s); public static int State() { int s; SHQueryUserNotificationState(out s); return s; } }'
Write-Host "Windows says $([Q]::State()) to messages (5: show them)"
Said 'POST /notice {"kind":"message","app":"Messages","title":"Ada","text":"Are you coming tonight?","key":"k1"}'; Start-Sleep 2; Shot '30-phone-message'
# answered from here: a click on the message, a few words, Enter
[K]::Click($s.Width - 200, $s.Height - 98); Start-Sleep 2; Shot '30-phone-answer'
if ([K]::FindWindow('SereneLinkReply', [NullString]::Value) -ne [IntPtr]::Zero) { [System.Windows.Forms.SendKeys]::SendWait('on my way{ENTER}') }
Expect 'a message is answered from the computer' (Heard 'on my way')
# the list under the calendar keeps what popped up; what is cleared on the phone goes from it
Said 'POST /notice {"kind":"message","app":"Messages","title":"Bo","text":"See you at nine","key":"k2","id":"n2"}'
Said 'POST /notice {"kind":"message","app":"Mail","title":"Cy","text":"The tickets are here","key":"","id":"n3"}'; Start-Sleep 9
[K]::Click($s.Width - 60, $s.Height - 20); Start-Sleep 3; Shot '30-phone-notes'
Said 'POST /notice {"kind":"gone","id":"n3"}'; Start-Sleep 2; Shot '30-phone-notes-cleared'; [K]::Chord(0x1B); Start-Sleep 1
$tip = New-Object System.Windows.Forms.NotifyIcon; $tip.Icon = [System.Drawing.SystemIcons]::Information; $tip.Visible = $true; Start-Sleep 1; $tip.ShowBalloonTip(5000, 'Another program', 'says something', 'None'); Start-Sleep 2; Shot '30-other-message'; $tip.Dispose()
Said 'POST /notice {"kind":"call","state":"ringing","who":"Ada"}'; Start-Sleep 2; Shot '30-phone-call'; Said 'POST /notice {"kind":"call","state":"over"}'
Expect 'what the phone says is taken' (Heard 'said Some(200) to POST /notice')
Said 'POST /do {"what":"volume","value":0.3}'; Expect 'the phone is answered when it wants something done' (Heard 'to POST /do')
Start-Process $link -ArgumentList '--ring' -Wait; Expect 'the phone is rung' (Heard '"ring"')
$mine = Join-Path $env:PUBLIC 'for the phone.txt'; Set-Content $mine 'from the computer' -NoNewline
Start-Process $link -ArgumentList '--send', "`"$mine`"" -Wait; Start-Sleep 3
Expect 'a file is sent to the phone' ((Get-Content "$root\Download\for the phone.txt" -Raw -ErrorAction SilentlyContinue) -eq 'from the computer')

# Serene Files: the phone under This PC, and its files with no question for a password
Get-Process serene-files -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1
Start-Process $filesExe -ArgumentList 'http://serene@127.0.0.1:47813/Download'; $listed = Heard 'asked PROPFIND /Download' 15; Start-Sleep 3; Shot '30-phone-files'
Expect "Serene Files lists the phone's files" $listed
# as with a stick: one file is copied here with the keys
$to = Join-Path $env:PUBLIC 'copied'; New-Item -ItemType Directory -Force $to | Out-Null
$fw = Get-Process serene-files -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1
if ($fw) { [K]::Front($fw.MainWindowHandle); Start-Sleep 1; [K]::Click($s.Width / 2, $s.Height / 2); Start-Sleep 1; [K]::Chord(0x11, 0x41); Start-Sleep 1; [K]::Chord(0x11, 0x43); Start-Sleep 2; Shot '30-phone-files-copied' }
Start-Process $filesExe -ArgumentList "`"$to`""; Start-Sleep 5; [K]::Click($s.Width / 2, $s.Height / 2); Start-Sleep 1; [K]::Chord(0x11, 0x56); Start-Sleep 5; Shot '30-phone-files-pasted'
Expect 'a file of the phone is pasted here' ((Get-Content "$to\from the phone.txt" -Raw -ErrorAction SilentlyContinue) -eq 'written on the phone')
# on the desktop: Serene Files copies it, not Windows' old window
Get-Process serene-files -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | ForEach-Object { [K]::ShowWindow($_.MainWindowHandle, 6) | Out-Null }; Start-Sleep 1
$there = Join-Path ([Environment]::GetFolderPath('Desktop')) 'from the phone.txt'; Remove-Item $there -ErrorAction SilentlyContinue
[K]::Click($s.Width * 0.6, 200); Start-Sleep 1; [K]::Chord(0x11, 0x56); Start-Sleep 6; Shot '30-phone-desktop-pasted'
Expect "a file of the phone is pasted on the desktop" ((Get-Content $there -Raw -ErrorAction SilentlyContinue) -eq 'written on the phone')
Expect 'by Serene Files itself' ([bool](Get-ChildItem "$env:LOCALAPPDATA\Serene Files" -Recurse -Filter *.log -ErrorAction SilentlyContinue | Select-String 'a paste on the desktop: copied here'))
Get-Process serene-files -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1

function Link-End {
    Search 'rome holiday'; Start-Sleep 3; Shot '30-phone-search'; Expect 'the search has the list of the phone' (Heard 'GET /_serene/index'); Away
    # what the clipboard helper needs came with Serene: no download
    Start-Process $link -ArgumentList '--helper' -Wait; Start-Sleep 6; Shot '30-phone-helper'
    Expect 'the window for the clipboard helper opens' ([K]::FindWindow('SereneLinkHelper', [NullString]::Value) -ne [IntPtr]::Zero)
    $adb = "$env:LOCALAPPDATA\Serene\link\adb\adb.exe"; Expect 'adb is there without a download, and runs' ((Test-Path $adb) -and (& $adb version | Out-String) -like '*Android Debug Bridge*'); [K]::Chord(0x1B)
    Start-Process $link -ArgumentList '--unpair' -Wait; Start-Sleep 2
    Expect 'the phone is let go: it is told, and nothing of it is left' ((Heard '"unpaired"') -and -not (Test-Path $key))
    # and when nobody answers: still no error, and it is forgotten
    Get-Process serene-link -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1
    Set-Content "$env:LOCALAPPDATA\Serene\link\phone.json" '{"name":"Old","print":"00","address":null}' -NoNewline; New-Item $key -Force | Out-Null; Set-ItemProperty $key Name 'Old'
    Start-Process $link -ArgumentList '--unpair' -Wait
    Expect 'a phone is let go also when Serene Link does not run' (-not (Test-Path $key) -and -not (Test-Path "$env:LOCALAPPDATA\Serene\link\phone.json"))
    Stop-Process $fake -Force -ErrorAction SilentlyContinue; Get-Process serene-link -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1
    Start-Process $link -ArgumentList '--pair'; Start-Sleep 3; Shot '30-phone-pair'
    Expect 'the code for a new phone is shown' ([K]::FindWindow('SereneLinkCode', [NullString]::Value) -ne [IntPtr]::Zero); [K]::Close('Connect a phone'); Start-Sleep 3
    Expect 'without a phone Serene Link does not stay' (-not (Up serene-link))
    Get-ChildItem "$env:LOCALAPPDATA\Serene" -Filter *.log | ForEach-Object { Copy-Item $_.FullName (Join-Path $Shots "log-$($_.Name).txt") }
    Copy-Item "$home_\heard.txt" (Join-Path $Shots 'phone-heard.txt')
}
