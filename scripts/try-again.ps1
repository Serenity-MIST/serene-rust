# Installs Serene Shell, then again over the running one as the installer's window does it (`update all`). For CI's throwaway Windows only.
param([Parameter(Mandatory)][string]$Installer, [Parameter(Mandatory)][string]$Shots)
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'this changes the whole system: it runs on a throwaway CI machine only' }
New-Item -ItemType Directory -Force $Shots | Out-Null
$Installer = (Resolve-Path $Installer).Path
$script:bad = @()
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
function Shot([string]$name) {
    $b = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    try { $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size); $bmp.Save((Join-Path (Resolve-Path $Shots) "$name.png")) } catch { Write-Host "no picture ${name}: $_" } finally { $g.Dispose(); $bmp.Dispose() }
}
function Expect([string]$what, [bool]$ok) { Write-Host ("{0}  {1}" -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what); if (-not $ok) { $script:bad += $what } }
foreach ($n in 1, 2) {
    $old = @((Get-Process serenebar -ErrorAction SilentlyContinue).Id)
    $o = Join-Path $Shots "installer-$n"
    $p = Start-Process $Installer -ArgumentList $(if ($n -eq 1) { 'install', 'all', '--yes' } else { 'update', 'all' }) -PassThru -RedirectStandardOutput "$o.out" -RedirectStandardError "$o.err"; $null = $p.Handle
    if (-not $p.WaitForExit(300000)) { $p.Kill(); Expect "install $n ends" $false }
    Get-Content "$o.out", "$o.err" -ErrorAction SilentlyContinue
    Expect "install $n succeeds (exit $($p.ExitCode))" ($p.ExitCode -eq 0)
    Start-Sleep 15; Shot "install-$n"
    foreach ($q in 'serenebar', 'serene-desktop', 'serene-session', 'serenekeys', 'serene-launcher') { $c = @(Get-Process $q -ErrorAction SilentlyContinue).Count; Expect "after install ${n}: one $q ($c)" ($c -eq 1) }
}
Copy-Item "$env:ProgramData\serene-setup\install.log" $Shots -ErrorAction SilentlyContinue
Expect 'the second one replaced the running taskbar' ((Get-Process serenebar -ErrorAction SilentlyContinue).Id -notin $old)
if ($script:bad) { Write-Host "`nFailed: $($script:bad -join '; ')"; exit 1 }
