# Requires an installed Rust MSVC toolchain and a generated Cargo.lock.
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $projectRoot
try {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Install Rust stable MSVC and Windows C++ build tools first.' }
    if (-not (Test-Path -LiteralPath 'Cargo.lock')) { throw 'After authorizing dependency downloads, run cargo generate-lockfile and commit Cargo.lock.' }
    & cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { throw 'Formatting failed. Run cargo fmt.' }
    & cargo clippy --locked --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw 'Clippy failed.' }
    & cargo test --locked
    if ($LASTEXITCODE -ne 0) { throw 'Tests failed.' }
    & (Join-Path $PSScriptRoot 'test-update.ps1')
    & (Join-Path $PSScriptRoot 'test-crafts.ps1')
    & cargo check --locked --release
    if ($LASTEXITCODE -ne 0) { throw 'Release check failed.' }
} finally { Pop-Location }
