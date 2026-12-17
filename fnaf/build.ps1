[CmdletBinding()]
param(
    [string]$GameExe,
    [switch]$PrepareAssets
)
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    foreach ($name in 'python', 'cargo') {
        if (-not (Get-Command $name -ErrorAction SilentlyContinue)) {
            throw "Missing $name on PATH. See the Windows prerequisites in README.md."
        }
    }
    $options = @()
    if ($GameExe) { $options += @('--exe', $GameExe) }
    if ($PrepareAssets) { $options += '--force' }
    python -B tools/prepare_game.py @options
    if ($LASTEXITCODE -ne 0) { throw "Build failed (exit code $LASTEXITCODE). See the error above." }
} finally {
    Pop-Location
}
