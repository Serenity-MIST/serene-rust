# Full build: every plugin into payload\, then the launcher with all of them embedded (one self-contained exe).
#   powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
# Close a running serene-setup.exe first.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
. "$PSScriptRoot\build-plugins.ps1"
$exe = Join-Path $root 'target\release\serene-setup.exe'
if ((Build $root '-p', 'serene-setup') -notcontains $exe -or -not (Test-Path -LiteralPath $exe -PathType Leaf)) {
    throw "Expected launcher build output not found: $exe"
}
Write-Host "done: $exe"
