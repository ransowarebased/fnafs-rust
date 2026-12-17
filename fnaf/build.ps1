param([switch]$PrepareAssets)
$ErrorActionPreference = 'Stop'
$fnafRoot = $PSScriptRoot
Push-Location -LiteralPath $fnafRoot
try {
    if ($PrepareAssets) {
        python tools/prepare_assets.py
        if ($LASTEXITCODE -ne 0) { throw 'Asset preparation failed.' }
        python tools/prepare_lossless_assets.py
        if ($LASTEXITCODE -ne 0) { throw 'Lossless asset preparation failed.' }
    }
    cargo test --all-targets --locked
    if ($LASTEXITCODE -ne 0) { throw 'Simulation tests failed.' }
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Rust build failed.' }
    $fnafBuilt = Join-Path $fnafRoot 'target/release/fnaf-rust.exe'
    $parentDir = Split-Path -Parent $fnafRoot
    $oldExe = Join-Path $parentDir 'FiveNightsAtFreddys-Rust.exe'
    if (Test-Path -LiteralPath $oldExe) {
        Remove-Item -LiteralPath $oldExe -Force
    }
    $fnafFinal = Join-Path $parentDir 'FNAF Rust.exe'
    $fnafBytes = (Get-Item -LiteralPath $fnafBuilt).Length
    Copy-Item -LiteralPath $fnafBuilt -Destination $fnafFinal -Force
    Write-Output "$fnafFinal ($fnafBytes bytes; all lossless WebP + FLAC assets embedded)"
} finally { Pop-Location }
