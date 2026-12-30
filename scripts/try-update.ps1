# Updates an installed Serene Shell from a release server of its own: a download that breaks off, one that was changed on
# the way, then a good one. For CI's throwaway Windows only: this machine then believes that 127.0.0.1 is github.com.
param([Parameter(Mandatory)][string]$Old, [Parameter(Mandatory)][string]$New, [Parameter(Mandatory)][string]$NewVersion)
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'this changes the whole system: it runs on a throwaway CI machine only' }
$ErrorActionPreference = 'Continue'
$script:bad = @()
function Expect([string]$what, [bool]$ok) {
    Write-Host ("{0}  {1}" -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what)
    if (-not $ok) { $script:bad += $what }
}
function Hash([string]$f) { (Get-FileHash -LiteralPath $f -Algorithm SHA256).Hash.ToLower() }
function Run([string]$exe, [string[]]$a, [int]$seconds) {
    $o = Join-Path $env:RUNNER_TEMP 'run'
    $p = Start-Process $exe -ArgumentList $a -PassThru -RedirectStandardOutput "$o.out" -RedirectStandardError "$o.err"
    if (-not $p.WaitForExit($seconds * 1000)) { $p.Kill(); Expect "'$a' ends in $seconds s" $false }
    $text = (Get-Content "$o.out", "$o.err" -ErrorAction SilentlyContinue) -join "`n"
    Write-Host "> $a (exit $($p.ExitCode))`n$text"
}

$site = Join-Path $env:RUNNER_TEMP 'site'; New-Item -ItemType Directory -Force $site | Out-Null
$openssl = "$env:ProgramFiles\Git\usr\bin\openssl.exe"
& $openssl req -x509 -newkey rsa:2048 -nodes -days 2 -keyout "$site\key.pem" -out "$site\cert.pem" -subj '/CN=github.com' -addext 'subjectAltName=DNS:github.com' 2>$null
certutil -f -addstore Root "$site\cert.pem" | Out-Null
Copy-Item $New "$site\new.exe"
[IO.File]::WriteAllText("$site\manifest.txt", "serene-manifest 1`nversion $NewVersion`n$(Hash $New) Serene.exe`n")
# mode.txt: cut (half of the file, then the line drops), changed (one byte differs), good
Set-Content "$site\server.py" @'
import http.server, pathlib, ssl
site = pathlib.Path(__file__).parent
class Page(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        mode = (site / 'mode.txt').read_text().strip()
        name = self.path.rsplit('/', 1)[-1]
        print(mode, self.path, flush=True)
        if name == 'manifest.txt': body = (site / 'manifest.txt').read_bytes()
        elif name == 'Serene.exe': body = (site / 'new.exe').read_bytes()
        else: return self.send_error(404)
        self.send_response(200); self.send_header('Content-Length', str(len(body))); self.end_headers()
        if name == 'Serene.exe' and mode == 'cut': self.wfile.write(body[:len(body) // 2]); self.close_connection = True; return
        if name == 'Serene.exe' and mode == 'changed': body = body[:-1] + bytes([body[-1] ^ 1])
        self.wfile.write(body)
s = http.server.ThreadingHTTPServer(('127.0.0.1', 443), Page)
c = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); c.load_cert_chain(site / 'cert.pem', site / 'key.pem')
s.socket = c.wrap_socket(s.socket, server_side=True)
s.serve_forever()
'@

Run (Resolve-Path $Old).Path @('install', 'all', '--yes') 420
Start-Sleep 10
$home_ = "$env:ProgramFiles\Serene"; $exe = "$home_\Serene.exe"; $tasks = "$env:ProgramFiles\serenetasks\serene-tasks.exe"
Expect 'the installer put itself in place' (Test-Path $exe)
$before = Hash $exe; $tasksBefore = Hash $tasks
Write-Host "installed: $(Get-Content "$home_\version.txt" -ErrorAction SilentlyContinue)"

Add-Content "$env:SystemRoot\System32\drivers\etc\hosts" "`r`n127.0.0.1 github.com"; ipconfig /flushdns | Out-Null
Set-Content "$site\mode.txt" 'cut'
$server = Start-Process python -ArgumentList "$site\server.py" -PassThru -WindowStyle Hidden -RedirectStandardOutput "$site\log.txt" -RedirectStandardError "$site\err.txt"
Start-Sleep 3
curl.exe -sS https://github.com/x/releases/latest/download/manifest.txt

foreach ($m in 'cut', 'changed') {
    Set-Content "$site\mode.txt" $m
    Run $exe @('autoupdate') 200
    Expect "a download that was $m changes nothing" ((Hash $exe) -eq $before -and (Hash $tasks) -eq $tasksBefore)
    Expect "the shell runs on after a download that was $m" ([bool](Get-Process serenebar -ErrorAction SilentlyContinue))
}
Set-Content "$site\mode.txt" 'good'
# Windows starts nothing called serenebar.exe while this is set: a new version whose taskbar does not start
$ifeo = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\serenebar.exe'
function Break-Bar { New-Item $ifeo -Force | Out-Null; Set-ItemProperty $ifeo Debugger 'C:\no\such.exe' }
$versionFile = "$home_\version.txt"; $versionBefore = (Get-Content $versionFile).Trim()
Break-Bar
Run $exe @('autoupdate') 300
Expect 'a new version that does not start is taken back at once' ((Hash $exe) -eq $before -and (Hash $tasks) -eq $tasksBefore -and (Get-Content $versionFile).Trim() -eq $versionBefore)
Expect 'the shell runs on after that' ([bool](Get-Process serenebar -ErrorAction SilentlyContinue))
Remove-Item $ifeo -Force
Run $exe @('autoupdate') 200
Expect 'it is not installed by itself again' ((Hash $exe) -eq $before)
Run $exe @('autoupdate', 'approved', $NewVersion) 300
Expect 'the user can still install it' ((Hash $exe) -eq (Hash $New) -and (Hash $tasks) -ne $tasksBefore)
# the taskbar of the new version keeps dying later on: serene-session asks for the version before it
Break-Bar
Stop-Process -Name serenebar -Force -ErrorAction SilentlyContinue
$until = (Get-Date).AddSeconds(150)
while ((Get-Date) -lt $until -and (Get-Content $versionFile -ErrorAction SilentlyContinue) -notmatch [regex]::Escape($versionBefore)) { Start-Sleep 1 }
Remove-Item $ifeo -Force
while ((Get-Date) -lt $until -and ((Hash $tasks) -ne $tasksBefore -or -not (Get-Process serenebar -ErrorAction SilentlyContinue))) { Start-Sleep 1 }
Expect 'a taskbar that keeps dying brings the previous version back' ((Hash $exe) -eq $before -and (Hash $tasks) -eq $tasksBefore)
Expect 'and the taskbar runs again' ([bool](Get-Process serenebar -ErrorAction SilentlyContinue))
Remove-Item "$home_\skipped.txt" -Force -ErrorAction SilentlyContinue
# as in a version from before the phone: a part that is new comes with the update
$link = "$env:ProgramFiles\serenebar\serene-link.exe"; Get-Process serene-link -ErrorAction SilentlyContinue | Stop-Process -Force
Remove-Item $link -Force; Remove-NetFirewallRule -DisplayName 'Serene Link' -ErrorAction SilentlyContinue
Run $exe @('autoupdate') 300
Start-Sleep 5
Expect 'the new version is in place' ((Hash $exe) -eq (Hash $New))
Expect 'it says so' ((Get-Content "$home_\version.txt" -ErrorAction SilentlyContinue) -match [regex]::Escape($NewVersion))
Expect 'Windows'' list of apps says so' ((Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Serene').DisplayVersion -eq $NewVersion.TrimStart('v'))
Expect 'the parts inside it were replaced too' ((Hash $tasks) -ne $tasksBefore)
Expect 'a part that is new in this version came along' ((Test-Path $link) -and [bool](Get-NetFirewallRule -DisplayName 'Serene Link' -ErrorAction SilentlyContinue))
Expect 'the shell still runs' ([bool](Get-Process serenebar -ErrorAction SilentlyContinue))
$now = Hash $exe
Run $exe @('autoupdate') 200
Expect 'a second look finds nothing to do' ((Hash $exe) -eq $now)
Run $exe @('rollback', '--yes') 300
Expect 'the updated version uninstalls' (-not (Test-Path "$env:ProgramFiles\serenebar\serenebar.exe"))

Stop-Process $server -Force -ErrorAction SilentlyContinue
Write-Host '--- the server'; Get-Content "$site\log.txt", "$site\err.txt" -ErrorAction SilentlyContinue | Select-Object -Last 30
Write-Host '--- install.log'; Get-Content "$env:ProgramData\serene-setup\install.log" -ErrorAction SilentlyContinue | Select-Object -Last 40
if ($script:bad) { Write-Host "`nFailed: $($script:bad -join '; ')"; exit 1 }
