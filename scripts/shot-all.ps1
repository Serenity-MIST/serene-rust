# A PNG of the ordinary windows light and dark, for QA to look through (docs/agents/qa.md).
# Uses SERENE_STYLE, so Windows itself is not changed.
#   shot-all.ps1 [-Styles light,dark]
param([string[]]$Styles = @('light', 'dark'))
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$out = Join-Path (Split-Path $PSScriptRoot) 'target\shots'
New-Item -ItemType Directory -Force $out | Out-Null

# Black where the content should be means the window was not captured: neither is pure black there.
function Test-Black($png) {
    $bmp = New-Object System.Drawing.Bitmap $png
    try {
        foreach ($x in 0.25, 0.5, 0.75) { foreach ($y in 0.25, 0.5, 0.75) {
            $c = $bmp.GetPixel([int]($bmp.Width * $x), [int]($bmp.Height * $y))
            if ($c.R + $c.G + $c.B) { return $false }
        } }
        $true
    } finally { $bmp.Dispose() }
}

$windows = @(
    @{ Name = 'serene-settings' }, @{ Name = 'serene-desktop' })
$old = $env:SERENE_STYLE
$failed = @()
try {
    foreach ($style in $Styles) {
        $env:SERENE_STYLE = $style
        foreach ($w in $windows) {
            $label = (@($w.Name, $w.Tool) | Where-Object { $_ }) -join '-'
            $png = Join-Path $out "$label-$style.png"
            Remove-Item $png -ErrorAction SilentlyContinue # an old picture must not pass for a new one
            $extra = @($w.Tool | Where-Object { $_ })
            try { & "$PSScriptRoot\shot-window.ps1" $w.Name $png @extra } catch { Write-Warning "$label ($style): $_" }
            if (-not (Test-Path $png) -or (Test-Black $png)) { $failed += "$label ($style)" }
        }
    }
} finally { $env:SERENE_STYLE = $old }
if ($failed) { "NOT captured (missing or black): $($failed -join ', ')"; exit 1 }
"all captured in $out"
