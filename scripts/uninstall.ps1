#Requires -Version 5.1
<#
.SYNOPSIS
    Uninstalls NotepadX for the current user.

.DESCRIPTION
    Removes the program files, shortcuts, per-user registry entries and the
    user PATH entry added by install.ps1. User settings in %APPDATA%\NotepadX
    are kept unless -PurgeConfig is passed.

.PARAMETER InstallDir
    NotepadX installation folder. Defaults to the folder containing this
    script (or the installDir recorded in install-manifest.json).

.PARAMETER PurgeConfig
    Also delete the user settings folder %APPDATA%\NotepadX.

.PARAMETER Force
    Close a running NotepadX before removing files.

.PARAMETER Quiet
    Do not wait for Enter at the end (used by QuietUninstallString).

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File .\uninstall.ps1 -Quiet
#>
[CmdletBinding()]
param(
    [string]$InstallDir,
    [switch]$PurgeConfig,
    [switch]$Force,
    [switch]$Quiet,
    [switch]$NoPause
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$scriptDir = $PSScriptRoot

function Get-ManifestString {
    param($Object, [string]$Name)
    if ($null -eq $Object) { return $null }
    $prop = $Object.PSObject.Properties[$Name]
    if ($prop -and $prop.Value) { return [string]$prop.Value }
    return $null
}

function Remove-RegKeyIfExists([string]$Path) {
    if (Test-Path -LiteralPath $Path) {
        Remove-Item -LiteralPath $Path -Recurse -Force -ErrorAction SilentlyContinue
    }
}

# ---------------------------------------------------------------------------
# Resolve install folder + manifest
# ---------------------------------------------------------------------------
$manifest = $null

function Read-ManifestFrom([string]$Dir) {
    $path = Join-Path $Dir 'install-manifest.json'
    if (Test-Path -LiteralPath $path) {
        try { return (Get-Content -LiteralPath $path -Raw | ConvertFrom-Json) } catch { return $null }
    }
    return $null
}

if (-not $InstallDir) {
    $manifest = Read-ManifestFrom $scriptDir
    $fromManifest = Get-ManifestString $manifest 'installDir'
    if ($fromManifest) {
        $InstallDir = $fromManifest
    } elseif (Test-Path -LiteralPath (Join-Path $scriptDir 'notepadx.exe')) {
        $InstallDir = $scriptDir
    } else {
        throw "Cannot determine the NotepadX installation folder. Pass -InstallDir."
    }
} else {
    $manifest = Read-ManifestFrom $InstallDir
}

$InstallDir = [System.IO.Path]::GetFullPath($InstallDir).TrimEnd('\')
if (-not $InstallDir) { throw "Invalid -InstallDir." }
if (-not $manifest) { $manifest = Read-ManifestFrom $InstallDir }

Write-Host "Uninstalling NotepadX from: $InstallDir"

# ---------------------------------------------------------------------------
# Determine whether this really is a NotepadX folder
# ---------------------------------------------------------------------------
$looksInstalled = (Test-Path -LiteralPath (Join-Path $InstallDir 'notepadx.exe')) -or
                  (Test-Path -LiteralPath (Join-Path $InstallDir 'install-manifest.json'))
if (-not $looksInstalled) {
    Write-Warning "'$InstallDir' does not look like a NotepadX installation folder; its files will be left alone."
    $removeFiles = $false
} else {
    $removeFiles = $true
}

# ---------------------------------------------------------------------------
# Close running instances
# ---------------------------------------------------------------------------
$running = @(Get-Process -Name 'notepadx' -ErrorAction SilentlyContinue)
if ($running.Count -gt 0) {
    if (-not $Force) {
        throw "NotepadX is currently running. Close it and run the uninstaller again, or pass -Force to terminate it."
    }
    Write-Host "Closing running NotepadX process(es)..." -ForegroundColor Yellow
    $running | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 400
}

# ---------------------------------------------------------------------------
# Remove shortcuts
# ---------------------------------------------------------------------------
$shortcutCandidates = @()
foreach ($name in @('startMenuShortcut', 'desktopShortcut')) {
    $value = Get-ManifestString $manifest $name
    if ($value) { $shortcutCandidates += $value }
}
$programsDir = [Environment]::GetFolderPath('Programs')
if ($programsDir) { $shortcutCandidates += (Join-Path $programsDir 'NotepadX.lnk') }
$desktopDir = [Environment]::GetFolderPath('Desktop')
if ($desktopDir) { $shortcutCandidates += (Join-Path $desktopDir 'NotepadX.lnk') }

foreach ($link in ($shortcutCandidates | Select-Object -Unique)) {
    if ($link -and (Test-Path -LiteralPath $link)) {
        Remove-Item -LiteralPath $link -Force -ErrorAction SilentlyContinue
        Write-Host "Removed shortcut: $link"
    }
}

# ---------------------------------------------------------------------------
# Remove per-user registry entries
# ---------------------------------------------------------------------------
$hku = 'Registry::HKEY_CURRENT_USER'
$regKeys = @(
    "$hku\Software\Microsoft\Windows\CurrentVersion\Uninstall\NotepadX",
    "$hku\Software\Microsoft\Windows\CurrentVersion\App Paths\notepadx.exe",
    "$hku\Software\Classes\Applications\notepadx.exe",
    "$hku\Software\Classes\*\shell\NotepadX"
)
foreach ($key in $regKeys) { Remove-RegKeyIfExists $key }

# ---------------------------------------------------------------------------
# Remove install folder from the user PATH
# ---------------------------------------------------------------------------
$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if ($userPath) {
    $rawEntries = @($userPath -split ';')
    $nonEmpty = @($rawEntries | Where-Object { $_ -ne '' })
    $kept = @($nonEmpty | Where-Object { $_.TrimEnd('\') -ine $InstallDir })
    if ($kept.Count -ne $nonEmpty.Count) {
        [Environment]::SetEnvironmentVariable('Path', ($kept -join ';'), 'User')
        Write-Host "Removed from user PATH: $InstallDir"
    }
}

# ---------------------------------------------------------------------------
# Remove program files
# ---------------------------------------------------------------------------
if ($removeFiles) {
    $current = (Get-Location).Path
    if ($current -ieq $InstallDir -or $current.StartsWith($InstallDir + '\', [System.StringComparison]::OrdinalIgnoreCase)) {
        Set-Location $env:TEMP
    }
    $removed = $false
    try {
        Remove-Item -LiteralPath $InstallDir -Recurse -Force -ErrorAction Stop
        $removed = $true
    } catch {
        # The folder (or this script) can be locked briefly while running;
        # let cmd.exe finish the cleanup after this process exits.
        $escaped = $InstallDir.Replace('"', '""')
        $cmd = "ping 127.0.0.1 -n 3 >nul & rmdir /s /q `"$escaped`""
        Start-Process -FilePath 'cmd.exe' -ArgumentList "/c $cmd" -WindowStyle Hidden | Out-Null
        Write-Host "Scheduled folder cleanup in the background: $InstallDir"
    }
    if ($removed) { Write-Host "Removed program files: $InstallDir" }
}

# ---------------------------------------------------------------------------
# Optional: remove user settings
# ---------------------------------------------------------------------------
$configDir = Join-Path $env:APPDATA 'NotepadX'
if ($PurgeConfig) {
    if (Test-Path -LiteralPath $configDir) {
        Remove-Item -LiteralPath $configDir -Recurse -Force -ErrorAction SilentlyContinue
        Write-Host "Removed user settings: $configDir"
    }
} elseif (Test-Path -LiteralPath $configDir) {
    Write-Host "Kept user settings: $configDir (pass -PurgeConfig to remove them)."
}

Write-Host ""
Write-Host "NotepadX was uninstalled." -ForegroundColor Green

if (-not $Quiet -and -not $NoPause) {
    Write-Host ""
    Read-Host 'Press Enter to close' | Out-Null
}