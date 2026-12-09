#Requires -Version 5.1
<#
.SYNOPSIS
    TetherDesk Official One-Click Deployment Script (Windows x64)
.DESCRIPTION
    Installs:
      1. TetherDesk CLI (`tether.exe`) from official GitHub Releases with SHA256 verification
      2. TetherDesk Desktop App (NSIS/MSI installer) [skip with $env:TETHERDESK_CLI_ONLY="1" or $env:TETHERDESK_NO_DESKTOP="1"]
      3. RustDesk (if not already installed, never overwrites existing config) [skip with $env:TETHERDESK_CLI_ONLY="1" or $env:TETHERDESK_NO_RUSTDESK="1"]
      4. EasyTier isolated runtime (`%USERPROFILE%\.tetherdesk\bin`) [skip with $env:TETHERDESK_NO_EASYTIER="1"]
.EXAMPLE
    irm https://raw.githubusercontent.com/1PengYuyan1/TetherDesk/main/scripts/install.ps1 | iex
#>

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Repo = if ($env:TETHERDESK_REPO) { $env:TETHERDESK_REPO } else { "1PengYuyan1/TetherDesk" }
$InstallDir = if ($env:TETHERDESK_INSTALL_DIR) { $env:TETHERDESK_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "TetherDesk\bin" }
$EasyTierBinDir = Join-Path $env:USERPROFILE ".tetherdesk\bin"

$InstallDesktop = $true
$InstallRustDesk = $true
$InstallEasyTier = $true

if ($env:TETHERDESK_CLI_ONLY -eq "1") {
    $InstallDesktop = $false
    $InstallRustDesk = $false
}
if ($env:TETHERDESK_NO_DESKTOP -eq "1") { $InstallDesktop = $false }
if ($env:TETHERDESK_NO_RUSTDESK -eq "1") { $InstallRustDesk = $false }
if ($env:TETHERDESK_NO_EASYTIER -eq "1") { $InstallEasyTier = $false }

$BaseUrl = "https://github.com/$Repo/releases/latest/download"
$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("tether-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TmpDir -Force | Out-Null

function Add-ToUserPath {
    param([string]$Dir)
    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $segments = @()
    if ($userPath) {
        $segments = $userPath -split ";" | Where-Object { $_ -ne "" }
    }
    if ($segments -notcontains $Dir) {
        $newPath = ($segments + $Dir) -join ";"
        [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
        Write-Host "  Added $Dir to User PATH"
    }
    if (($env:Path -split ";") -notcontains $Dir) {
        $env:Path = "$Dir;$env:Path"
    }
}

try {
    Write-Host "============================================================"
    Write-Host "  TetherDesk One-Click Deploy (Windows x86_64)"
    Write-Host "============================================================"

    # ------------------------------------------------------------
    # 1. TetherDesk CLI (`tether.exe`) with SHA256 verification
    # ------------------------------------------------------------
    Write-Host ""
    Write-Host "[1/4] Installing TetherDesk CLI (tether-windows-x86_64.zip)..."
    $cliZip = Join-Path $TmpDir "tether-windows-x86_64.zip"
    $cliSha = Join-Path $TmpDir "tether-windows-x86_64.zip.sha256"

    Invoke-WebRequest -Uri "$BaseUrl/tether-windows-x86_64.zip" -OutFile $cliZip -UseBasicParsing
    Invoke-WebRequest -Uri "$BaseUrl/tether-windows-x86_64.zip.sha256" -OutFile $cliSha -UseBasicParsing

    $expectedHash = ((Get-Content -Path $cliSha -Raw).Trim() -split "\s+")[0].ToLowerInvariant()
    $actualHash = (Get-FileHash -Path $cliZip -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($expectedHash -ne $actualHash) {
        throw "SHA256 mismatch! expected=$expectedHash actual=$actualHash"
    }
    Write-Host "  SHA256 verified ($actualHash)"

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    Expand-Archive -Path $cliZip -DestinationPath $InstallDir -Force
    Add-ToUserPath -Dir $InstallDir
    Write-Host "  OK Installed tether CLI -> $(Join-Path $InstallDir 'tether.exe')"

    # ------------------------------------------------------------
    # 2. TetherDesk Desktop App
    # ------------------------------------------------------------
    if ($InstallDesktop) {
        Write-Host ""
        Write-Host "[2/4] Installing TetherDesk Desktop App..."
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = "TetherDesk-Installer" }
        $exeAsset = $release.assets | Where-Object { $_.name -match '^TetherDesk_.*_x64-setup\.exe$' } | Select-Object -First 1
        $msiAsset = $release.assets | Where-Object { $_.name -match '^TetherDesk_.*_x64.*\.msi$' } | Select-Object -First 1

        if ($exeAsset) {
            $setupPath = Join-Path $TmpDir $exeAsset.name
            Write-Host "  Downloading $($exeAsset.name)..."
            Invoke-WebRequest -Uri $exeAsset.browser_download_url -OutFile $setupPath -UseBasicParsing
            Start-Process -FilePath $setupPath -ArgumentList "/S" -Wait
            Write-Host "  OK Installed TetherDesk Desktop App"
        } elseif ($msiAsset) {
            $msiPath = Join-Path $TmpDir $msiAsset.name
            Write-Host "  Downloading $($msiAsset.name)..."
            Invoke-WebRequest -Uri $msiAsset.browser_download_url -OutFile $msiPath -UseBasicParsing
            Start-Process -FilePath "msiexec.exe" -ArgumentList "/i `"$msiPath`" /passive /norestart" -Wait
            Write-Host "  OK Installed TetherDesk Desktop App (.msi)"
        } else {
            Write-Warning "Could not locate Windows Desktop installer in latest release; skipping Desktop App."
        }
    } else {
        Write-Host ""
        Write-Host "[2/4] Skipping TetherDesk Desktop App"
    }

    # ------------------------------------------------------------
    # 3. RustDesk (only if missing; never overwrites existing config)
    # ------------------------------------------------------------
    if ($InstallRustDesk) {
        Write-Host ""
        Write-Host "[3/4] Checking RustDesk..."
        $rdInstalled = (Get-Command rustdesk -ErrorAction SilentlyContinue) -or
                       (Test-Path "C:\Program Files\RustDesk\rustdesk.exe") -or
                       (Test-Path (Join-Path $env:LOCALAPPDATA "Programs\RustDesk\rustdesk.exe"))

        if ($rdInstalled) {
            Write-Host "  OK RustDesk already installed (kept untouched)."
        } elseif (Get-Command winget -ErrorAction SilentlyContinue) {
            Write-Host "  Installing RustDesk via Winget..."
            winget install --id RustDesk.RustDesk -e --accept-source-agreements --accept-package-agreements
            Write-Host "  OK Installed RustDesk via Winget"
        } else {
            Write-Host "  Winget not found; downloading official RustDesk MSI from GitHub Releases..."
            $rdRelease = Invoke-RestMethod -Uri "https://api.github.com/repos/rustdesk/rustdesk/releases/latest" -Headers @{ "User-Agent" = "TetherDesk-Installer" }
            $rdAsset = $rdRelease.assets | Where-Object { $_.name -match '^rustdesk-[0-9.]+-x86_64\.msi$' } | Select-Object -First 1
            if ($rdAsset) {
                $rdMsi = Join-Path $TmpDir $rdAsset.name
                Invoke-WebRequest -Uri $rdAsset.browser_download_url -OutFile $rdMsi -UseBasicParsing
                Start-Process -FilePath "msiexec.exe" -ArgumentList "/i `"$rdMsi`" /passive /norestart" -Wait
                Write-Host "  OK Installed RustDesk (.msi)"
            } else {
                Write-Warning "Could not resolve RustDesk MSI URL. Download manually from https://rustdesk.com/"
            }
        }
    } else {
        Write-Host ""
        Write-Host "[3/4] Skipping RustDesk"
    }

    # ------------------------------------------------------------
    # 4. EasyTier isolated runtime (%USERPROFILE%\.tetherdesk\bin)
    # ------------------------------------------------------------
    if ($InstallEasyTier) {
        Write-Host ""
        Write-Host "[4/4] Checking EasyTier runtime..."
        $localCore = Join-Path $EasyTierBinDir "easytier-core.exe"
        $localCli = Join-Path $EasyTierBinDir "easytier-cli.exe"
        $localPacketDll = Join-Path $EasyTierBinDir "Packet.dll"
        $localWintunDll = Join-Path $EasyTierBinDir "wintun.dll"
        $sysPacketDll = Join-Path $env:SystemRoot "System32\Packet.dll"

        $hasCompleteLocal = (Test-Path $localCore) -and (Test-Path $localCli) -and (Test-Path $localPacketDll) -and (Test-Path $localWintunDll)
        $sysCoreCmd = Get-Command easytier-core -ErrorAction SilentlyContinue
        $sysCliCmd = Get-Command easytier-cli -ErrorAction SilentlyContinue
        $hasCompleteSystem = $false
        if ($sysCoreCmd -and $sysCliCmd -and -not (Test-Path $localCore)) {
            $sysCoreDir = Split-Path -Parent $sysCoreCmd.Source
            $hasCompleteSystem = (Test-Path (Join-Path $sysCoreDir "Packet.dll")) -or (Test-Path $sysPacketDll)
        }

        if ($hasCompleteLocal) {
            Write-Host "  OK Isolated EasyTier runtime already present in $EasyTierBinDir"
        } elseif ($hasCompleteSystem) {
            Write-Host "  OK System EasyTier binaries already available; TetherDesk will run in isolated mode."
        } else {
            Write-Host "  Downloading official EasyTier runtime (binaries + Packet.dll / wintun.dll) into $EasyTierBinDir..."
            $etRelease = Invoke-RestMethod -Uri "https://api.github.com/repos/EasyTier/EasyTier/releases/latest" -Headers @{ "User-Agent" = "TetherDesk-Installer" }
            $etAsset = $etRelease.assets | Where-Object { $_.name -match '^easytier-windows-x86_64-.*\.zip$' } | Select-Object -First 1
            if ($etAsset) {
                $etZip = Join-Path $TmpDir $etAsset.name
                $etExtract = Join-Path $TmpDir "easytier"
                Invoke-WebRequest -Uri $etAsset.browser_download_url -OutFile $etZip -UseBasicParsing
                if ($etAsset.digest -and $etAsset.digest -match '^sha256:([0-9a-fA-F]{64})$') {
                    $expectedEtHash = $Matches[1].ToLowerInvariant()
                    $actualEtHash = (Get-FileHash -Path $etZip -Algorithm SHA256).Hash.ToLowerInvariant()
                    if ($expectedEtHash -ne $actualEtHash) {
                        throw "EasyTier SHA256 mismatch! expected=$expectedEtHash actual=$actualEtHash"
                    }
                    Write-Host "  EasyTier SHA256 verified ($actualEtHash)"
                }
                Expand-Archive -Path $etZip -DestinationPath $etExtract -Force
                $coreFile = Get-ChildItem -Path $etExtract -Recurse -Filter "easytier-core.exe" | Select-Object -First 1
                $cliFile = Get-ChildItem -Path $etExtract -Recurse -Filter "easytier-cli.exe" | Select-Object -First 1
                if ($coreFile -and $cliFile) {
                    New-Item -ItemType Directory -Path $EasyTierBinDir -Force | Out-Null
                    Copy-Item -Path $coreFile.FullName -Destination $localCore -Force
                    Copy-Item -Path $cliFile.FullName -Destination $localCli -Force
                    # Copy required Windows runtime sidecars (Packet.dll, wintun.dll, WinDivert64.sys, etc.)
                    $sidecars = Get-ChildItem -Path $coreFile.DirectoryName -File | Where-Object { $_.Extension -in @(".dll", ".sys") }
                    foreach ($sc in $sidecars) {
                        Copy-Item -Path $sc.FullName -Destination (Join-Path $EasyTierBinDir $sc.Name) -Force
                    }
                    Write-Host "  OK Installed EasyTier runtime (+ $($sidecars.Name -join ', ')) -> $EasyTierBinDir"
                } else {
                    Write-Warning "EasyTier archive layout unexpected; TetherDesk will auto-download on first run."
                }
            } else {
                Write-Warning "Could not resolve EasyTier release URL; TetherDesk will auto-download on first run."
            }
        }
    } else {
        Write-Host ""
        Write-Host "[4/4] Skipping EasyTier pre-download"
    }

    Write-Host ""
    Write-Host "============================================================"
    Write-Host "  TetherDesk deployment complete!"
    Write-Host "============================================================"
    & (Join-Path $InstallDir "tether.exe") --version
    Write-Host ""
    Write-Host "Next steps:"
    Write-Host "  1. Open a new terminal window (so PATH refreshes)"
    Write-Host "  2. Launch TetherDesk Desktop or run: tether init --no-service --no-tun"
    Write-Host "  3. On another machine, run:          tether join '<invite-token>' --no-service --no-tun"
    Write-Host "  4. Check environment health:         tether doctor"
}
finally {
    if (Test-Path $TmpDir) {
        Remove-Item -Path $TmpDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
