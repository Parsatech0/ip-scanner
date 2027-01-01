# Builds the CLI, the desktop GUI and the single-file Windows installer.
#
#   powershell -ExecutionPolicy Bypass -File build.ps1
#
# Outputs:
#   dist\ip-scanner.exe                 CLI
#   dist\IP Scanner.exe                 desktop GUI (installed by the setup)
#   dist\IP-Scanner-Setup-1.3.0.exe     installer / uninstaller

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $root
try {
    Write-Host '==> Building CLI...'
    cmd /c "cargo build --release 2>&1"
    if ($LASTEXITCODE -ne 0) { throw 'CLI build failed' }

    Write-Host '==> Building GUI...'
    cmd /c "cargo build --release --manifest-path gui\Cargo.toml --bin ip-scanner 2>&1"
    if ($LASTEXITCODE -ne 0) { throw 'GUI build failed' }

    New-Item -ItemType Directory -Force -Path "dist\ranges" | Out-Null
    Copy-Item "target\release\ip-scanner.exe" "dist\ip-scanner.exe" -Force
    Copy-Item "gui\target\release\ip-scanner.exe" "dist\IP Scanner.exe" -Force
    Copy-Item "ranges\cloudflare-v4.txt", "ranges\cloudflare-v6.txt", "ranges\google-v4.txt" "dist\ranges\" -Force

    Write-Host '==> Building installer (embeds dist\IP Scanner.exe)...'
    cmd /c "cargo build --release --manifest-path gui\Cargo.toml --bin ip-scanner-setup 2>&1"
    if ($LASTEXITCODE -ne 0) { throw 'Installer build failed' }

    Copy-Item "gui\target\release\ip-scanner-setup.exe" "dist\IP-Scanner-Setup-1.3.0.exe" -Force

    Write-Host ''
    Write-Host 'Done:'
    Get-ChildItem dist -File | ForEach-Object {
        '{0}  ({1:N0} KB)' -f $_.Name, ($_.Length / 1KB)
    }
} finally {
    Pop-Location
}
