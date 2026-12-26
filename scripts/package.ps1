$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $projectRoot
try {
    & (Join-Path $PSScriptRoot 'check.ps1')
    & cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed.' }
    New-Item -ItemType Directory -Path 'dist' -Force | Out-Null
    $archive = Join-Path $projectRoot 'dist/tarkov-field-log-windows.zip'
    if (Test-Path -LiteralPath $archive) { throw 'Move the previous ZIP before creating a new package.' }
    Compress-Archive -LiteralPath 'target/release/tarkov-tracker.exe', 'README.md', 'data/ATTRIBUTION.md' -DestinationPath $archive
    Write-Output "Portable package: $archive"
} finally { Pop-Location }
