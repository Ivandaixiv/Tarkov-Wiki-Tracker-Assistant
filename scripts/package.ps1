param([string]$ArchiveName = 'tarkov-field-log-windows.zip')
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $projectRoot
try {
    & (Join-Path $PSScriptRoot 'check.ps1')
    & cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed.' }
    New-Item -ItemType Directory -Path 'dist' -Force | Out-Null
    if ([IO.Path]::GetFileName($ArchiveName) -ne $ArchiveName -or [IO.Path]::GetExtension($ArchiveName) -ne '.zip') {throw 'ArchiveName must be a ZIP filename, without directories.'}
    $archive = Join-Path $projectRoot ('dist/'+$ArchiveName)
    if (Test-Path -LiteralPath $archive) { throw 'Move the previous ZIP before creating a new package.' }
    $metadata = & cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) {throw 'Cannot read app version.'}
    $version=($metadata.packages | Where-Object {$_.name -eq 'tarkov-tracker'}).version
    $stage=Join-Path $projectRoot ('dist/package-'+$version)
    New-Item -ItemType Directory -Path $stage -Force | Out-Null
    $manifest=Join-Path $stage 'release.json'
    @{version=$version;executable='tarkov-tracker.exe';sha256=(Get-FileHash -LiteralPath 'target/release/tarkov-tracker.exe' -Algorithm SHA256).Hash} | ConvertTo-Json | Set-Content -LiteralPath $manifest -Encoding UTF8
    Compress-Archive -LiteralPath 'target/release/tarkov-tracker.exe', 'README.md', 'data/ATTRIBUTION.md', $manifest -DestinationPath $archive
    Write-Output "Portable package: $archive"
} finally { Pop-Location }
