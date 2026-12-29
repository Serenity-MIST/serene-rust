# The way a user goes: an installed older version, the published release over the updater, then a pin and two sign-ins. For CI's
# throwaway Windows only (branch `try`).
param([Parameter(Mandatory)][string]$Installer, [Parameter(Mandatory)][string]$Shots)
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'this changes the whole system: it runs on a throwaway CI machine only' }
New-Item -ItemType Directory -Force $Shots | Out-Null; $Shots = (Resolve-Path $Shots).Path
$script:bad = @()
function Expect([string]$what, [bool]$ok) { Write-Host ("{0}  {1}" -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what); if (-not $ok) { $script:bad += $what } }
function Run([string]$exe, [string[]]$a, [int]$s) { $p = Start-Process $exe -ArgumentList $a -PassThru -RedirectStandardOutput "$Shots\o" -RedirectStandardError "$Shots\e"; $null = $p.Handle; if (-not $p.WaitForExit($s * 1000)) { $p.Kill(); Expect "'$a' ends" $false }; Write-Host "> $a (exit $($p.ExitCode))"; Get-Content "$Shots\o", "$Shots\e" -ErrorAction SilentlyContinue }
function Version { (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Serene' -ErrorAction SilentlyContinue).DisplayVersion }
function Up([string]$n) { [bool](Get-Process $n -ErrorAction SilentlyContinue) }
Run (Resolve-Path $Installer).Path @('install', 'all', '--yes') 420; Start-Sleep 15
$was = Version; Write-Host "installed: $was"; $exe = "$env:ProgramFiles\Serene\Serene.exe"
$want = (Invoke-WebRequest 'https://github.com/Serenity-MIST/serene-rust/releases/latest/download/manifest.txt' -UseBasicParsing).Content; if ($want -is [byte[]]) { $want = [Text.Encoding]::UTF8.GetString($want) }
$want = [regex]::Match($want, 'version v?(\S+)').Groups[1].Value; Write-Host "published: $want"
Run $exe @('autoupdate') 600; Start-Sleep 20
Expect "$was updates itself to the published $want" ((Version) -match [regex]::Escape($want))
foreach ($p in 'serenebar', 'serene-desktop') { Expect "$p runs after the update" (Up $p) }

$band = "$env:APPDATA\serenebar-taskband"; $theirs = "$env:APPDATA\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar"
New-Item -ItemType Directory -Force "$band\pinned", $theirs | Out-Null
$k = (New-Object -ComObject WScript.Shell).CreateShortcut("$band\pinned\Charmap.lnk"); $k.TargetPath = "$env:SystemRoot\System32\charmap.exe"; $k.Save()
Get-ScheduledTask | Where-Object TaskName -match 'serene' | ForEach-Object { Write-Host "task: $($_.TaskName)" }
foreach ($n in 1, 2) {
    # as at a sign-in: nothing of ours runs, Explorer comes for a moment, then the tasks start the shell
    Get-Process serene-session, serenebar, serene-desktop, serenekeys, serene-launcher -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 2
    Start-Process explorer; Start-Sleep 12
    foreach ($t in 'serene-overlay', 'serenebar', 'serenekeys', 'serene-launcher') { schtasks /run /tn $t 2>&1 | Out-Null }; Start-Sleep 30
    Get-Content "$band\pins.log" | ForEach-Object { Write-Host "   pin: $_" }
    Expect "sign-in ${n}: the taskbar runs" (Up serenebar)
    Expect "sign-in ${n}: the pin is on the taskbar" ((Get-Content "$band\pins.log" -Raw) -match 'charmap')
    Expect "sign-in ${n}: its file is there" (Test-Path "$band\pinned\Charmap.lnk")
}
Copy-Item "$env:ProgramData\serene-setup\install.log" $Shots -ErrorAction SilentlyContinue
Add-Type -AssemblyName System.Windows.Forms, System.Drawing; $s = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds; $b = New-Object System.Drawing.Bitmap $s.Width, $s.Height; [System.Drawing.Graphics]::FromImage($b).CopyFromScreen(0, 0, 0, 0, $b.Size); $b.Save("$Shots\end.png")
if ($script:bad) { Write-Host "`nFailed: $($script:bad -join '; ')"; exit 1 }
