# Empty stand-ins for the exes the installer embeds, so that it can be checked and tested without building them all.
$root = Split-Path $PSScriptRoot
New-Item -ItemType Directory -Force "$root\payload" | Out-Null
foreach ($l in Get-Content "$root\payload.txt") {
    if ($l -match '^\s*(#|$)') { continue }
    $f = Join-Path "$root\payload" ($l -split '=', 2)[0].Trim()
    if (-not (Test-Path -LiteralPath $f)) { [IO.File]::WriteAllText($f, 'MZstub') }
}
