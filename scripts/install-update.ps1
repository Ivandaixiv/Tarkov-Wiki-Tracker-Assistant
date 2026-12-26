param([string]$TargetExe,[string]$Candidate,[string]$ExpectedHash,[int]$ParentProcessId,[switch]$LibraryOnly,[switch]$NoUI)
$ErrorActionPreference='Stop'

function Invoke-ApplicationReplacement([string]$Target,[string]$Prepared,[scriptblock]$Launch) {
    $targetPath=[IO.Path]::GetFullPath($Target)
    $preparedPath=[IO.Path]::GetFullPath($Prepared)
    if ($targetPath -eq $preparedPath -or -not (Test-Path -LiteralPath $targetPath -PathType Leaf)) {throw 'Invalid installed executable path.'}
    $suffix=[Guid]::NewGuid().ToString('N')
    $backup=$targetPath+'.previous-'+$suffix
    $next=$targetPath+'.next-'+$suffix+'.exe'
    $failed=$targetPath+'.failed-'+$suffix
    # All replacement files are siblings of the exact installed executable.
    foreach ($path in @($backup,$next,$failed)) {
        if ([IO.Path]::GetDirectoryName($path) -ne [IO.Path]::GetDirectoryName($targetPath) -or (Test-Path -LiteralPath $path)) {throw 'Invalid update replacement paths.'}
    }
    Copy-Item -LiteralPath $preparedPath -Destination $next
    $moved=$false
    try {
        Move-Item -LiteralPath $targetPath -Destination $backup
        $moved=$true
        Move-Item -LiteralPath $next -Destination $targetPath
        & $Launch $targetPath
        return $backup
    } catch {
        $cause=$_
        if ($moved -and (Test-Path -LiteralPath $backup)) {
            if (Test-Path -LiteralPath $targetPath) {Move-Item -LiteralPath $targetPath -Destination $failed}
            Move-Item -LiteralPath $backup -Destination $targetPath
        }
        throw $cause
    }
}
if ($LibraryOnly) {return}
try {
    if (-not $TargetExe -or -not $Candidate -or $ExpectedHash -notmatch '^[a-fA-F0-9]{64}$' -or $ParentProcessId -le 0) {throw 'Invalid update installer arguments.'}
    if (-not (Get-FileHash -LiteralPath $Candidate -Algorithm SHA256).Hash.Equals($ExpectedHash,[StringComparison]::OrdinalIgnoreCase)) {throw 'Staged executable integrity check failed.'}
    [IO.File]::WriteAllText((Join-Path ([IO.Path]::GetDirectoryName($Candidate)) 'install-armed.txt'),'Ready to install after parent exits.')
    $parent=$null
    try {$parent=[Diagnostics.Process]::GetProcessById($ParentProcessId)} catch [ArgumentException] {}
    if ($parent -and -not $parent.WaitForExit(30000)) {throw 'The app did not close in time; no files were replaced.'}
    $backup=Invoke-ApplicationReplacement $TargetExe $Candidate {
        param($Installed)
        $child=Start-Process -FilePath $Installed -WorkingDirectory ([IO.Path]::GetDirectoryName($Installed)) -PassThru
        try {
            if (-not $child.WaitForInputIdle(15000) -or $child.HasExited) {throw 'Updated app failed its startup check.'}
        } catch {
            if (-not $child.HasExited) {$child.Kill();$child.WaitForExit(5000) | Out-Null}
            throw
        }
    }
    [IO.File]::WriteAllText((Join-Path ([IO.Path]::GetDirectoryName($Candidate)) 'installed.txt'),"Installed successfully. Previous executable: $backup")
} catch {
    $message=$_.Exception.Message
    try {[IO.File]::WriteAllText((Join-Path ([IO.Path]::GetDirectoryName($Candidate)) 'install-error.txt'),$message)} catch {}
    # Restore the previous app after a failed replacement; never stop unrelated processes.
    $running=$null
    try {$running=[Diagnostics.Process]::GetProcessById($ParentProcessId)} catch {}
    if (-not $running -and (Test-Path -LiteralPath $TargetExe)) {Start-Process -FilePath $TargetExe -WorkingDirectory ([IO.Path]::GetDirectoryName($TargetExe))}
    if (-not $NoUI) {
        Add-Type -AssemblyName System.Windows.Forms
        [Windows.Forms.MessageBox]::Show("Update failed: $message`nYour profile files were not changed.",'Tarkov Field Log update') | Out-Null
    }
    exit 1
}
