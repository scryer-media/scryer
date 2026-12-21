param(
  [Parameter(Mandatory)]
  [ValidateSet("x86_64", "arm64")]
  [string]$Architecture,
  [Parameter(Mandatory)]
  [string]$BinaryDir,
  [Parameter(Mandatory)]
  [string]$Version
)

$ErrorActionPreference = "Stop"
$prefix = "scryer-windows-$Architecture"
$stage = "$prefix-stage"
New-Item -ItemType Directory -Path $stage | Out-Null
Copy-Item -LiteralPath "$BinaryDir\scryer.exe", "$BinaryDir\scryer-tray.exe", "LICENSE" -Destination $stage

@"
scryer for Windows
==================

Desktop Quick Start
-------------------
1. Double-click scryer-tray.exe.
2. Scryer starts locally and opens http://localhost:8080.
3. The tray menu can open, stop, restart, or exit Scryer.

The tray keeps desktop data, logs, and runtime state in:

    %LOCALAPPDATA%\ScryerMedia\Scryer

It uses the ScryerMedia.Scryer.Desktop.v1 Credential Manager namespace.
It never reads or changes legacy portable Scryer data.

Command-Line Use
----------------
scryer.exe remains available for terminals and automation. It uses its
existing default data directory unless you pass --data-dir:

    scryer.exe --data-dir C:\scryer-data

Release Verification
--------------------
For official releases, check the Scryer Media LLC digital signatures on
the Windows executables and installers. Verify the published SHA-256
checksums and GitHub build provenance before installing.

Encryption Key
--------------
Scryer encrypts passwords and API keys stored in its database.
On first run an encryption key is auto-generated and stored
securely by Windows. No manual key management is needed.

To override the key (advanced), set the environment variable
SCRYER_ENCRYPTION_KEY before starting scryer.

Long Paths
----------
scryer.exe is long-path-aware. Windows must also have long paths
enabled system-wide (LongPathsEnabled=1) for paths beyond the
legacy 260-character limit to work reliably.

Environment Variables
---------------------
SCRYER_MOVIES_PATH      Movies directory
SCRYER_SERIES_PATH      Series directory
SCRYER_BIND             Listen address (default: 127.0.0.1:8080)
SCRYER_OPEN_BROWSER     Set to "false" to disable auto-open
SCRYER_DB_PATH          Override database path (advanced)
"@ | Set-Content -Path "$stage\README.txt" -Encoding UTF8
Copy-Item -LiteralPath "$BinaryDir\scryer-setup.exe" -Destination "$prefix-setup.exe"

# Use the same flat payload for downloads and in-app upgrades.
Compress-Archive -Path "$stage\*" -DestinationPath "$prefix.zip"
tar --create --gzip --file "$prefix-portable.tar.gz" --directory $stage scryer.exe scryer-tray.exe LICENSE README.txt
if ($LASTEXITCODE -ne 0) { throw "Failed to create the portable tarball" }

Copy-Item "crates\scryer\resources\windows\scryer.ico" -Destination $stage
$msiArch = if ($Architecture -eq "x86_64") { "x64" } else { "arm64" }
.\packaging\windows\build-msi.ps1 -Architecture $msiArch -StageDir $stage -Version $Version `
  -OutputPath (Join-Path $PWD "$prefix.msi") -DistributionOwner msi
.\packaging\windows\build-msi.ps1 -Architecture $msiArch -StageDir $stage -Version $Version `
  -OutputPath (Join-Path $PWD "$prefix-winget.msi") -DistributionOwner winget
