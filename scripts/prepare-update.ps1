param([string]$CurrentVersion,[string]$StageDir,[switch]$LibraryOnly,[switch]$CheckOnly)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
function Get-ReleaseVersion([string]$Tag) {
    if ($Tag -notmatch '^v?([0-9]+)\.([0-9]+)\.([0-9]+)$') { throw 'Release tags must use vMAJOR.MINOR.PATCH.' }
    return [version]($Tag.TrimStart('v'))
}
function Select-WindowsAsset($Release) {
    if ($Release.draft -or $Release.prerelease) { throw 'Only published stable releases can be installed.' }
    $assets = @($Release.assets | Where-Object { $_.state -eq 'uploaded' -and $_.name -match '^tarkov-field-log-windows(?:-[A-Za-z0-9._-]+)?\.zip$' })
    $preferred = @($assets | Where-Object {$_.name -eq 'tarkov-field-log-windows.zip'})
    if ($preferred.Count -eq 1) {$asset=$preferred[0]}
    elseif ($assets.Count -eq 1) {$asset=$assets[0]}
    else {throw 'Release must have one Windows ZIP or a canonical tarkov-field-log-windows.zip asset.'}
    $uri=[uri]$asset.browser_download_url
    if ($uri.Scheme -ne 'https' -or $uri.Host -ne 'github.com' -or $uri.UserInfo -or $uri.Query -or $uri.Fragment -or -not $uri.AbsolutePath.StartsWith('/Ivandaixiv/Tarkov-Wiki-Tracker-Assistant/releases/download/',[StringComparison]::OrdinalIgnoreCase)) {throw 'The update asset is not from the configured repository.'}
    if ($asset.size -lt 1024 -or $asset.size -gt 157286400) {throw 'Release ZIP size is outside the supported range.'}
    if ($asset.digest -notmatch '^sha256:[a-fA-F0-9]{64}$') {throw 'Release asset has no GitHub SHA-256 digest; upload a fresh ZIP before updating.'}
    return $asset
}
function Test-WindowsExecutable([string]$Path) {
    $stream=[IO.File]::OpenRead($Path)
    $reader=New-Object IO.BinaryReader($stream)
    try {
        if ($stream.Length -lt 1024 -or $reader.ReadUInt16() -ne 0x5a4d) {throw 'Update does not contain a Windows executable.'}
        $stream.Position=0x3c
        $offset=$reader.ReadInt32()
        if ($offset -lt 64 -or $offset -gt ($stream.Length-24)) {throw 'Invalid executable header.'}
        $stream.Position=$offset
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) {throw 'The update must be a Windows x64 executable.'}
        $stream.Position=$offset+22
        if (($reader.ReadUInt16() -band 0x2000) -ne 0) {throw 'The update is a DLL, not an application.'}
    } finally {$reader.Dispose()}
}
function Expand-VerifiedExecutable([string]$Archive,[string]$Destination,[string]$ExpectedVersion) {
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip=[IO.Compression.ZipFile]::OpenRead($Archive)
    $manifestHash=$null
    try {
        $total=0L
        foreach ($entry in $zip.Entries) {
            if ($entry.FullName -match '(^[\\/]|^[A-Za-z]:|(^|[\\/])\.\.([\\/]|$))') {throw 'Unsafe path in update ZIP.'}
            $total+=$entry.Length
            if ($total -gt 268435456) {throw 'Expanded update is too large.'}
        }
        $manifests=@($zip.Entries | Where-Object {$_.FullName -ceq 'release.json'})
        if ($manifests.Count -gt 1) {throw 'Duplicate release manifest.'}
        if ($manifests.Count -eq 1) {
            if ($manifests[0].Length -gt 16384) {throw 'Release manifest is too large.'}
            $reader=New-Object IO.StreamReader($manifests[0].Open())
            try {$manifest=$reader.ReadToEnd() | ConvertFrom-Json} finally {$reader.Dispose()}
            if ($manifest.executable -cne 'tarkov-tracker.exe' -or $manifest.sha256 -notmatch '^[a-fA-F0-9]{64}$') {throw 'Invalid release manifest.'}
            if ($ExpectedVersion -and (Get-ReleaseVersion $manifest.version) -ne (Get-ReleaseVersion $ExpectedVersion)) {throw 'Release tag and packaged app version do not match.'}
            $manifestHash=$manifest.sha256
        } elseif ($ExpectedVersion -and (Get-ReleaseVersion $ExpectedVersion) -ge [version]'0.1.2') {throw 'Release is missing its update manifest. Publish a ZIP built with the current package script.'}
        $executables=@($zip.Entries | Where-Object {$_.FullName -ceq 'tarkov-tracker.exe'})
        if ($executables.Count -ne 1 -or $executables[0].Length -gt 134217728) {throw 'ZIP must contain exactly one root tarkov-tracker.exe.'}
        if (Test-Path -LiteralPath $Destination) {throw 'Staged executable already exists.'}
        [IO.Compression.ZipFileExtensions]::ExtractToFile($executables[0],$Destination,$false)
    } finally {$zip.Dispose()}
    Test-WindowsExecutable $Destination
    if ($manifestHash -and -not (Get-FileHash -LiteralPath $Destination -Algorithm SHA256).Hash.Equals($manifestHash,[StringComparison]::OrdinalIgnoreCase)) {throw 'Executable does not match its release manifest.'}
}
if ($LibraryOnly) {return}
if (-not $CurrentVersion -or -not $StageDir) {throw 'CurrentVersion and StageDir are required.'}
[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
$headers=@{'User-Agent'='Tarkov-Field-Log-Updater';'Accept'='application/vnd.github+json';'X-GitHub-Api-Version'='2022-11-28'}
$release=Invoke-RestMethod -Uri 'https://api.github.com/repos/Ivandaixiv/Tarkov-Wiki-Tracker-Assistant/releases/latest' -Headers $headers -TimeoutSec 30
$latest=Get-ReleaseVersion $release.tag_name
$current=Get-ReleaseVersion $CurrentVersion
if ($latest -le $current) {@{status='current';tag=$release.tag_name} | ConvertTo-Json -Compress; exit 0}
$asset=Select-WindowsAsset $release
if ($CheckOnly) {@{status='available';tag=$release.tag_name} | ConvertTo-Json -Compress; exit 0}
$stage=[IO.Path]::GetFullPath($StageDir)
if (-not (Test-Path -LiteralPath $stage -PathType Container)) {throw 'Update staging folder does not exist.'}
$archive=Join-Path $stage 'release.zip'
$candidate=Join-Path $stage 'tarkov-tracker.exe'
Invoke-WebRequest -UseBasicParsing -Uri $asset.browser_download_url -OutFile $archive -TimeoutSec 180 -MaximumRedirection 5
if ((Get-Item -LiteralPath $archive).Length -ne $asset.size) {throw 'Downloaded ZIP size does not match the release asset.'}
$actual=(Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash
if (-not $actual.Equals($asset.digest.Substring(7),[StringComparison]::OrdinalIgnoreCase)) {throw 'Downloaded ZIP failed its SHA-256 integrity check.'}
Expand-VerifiedExecutable $archive $candidate $latest.ToString(3)
@{status='ready';tag=$release.tag_name;exe_sha256=(Get-FileHash -LiteralPath $candidate -Algorithm SHA256).Hash} | ConvertTo-Json -Compress
