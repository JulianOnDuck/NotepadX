#Requires -Version 5.1
<#
.SYNOPSIS
    Builds NotepadX and creates the distributable packages.

.DESCRIPTION
    Runs the tests (unless -SkipTests), builds the release executable, and writes:
      dist\NotepadX-<version>-win64.zip   portable ZIP with install.ps1 / uninstall.ps1
      dist\SHA256SUMS.txt                 SHA-256 checksums of the built artifacts
      dist\NotepadX-Setup-<version>-win64.exe
                                           classic wizard installer (only with -Setup,
                                           requires Inno Setup 6 or 7)

.PARAMETER Version
    Package version. Defaults to the version in Cargo.toml.

.PARAMETER SkipTests
    Skip "cargo test".

.PARAMETER SkipBuild
    Reuse the existing target\release\notepadx.exe instead of running cargo build.

.PARAMETER Setup
    Also compile the Inno Setup wizard installer (requires ISCC.exe, Inno Setup 6 or 7).

.PARAMETER IsccPath
    Explicit path to ISCC.exe. Defaults to ISCC.exe on PATH or the usual install folders.

.PARAMETER OutputDir
    Output folder. Defaults to <project>\dist.

.PARAMETER NoZip
    Do not create the portable ZIP (useful together with -Setup).

.EXAMPLE
    .\scripts\package.ps1

.EXAMPLE
    .\scripts\package.ps1 -Setup

.EXAMPLE
    .\scripts\package.ps1 -SkipTests -SkipBuild
#>
[CmdletBinding()]
param(
    [string]$Version,
    [switch]$SkipTests,
    [switch]$SkipBuild,
    [switch]$Setup,
    [string]$IsccPath,
    [string]$OutputDir,
    [switch]$NoZip
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$scriptDir = $PSScriptRoot
$root = Split-Path -Parent $scriptDir
if (-not $OutputDir) { $OutputDir = Join-Path $root 'dist' }
$OutputDir = [System.IO.Path]::GetFullPath($OutputDir)

function Write-Step([string]$Message) {
    Write-Host ""
    Write-Host "==> $Message" -ForegroundColor Cyan
}

# ---------------------------------------------------------------------------
# Locate cargo and read the version
# ---------------------------------------------------------------------------
$cargo = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $cargo) {
    $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
    if (Test-Path (Join-Path $cargoBin 'cargo.exe')) {
        $env:Path = "$cargoBin;$env:Path"
        $cargo = Get-Command cargo -ErrorAction SilentlyContinue
    }
}
if (-not $cargo) {
    throw "cargo was not found. Install Rust from https://rustup.rs and reopen the terminal."
}

$cargoTomlPath = Join-Path $root 'Cargo.toml'
if (-not $Version) {
    $cargoToml = Get-Content -LiteralPath $cargoTomlPath -Raw
    if ($cargoToml -notmatch '(?m)^\s*version\s*=\s*"([^"]+)"') {
        throw "Could not read the package version from $cargoTomlPath. Pass -Version explicitly."
    }
    $Version = $Matches[1]
}

Write-Host "NotepadX packaging" -ForegroundColor White
Write-Host "  project : $root"
Write-Host "  version : $Version"
Write-Host "  cargo   : $($cargo.Source)"

# ---------------------------------------------------------------------------
# Test + build
# ---------------------------------------------------------------------------
Push-Location $root
try {
    if (-not $SkipTests) {
        Write-Step "Running cargo test"
        & cargo test --locked
        if ($LASTEXITCODE -ne 0) { throw "cargo test failed (exit code $LASTEXITCODE)." }
    } else {
        Write-Host "Skipping tests (-SkipTests)." -ForegroundColor DarkGray
    }

    if (-not $SkipBuild) {
        Write-Step "Building release executable"
        & cargo build --release --locked
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed (exit code $LASTEXITCODE)." }
    } else {
        Write-Host "Skipping build (-SkipBuild)." -ForegroundColor DarkGray
    }
} finally {
    Pop-Location
}

$exePath = Join-Path $root 'target\release\notepadx.exe'
if (-not (Test-Path -LiteralPath $exePath)) {
    throw "Release executable not found: $exePath (run without -SkipBuild)."
}

# ---------------------------------------------------------------------------
# Stage the portable package
# ---------------------------------------------------------------------------
Write-Step "Staging portable package"
$stageRoot = Join-Path $root 'target\package'
$stageDir = Join-Path $stageRoot "NotepadX-$Version-win64"
if (Test-Path -LiteralPath $stageDir) { Remove-Item -LiteralPath $stageDir -Recurse -Force }
New-Item -ItemType Directory -Path $stageDir -Force | Out-Null

Copy-Item -LiteralPath $exePath -Destination (Join-Path $stageDir 'notepadx.exe') -Force

foreach ($name in @('README.md', 'LICENSE')) {
    $src = Join-Path $root $name
    if (-not (Test-Path -LiteralPath $src)) { throw "Required file is missing: $src" }
    Copy-Item -LiteralPath $src -Destination (Join-Path $stageDir $name) -Force
}

$samplesDir = Join-Path $root 'samples'
if (Test-Path -LiteralPath $samplesDir) {
    Copy-Item -LiteralPath $samplesDir -Destination (Join-Path $stageDir 'samples') -Recurse -Force
}

foreach ($name in @('install.ps1', 'uninstall.ps1')) {
    $src = Join-Path $scriptDir $name
    if (-not (Test-Path -LiteralPath $src)) { throw "Required script is missing: $src" }
    Copy-Item -LiteralPath $src -Destination (Join-Path $stageDir $name) -Force
}

Set-Content -LiteralPath (Join-Path $stageDir 'version.txt') -Value $Version -Encoding ASCII

New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null

$artifacts = New-Object System.Collections.Generic.List[string]

# ---------------------------------------------------------------------------
# Portable ZIP
# ---------------------------------------------------------------------------
if (-not $NoZip) {
    Write-Step "Creating portable ZIP"
    $zipPath = Join-Path $OutputDir "NotepadX-$Version-win64.zip"
    if (Test-Path -LiteralPath $zipPath) { Remove-Item -LiteralPath $zipPath -Force }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::CreateFromDirectory(
        $stageDir,
        $zipPath,
        [System.IO.Compression.CompressionLevel]::Optimal,
        $true)
    $artifacts.Add($zipPath)
}

# ---------------------------------------------------------------------------
# Optional Inno Setup wizard installer
# ---------------------------------------------------------------------------
function Find-Iscc {
    param([string]$ExplicitPath)
    if ($ExplicitPath) {
        if (Test-Path -LiteralPath $ExplicitPath) { return (Resolve-Path -LiteralPath $ExplicitPath).Path }
        throw "ISCC.exe was not found at: $ExplicitPath"
    }
    $cmd = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $searchRoots = @()
    if (${env:ProgramFiles(x86)}) { $searchRoots += ${env:ProgramFiles(x86)} }
    if ($env:ProgramFiles) { $searchRoots += $env:ProgramFiles }
    if ($env:LOCALAPPDATA) { $searchRoots += (Join-Path $env:LOCALAPPDATA 'Programs') }
    if ($env:SCOOP) { $searchRoots += (Join-Path $env:SCOOP 'apps') }
    foreach ($rootDir in $searchRoots) {
        if (-not (Test-Path -LiteralPath $rootDir)) { continue }
        $dirs = @(Get-ChildItem -LiteralPath $rootDir -Directory -ErrorAction SilentlyContinue |
            Where-Object { $_.Name -like 'Inno Setup*' -or $_.Name -ieq 'inno-setup' })
        foreach ($dir in $dirs) {
            foreach ($candidate in @((Join-Path $dir.FullName 'ISCC.exe'), (Join-Path $dir.FullName 'current\ISCC.exe'))) {
                if (Test-Path -LiteralPath $candidate) { return $candidate }
            }
        }
    }
    return $null
}

if ($Setup) {
    Write-Step "Building Inno Setup installer"
    $iscc = Find-Iscc -ExplicitPath $IsccPath
    if (-not $iscc) {
        throw "ISCC.exe was not found. Install Inno Setup 6 or 7 (https://jrsoftware.org/isdl.php) and re-run, or drop -Setup to build only the portable ZIP."
    }
    $issPath = Join-Path $scriptDir 'installer\NotepadX.iss'
    if (-not (Test-Path -LiteralPath $issPath)) { throw "Inno Setup script not found: $issPath" }

    $baseName = "NotepadX-Setup-$Version-win64"
    $setupPath = Join-Path $OutputDir "$baseName.exe"
    if (Test-Path -LiteralPath $setupPath) { Remove-Item -LiteralPath $setupPath -Force }

    Write-Host "  ISCC    : $iscc"
    & $iscc "/DAppVersion=$Version" "/DSourceDir=$stageDir" "/DOutputDir=$OutputDir" "/DOutputBaseFilename=$baseName" $issPath
    if ($LASTEXITCODE -ne 0) { throw "Inno Setup compilation failed (exit code $LASTEXITCODE)." }
    if (-not (Test-Path -LiteralPath $setupPath)) { throw "Inno Setup finished but the expected file was not created: $setupPath" }
    $artifacts.Add($setupPath)
} else {
    $iscc = Find-Iscc -ExplicitPath '' -ErrorAction SilentlyContinue
    if ($iscc) {
        Write-Host ""
        Write-Host "Inno Setup was found. Re-run with -Setup to also build NotepadX-Setup-$Version-win64.exe." -ForegroundColor DarkGray
    }
}

# ---------------------------------------------------------------------------
# Checksums
# ---------------------------------------------------------------------------
Write-Step "Writing SHA256SUMS.txt"
$sumsPath = Join-Path $OutputDir 'SHA256SUMS.txt'
$lines = foreach ($artifact in $artifacts) {
    $hash = (Get-FileHash -LiteralPath $artifact -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $(Split-Path -Leaf $artifact)"
}
Set-Content -LiteralPath $sumsPath -Value $lines -Encoding ASCII

Write-Host ""
Write-Host "Done. Artifacts:" -ForegroundColor Green
foreach ($artifact in $artifacts) {
    $size = (Get-Item -LiteralPath $artifact).Length / 1MB
    Write-Host ("  {0}  ({1:N2} MB)" -f $artifact, $size)
}
Write-Host ("  {0}" -f $sumsPath)
Write-Host ""
Write-Host "The ZIP is portable: extract it and run install.ps1 (per-user install, no admin needed)." -ForegroundColor DarkGray