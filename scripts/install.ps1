#Requires -Version 5.1
<#
.SYNOPSIS
    Installs NotepadX for the current user (no administrator rights required).

.DESCRIPTION
    Run this script from the extracted portable package folder (next to
    notepadx.exe), or pass -SourceDir. It copies the program to
    %LOCALAPPDATA%\Programs\NotepadX, creates a Start Menu shortcut, registers
    NotepadX under "Installed apps" (HKCU) and installs an uninstaller.

    Optional switches:
      -DesktopShortcut   also create a desktop shortcut
      -AddToPath         add the install folder to the user's PATH
      -ContextMenu       add "Open with NotepadX" to the file context menu
      -InstallDir <dir>  install somewhere else (per-user folder recommended)
      -Force             close a running NotepadX before copying files
      -NoLaunch          do not start NotepadX after installation
      -NoPause           do not wait for Enter at the end

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File .\install.ps1

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File .\install.ps1 -DesktopShortcut -ContextMenu
#>
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'Programs\NotepadX'),
    [string]$SourceDir,
    [switch]$DesktopShortcut,
    [switch]$NoStartMenuShortcut,
    [switch]$AddToPath,
    [switch]$ContextMenu,
    [switch]$Force,
    [switch]$NoLaunch,
    [switch]$NoPause
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$scriptDir = $PSScriptRoot

# ---------------------------------------------------------------------------
# Locate the package files and version
# ---------------------------------------------------------------------------
if (-not $SourceDir) {
    $SourceDir = $scriptDir
    if (-not (Test-Path -LiteralPath (Join-Path $SourceDir 'notepadx.exe'))) {
        # Allow running directly from a source checkout after `cargo build --release`.
        $devExe = Join-Path (Split-Path -Parent $scriptDir) 'target\release\notepadx.exe'
        if (Test-Path -LiteralPath $devExe) { $SourceDir = Split-Path -Parent $devExe }
    }
}
if (-not (Test-Path -LiteralPath $SourceDir)) { throw "Source folder not found: $SourceDir" }
$SourceDir = (Resolve-Path -LiteralPath $SourceDir).Path

$sourceExe = Join-Path $SourceDir 'notepadx.exe'
if (-not (Test-Path -LiteralPath $sourceExe)) {
    throw "notepadx.exe was not found in '$SourceDir'. Run this script from the extracted package folder or pass -SourceDir."
}

$version = '0.0.0'
$versionFile = Join-Path $SourceDir 'version.txt'
if (Test-Path -LiteralPath $versionFile) {
    $version = (Get-Content -LiteralPath $versionFile -Raw).Trim()
} else {
    $cargoToml = Join-Path (Split-Path -Parent $scriptDir) 'Cargo.toml'
    if (Test-Path -LiteralPath $cargoToml) {
        $cargoText = Get-Content -LiteralPath $cargoToml -Raw
        if ($cargoText -match '(?m)^\s*version\s*=\s*"([^"]+)"') { $version = $Matches[1] }
    }
}

$uninstallerSource = Join-Path $SourceDir 'uninstall.ps1'
if (-not (Test-Path -LiteralPath $uninstallerSource)) {
    $fallbackUninstaller = Join-Path $scriptDir 'uninstall.ps1'
    if (Test-Path -LiteralPath $fallbackUninstaller) {
        $uninstallerSource = $fallbackUninstaller
    } else {
        throw "uninstall.ps1 was not found in '$SourceDir' or '$scriptDir'. The package is incomplete."
    }
}

# ---------------------------------------------------------------------------
# Normalize paths and make sure the target is not the source folder
# ---------------------------------------------------------------------------
$InstallDir = [System.IO.Path]::GetFullPath($InstallDir)
$InstallDir = $InstallDir.TrimEnd('\')
if (-not $InstallDir) { throw "Invalid -InstallDir." }
if ($InstallDir -ieq $SourceDir.TrimEnd('\')) {
    throw "The install folder must be different from the source folder ($SourceDir)."
}
$exeDest = Join-Path $InstallDir 'notepadx.exe'

Write-Host "NotepadX $version installer" -ForegroundColor White
Write-Host "  from : $SourceDir"
Write-Host "  to   : $InstallDir"

# ---------------------------------------------------------------------------
# Close a running instance if needed
# ---------------------------------------------------------------------------
$running = @(Get-Process -Name 'notepadx' -ErrorAction SilentlyContinue)
if ($running.Count -gt 0) {
    if (-not $Force) {
        throw "NotepadX is currently running. Close it and run the installer again, or pass -Force to terminate it."
    }
    Write-Host "Closing running NotepadX process(es)..." -ForegroundColor Yellow
    $running | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 400
}

# ---------------------------------------------------------------------------
# Copy program files
# ---------------------------------------------------------------------------
New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null

foreach ($proc in @(Get-Process -Name 'notepadx' -ErrorAction SilentlyContinue)) {
    if ($proc.Path -and ($proc.Path -ieq $exeDest)) {
        throw "NotepadX is still running from $exeDest. Close it and try again."
    }
}

Copy-Item -LiteralPath $sourceExe -Destination $exeDest -Force
foreach ($name in @('README.md', 'LICENSE', 'version.txt')) {
    $src = Join-Path $SourceDir $name
    if (Test-Path -LiteralPath $src) { Copy-Item -LiteralPath $src -Destination (Join-Path $InstallDir $name) -Force }
}
$sourceSamples = Join-Path $SourceDir 'samples'
if (Test-Path -LiteralPath $sourceSamples) {
    $destSamples = Join-Path $InstallDir 'samples'
    if (Test-Path -LiteralPath $destSamples) { Remove-Item -LiteralPath $destSamples -Recurse -Force }
    Copy-Item -LiteralPath $sourceSamples -Destination $destSamples -Recurse -Force
}
Copy-Item -LiteralPath $uninstallerSource -Destination (Join-Path $InstallDir 'uninstall.ps1') -Force

# ---------------------------------------------------------------------------
# Shortcuts
# ---------------------------------------------------------------------------
$shell = New-Object -ComObject WScript.Shell
$startMenuLink = $null
if (-not $NoStartMenuShortcut) {
    $programsDir = [Environment]::GetFolderPath('Programs')
    if (-not (Test-Path -LiteralPath $programsDir)) { New-Item -ItemType Directory -Path $programsDir -Force | Out-Null }
    $startMenuLink = Join-Path $programsDir 'NotepadX.lnk'
    $shortcut = $shell.CreateShortcut($startMenuLink)
    $shortcut.TargetPath = $exeDest
    $shortcut.WorkingDirectory = $InstallDir
    $shortcut.IconLocation = "$exeDest,0"
    $shortcut.Description = 'NotepadX text editor'
    $shortcut.Save()
    Write-Host "Start Menu shortcut: $startMenuLink"
}

$desktopLink = $null
if ($DesktopShortcut) {
    $desktopDir = [Environment]::GetFolderPath('Desktop')
    if ($desktopDir) {
        if (-not (Test-Path -LiteralPath $desktopDir)) { New-Item -ItemType Directory -Path $desktopDir -Force | Out-Null }
        $desktopLink = Join-Path $desktopDir 'NotepadX.lnk'
        $shortcut = $shell.CreateShortcut($desktopLink)
        $shortcut.TargetPath = $exeDest
        $shortcut.WorkingDirectory = $InstallDir
        $shortcut.IconLocation = "$exeDest,0"
        $shortcut.Description = 'NotepadX text editor'
        $shortcut.Save()
        Write-Host "Desktop shortcut  : $desktopLink"
    } else {
        Write-Warning "Desktop folder was not found; skipping desktop shortcut."
    }
}

# ---------------------------------------------------------------------------
# Registry (all per-user, HKCU)
# ---------------------------------------------------------------------------
function Ensure-RegKey([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path)) { New-Item -Path $Path -Force | Out-Null }
}
function Set-RegDefault([string]$Path, [string]$Value) {
    Ensure-RegKey $Path
    Set-ItemProperty -LiteralPath $Path -Name '(default)' -Value $Value
}
function Set-RegString([string]$Path, [string]$Name, [string]$Value) {
    Ensure-RegKey $Path
    New-ItemProperty -LiteralPath $Path -Name $Name -Value $Value -PropertyType String -Force | Out-Null
}
function Set-RegDword([string]$Path, [string]$Name, [int]$Value) {
    Ensure-RegKey $Path
    New-ItemProperty -LiteralPath $Path -Name $Name -Value $Value -PropertyType DWord -Force | Out-Null
}

$hku = 'Registry::HKEY_CURRENT_USER'

# "Open with" application registration
$appClassKey = "$hku\Software\Classes\Applications\notepadx.exe"
Set-RegDefault $appClassKey 'NotepadX'
Set-RegString $appClassKey 'FriendlyAppName' 'NotepadX'
Set-RegDefault "$appClassKey\DefaultIcon" "$exeDest,0"
Set-RegDefault "$appClassKey\shell\open\command" "`"$exeDest`" `"%1`""

# App Paths: makes Win+R -> notepadx work
$appPathsKey = "$hku\Software\Microsoft\Windows\CurrentVersion\App Paths\notepadx.exe"
Set-RegDefault $appPathsKey $exeDest
Set-RegString $appPathsKey 'Path' $InstallDir

# Optional context menu entry
$contextKey = "$hku\Software\Classes\*\shell\NotepadX"
if ($ContextMenu) {
    Set-RegDefault $contextKey 'Open with NotepadX'
    Set-RegString $contextKey 'Icon' "`"$exeDest`""
    Set-RegDefault "$contextKey\command" "`"$exeDest`" `"%1`""
    Write-Host "Context menu entry: Open with NotepadX"
}

# Uninstall entry shown in Settings > Apps
$uninstallKey = "$hku\Software\Microsoft\Windows\CurrentVersion\Uninstall\NotepadX"
$uninstallCmd = "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$InstallDir\uninstall.ps1`""
$totalSize = 0
Get-ChildItem -LiteralPath $InstallDir -Recurse -File -ErrorAction SilentlyContinue | ForEach-Object { $totalSize += $_.Length }
$sizeKb = [int][Math]::Ceiling($totalSize / 1KB)
Set-RegDefault $uninstallKey 'NotepadX'
Set-RegString $uninstallKey 'DisplayName' 'NotepadX'
Set-RegString $uninstallKey 'DisplayVersion' $version
Set-RegString $uninstallKey 'Publisher' 'JulianOnDuck'
Set-RegString $uninstallKey 'InstallLocation' $InstallDir
Set-RegString $uninstallKey 'DisplayIcon' "`"$exeDest`""
Set-RegString $uninstallKey 'UninstallString' $uninstallCmd
Set-RegString $uninstallKey 'QuietUninstallString' "$uninstallCmd -Quiet"
Set-RegString $uninstallKey 'URLInfoAbout' 'https://github.com/JulianOnDuck/NotepadX'
Set-RegString $uninstallKey 'InstallDate' (Get-Date -Format 'yyyyMMdd')
Set-RegDword $uninstallKey 'EstimatedSize' $sizeKb
Set-RegDword $uninstallKey 'NoModify' 1
Set-RegDword $uninstallKey 'NoRepair' 1

# Optional: add install folder to the user's PATH
if ($AddToPath) {
    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    $entries = @()
    if ($userPath) { $entries = @($userPath -split ';' | Where-Object { $_ -ne '' }) }
    $alreadyThere = $false
    foreach ($entry in $entries) {
        if ($entry.TrimEnd('\') -ieq $InstallDir) { $alreadyThere = $true; break }
    }
    if (-not $alreadyThere) {
        $newPath = (@($entries) + $InstallDir) -join ';'
        [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
        Write-Host "Added to user PATH: $InstallDir"
    } else {
        Write-Host "Already in user PATH  : $InstallDir"
    }
}

# Install manifest used by uninstall.ps1
$manifest = [ordered]@{
    name              = 'NotepadX'
    version           = $version
    installDir        = $InstallDir
    installedAt       = (Get-Date).ToString('o')
    startMenuShortcut = $startMenuLink
    desktopShortcut   = $desktopLink
    addToPath         = [bool]$AddToPath
    contextMenu       = [bool]$ContextMenu
}
$manifest | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $InstallDir 'install-manifest.json') -Encoding UTF8

# ---------------------------------------------------------------------------
# Done
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "NotepadX $version installed successfully." -ForegroundColor Green
Write-Host "  Program : $exeDest"
Write-Host "  Remove  : Settings > Apps > Installed apps > NotepadX"
Write-Host "            or run: powershell -ExecutionPolicy Bypass -File `"$InstallDir\uninstall.ps1`""

if (-not $NoLaunch) {
    Start-Process -FilePath $exeDest -WorkingDirectory $InstallDir
}
if (-not $NoPause) {
    Write-Host ""
    Read-Host 'Press Enter to close' | Out-Null
}