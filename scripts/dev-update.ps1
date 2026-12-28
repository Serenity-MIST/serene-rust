# Rebuild one piece and swap it into %LOCALAPPDATA%\serene-setup\bin (set up by user-mode.ps1). No admin, no UAC.
#   powershell -ExecutionPolicy Bypass -File scripts\dev-update.ps1 <serenebar|serene-session|serene-desktop|serenekeys>
# serenebar / serenekeys are restarted by serene-session within ~6 s; serene-session and serene-desktop take effect at the next sign-in
# (or restart serene-desktop --desktop yourself). Never kills serene-session: it is the session's shell.
param([Parameter(Mandatory)][ValidateSet('serenebar', 'serene-session', 'serene-desktop', 'serenekeys')][string]$Name)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$bin = "$env:LOCALAPPDATA\serene-setup\bin"
$exe = "$Name.exe"
if (-not (Test-Path "$bin\serene-session.exe")) { throw "run scripts\user-mode.ps1 first" }
Push-Location $root; cargo build --release -p $Name; $rc = $LASTEXITCODE; Pop-Location
if ($rc -ne 0) { throw "cargo build failed" }
$to = "$bin\$exe"
if (Test-Path $to) { Rename-Item $to ("$exe." + (Get-Date -Format HHmmssfff) + '.old') -Force }
Copy-Item "$root\target\release\$exe" $to -Force
Get-ChildItem $bin -Filter "$exe.*.old" | ForEach-Object { Remove-Item $_.FullName -Force -ErrorAction SilentlyContinue }
switch ($Name) {
    'serenebar'  { Stop-Process -Name serenebar -Force -ErrorAction SilentlyContinue; "serenebar stopped: serene-session starts the new one in a few seconds" }
    'serenekeys' { Stop-Process -Name serenekeys -Force -ErrorAction SilentlyContinue; Start-Process $to -WindowStyle Hidden; "serenekeys restarted" }
    default   { "$exe replaced: takes effect at the next sign-in" }
}
