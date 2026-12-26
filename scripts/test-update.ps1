$ErrorActionPreference='Stop'
$projectRoot=Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'prepare-update.ps1') -LibraryOnly
. (Join-Path $PSScriptRoot 'install-update.ps1') -LibraryOnly
function Assert-True([bool]$Condition,[string]$Message) {if(-not $Condition){throw $Message}}
function Assert-Throws([scriptblock]$Action) {
    $threw=$false
    try {& $Action | Out-Null} catch {$threw=$true}
    if(-not $threw){throw 'Expected operation to be rejected.'}
}
$testRoot=Join-Path $projectRoot ('target/update-tests-'+[Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $testRoot | Out-Null
$release=[pscustomobject]@{draft=$false;prerelease=$false;assets=@([pscustomobject]@{state='uploaded';name='tarkov-field-log-windows.zip';size=35000000;digest=('sha256:'+('a'*64));browser_download_url='https://github.com/Ivandaixiv/Tarkov-Wiki-Tracker-Assistant/releases/download/v0.1.3/tarkov-field-log-windows.zip'})}
Assert-True ((Get-ReleaseVersion 'v0.1.10') -gt (Get-ReleaseVersion 'v0.1.9')) 'Numeric release ordering failed.'
Assert-Throws {Get-ReleaseVersion 'latest'}
Assert-True ((Select-WindowsAsset $release).name -eq 'tarkov-field-log-windows.zip') 'Expected Windows asset.'
$release.assets[0].browser_download_url='https://example.com/release.zip'
Assert-Throws {Select-WindowsAsset $release}
$release.assets[0].browser_download_url='https://github.com/Ivandaixiv/Tarkov-Wiki-Tracker-Assistant/releases/download/v0.1.3/tarkov-field-log-windows.zip'
$release.assets[0].digest=$null
Assert-Throws {Select-WindowsAsset $release}
$release.assets[0].digest='sha256:'+('a'*64)
$release.prerelease=$true
Assert-Throws {Select-WindowsAsset $release}
$release.prerelease=$false
$release.assets[0].size=200000000
Assert-Throws {Select-WindowsAsset $release}
$release.assets[0].size=35000000

$bytes=New-Object byte[] 1024
$bytes[0]=0x4d;$bytes[1]=0x5a;$bytes[0x3c]=0x80;$bytes[0x80]=0x50;$bytes[0x81]=0x45;$bytes[0x84]=0x64;$bytes[0x85]=0x86;$bytes[0x96]=0x02
$pe=Join-Path $testRoot 'fixture.exe'
[IO.File]::WriteAllBytes($pe,$bytes)
Test-WindowsExecutable $pe
$bytes[0x84]=0x4c;$bytes[0x85]=0x01
[IO.File]::WriteAllBytes((Join-Path $testRoot 'wrong-architecture.exe'),$bytes)
Assert-Throws {Test-WindowsExecutable (Join-Path $testRoot 'wrong-architecture.exe')}
$bytes[0x84]=0x64;$bytes[0x85]=0x86
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
function New-FixtureZip([string]$Name,[string[]]$Entries) {
    $path=Join-Path $testRoot $Name
    $zip=[IO.Compression.ZipFile]::Open($path,[IO.Compression.ZipArchiveMode]::Create)
    try {foreach($name in $Entries){$entry=$zip.CreateEntry($name);$stream=$entry.Open();try{$stream.Write($bytes,0,$bytes.Length)}finally{$stream.Dispose()}}}finally{$zip.Dispose()}
    return $path
}
$valid=New-FixtureZip 'valid.zip' @('tarkov-tracker.exe')
Assert-Throws {Expand-VerifiedExecutable $valid (Join-Path $testRoot 'missing-manifest.exe') '0.1.3'}
$manifestZip=New-FixtureZip 'manifest.zip' @('tarkov-tracker.exe')
$zip=[IO.Compression.ZipFile]::Open($manifestZip,[IO.Compression.ZipArchiveMode]::Update)
try {
    $entry=$zip.CreateEntry('release.json')
    $writer=New-Object IO.StreamWriter($entry.Open())
    try {$writer.Write((@{version='0.1.3';executable='tarkov-tracker.exe';sha256=(Get-FileHash -LiteralPath $pe -Algorithm SHA256).Hash}|ConvertTo-Json))} finally {$writer.Dispose()}
} finally {$zip.Dispose()}
Expand-VerifiedExecutable $manifestZip (Join-Path $testRoot 'manifest-good.exe') '0.1.3'
Assert-Throws {Expand-VerifiedExecutable $manifestZip (Join-Path $testRoot 'wrong-version.exe') '0.1.4'}
Expand-VerifiedExecutable $valid (Join-Path $testRoot 'expanded.exe')
Assert-Throws {Expand-VerifiedExecutable (New-FixtureZip 'unsafe.zip' @('../tarkov-tracker.exe')) (Join-Path $testRoot 'unsafe.exe')}
Assert-Throws {Expand-VerifiedExecutable (New-FixtureZip 'duplicate.zip' @('tarkov-tracker.exe','tarkov-tracker.exe')) (Join-Path $testRoot 'duplicate.exe')}

$target=Join-Path $testRoot 'installed.exe'
$candidate=Join-Path $testRoot 'new.bin'
[IO.File]::WriteAllText($target,'previous')
[IO.File]::WriteAllText($candidate,'new')
$backup=Invoke-ApplicationReplacement $target $candidate {param($installed) Assert-True ([IO.File]::ReadAllText($installed) -eq 'new') 'Replacement failed.'}
Assert-True ([IO.File]::ReadAllText($backup) -eq 'previous') 'Previous executable was not retained.'
[IO.File]::WriteAllText($target,'previous')
Assert-Throws {Invoke-ApplicationReplacement $target $candidate {param($installed) throw 'Simulated startup failure'}}
Assert-True ([IO.File]::ReadAllText($target) -eq 'previous') 'Rollback did not restore previous executable.'
Assert-Throws {Invoke-ApplicationReplacement $candidate $candidate {param($installed)}}
Write-Output 'Updater tests passed: versions, asset source/digest, size limits, PE architecture, ZIP paths/version manifest, successful replacement, and rollback.'
