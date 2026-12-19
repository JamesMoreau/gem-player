$ErrorActionPreference = "Stop"

$ScriptDir = $PSScriptRoot
$RootDir = Resolve-Path "$ScriptDir\..\.."
Set-Location $RootDir

$Target = "x86_64-pc-windows-msvc"
$InstallerScript = Join-Path $ScriptDir "main.wxs"

$Metadata = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
$Package = $Metadata.packages | Where-Object {
    $_.name -eq "gem-player"
} | Select-Object -First 1

if (-not $Package) {
    throw "Could not find the gem-player package in Cargo metadata."
}

$AppName = $Package.metadata.bundle.name
$AppVersion = $Package.version

if (-not $AppName) {
    $AppName = $Package.name
}

Write-Host "Building $AppName v$AppVersion..."

# Build Windows installer.
cargo wix `
    --include $InstallerScript `
    --target $Target `
    --nocapture

if ($LASTEXITCODE -ne 0) {
    throw "WiX compilation failed with exit code $LASTEXITCODE."
}

$InstallerPath = Join-Path $RootDir "target\wix\gem-player-$AppVersion-$Target.msi"

Write-Host ""
Write-Host "Windows build complete!"
Write-Host "Installer saved at: $InstallerPath"