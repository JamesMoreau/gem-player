$ErrorActionPreference = "Stop"

$ScriptDir = $PSScriptRoot
$RootDir = Resolve-Path "$ScriptDir\..\.."
Set-Location $RootDir

$Target = "x86_64-pc-windows-msvc"
$InstallerScript = Join-Path $ScriptDir "main.wxs"

# Retrieve Cargo package metadata.
$MetadataJson = cargo metadata --no-deps --format-version 1

if ($LASTEXITCODE -ne 0) {
    throw "Failed to retrieve Cargo metadata."
}

$Metadata = $MetadataJson | ConvertFrom-Json

$Package = $Metadata.packages | Where-Object {
    $_.name -eq "gem-player"
} | Select-Object -First 1

if (-not $Package) {
    throw "Could not find the gem-player package in Cargo metadata."
}

$AppName = $Package.metadata.bundle.name
$AppVersion = $Package.version
$PackageName = $Package.name

if (-not $AppName) {
    $AppName = $PackageName
}

Write-Host "Building $AppName v$AppVersion..."

# Build Windows installer.
cargo wix `
    --toolset modern `
    --include $InstallerScript `
    --target $Target `
    --nocapture

if ($LASTEXITCODE -ne 0) {
    throw "WiX compilation failed with exit code $LASTEXITCODE."
}

$InstallerArchitecture = if ($Target.StartsWith("x86_64")) { "x86_64" } else { "aarch64" }
$InstallerPath = Join-Path $RootDir "target\wix\gem-player-$AppVersion-$InstallerArchitecture.msi"

if (-not (Test-Path $InstallerPath)) {
    throw "Installer was not found at: $InstallerPath"
}

Write-Host ""
Write-Host "Windows build complete!"
Write-Host "Installer saved at: $InstallerPath"
