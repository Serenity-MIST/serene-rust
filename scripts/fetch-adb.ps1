# adb, which starts the phone's clipboard helper (plugins/serene-link/src/win/adb.rs), goes into serene-link.exe, so that nobody has to
# download it later. It comes from scrcpy's release (both Apache-2.0) and is taken only as the file we know; build.rs checks each part again.
# For a new version change the two constants here and the three sums in plugins/serene-link/build.rs.
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
$from = 'https://github.com/Genymobile/scrcpy/releases/download/v5.0.1/scrcpy-win64-v5.0.1.zip'
$sum = 'b12a2c4ee8be317422451fc7dcf8ee20a71b5ea7ef9ad73ddd825a25316227a5'
$to = Join-Path (Split-Path $PSScriptRoot) 'plugins\serene-link\adb'
$parts = 'adb.exe', 'AdbWinApi.dll', 'AdbWinUsbApi.dll'
if (-not ($parts | Where-Object { -not (Test-Path "$to\$_") })) { return }
$tmp = Join-Path ([IO.Path]::GetTempPath()) "serene-adb-$PID"; New-Item -ItemType Directory -Force $tmp, $to | Out-Null
try {
    foreach ($n in 1..4) { try { Invoke-WebRequest $from -OutFile "$tmp\a.zip" -UseBasicParsing; break } catch { if ($n -eq 4) { throw }; Start-Sleep (5 * $n) } }
    if ((Get-FileHash "$tmp\a.zip" -Algorithm SHA256).Hash -ne $sum) { throw 'adb: the download is not the file we know' }
    Expand-Archive "$tmp\a.zip" "$tmp\a"
    foreach ($p in $parts) { Copy-Item (Get-ChildItem "$tmp\a" -Recurse -Filter $p | Select-Object -First 1).FullName "$to\$p" -Force }
} finally { Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue }
Write-Host 'adb is there'
