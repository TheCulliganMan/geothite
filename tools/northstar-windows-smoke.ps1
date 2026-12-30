# NSIS registers an HKCU uninstall entry and a Start shortcut. Run only on a
# disposable hosted runner. All fixtures, downloads and installs stay private.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if (!$IsWindows -or $env:GITHUB_ACTIONS -cne 'true' -or $env:RUNNER_KIND -cne 'github-hosted') {
    throw 'Requires the Northstar Windows installer workflow on a hosted Windows runner.'
}
$release = (Get-Content -LiteralPath "$PSScriptRoot/northstar-release.json" -Raw | ConvertFrom-Json).desktop
if ($env:EXPECTED -cnotmatch '^[0-9a-f]{64}$' -or $env:VERSION -cnotmatch '^[0-9]{10}$') {
    throw 'Invalid installer checksums or release pair.'
}
$work = (New-Item -ItemType Directory -Path "$env:RUNNER_TEMP/northstar-windows").FullName
$site = 'https://geothite.ryanculligan.com/downloads'
$saves = "$work\profile\Geothite\saves"
$cache = "$work\profile\Geothite\northstar-updates\$env:VERSION"

function Assert-NorthstarDigest([string]$Path, [string]$Digest) {
    if ((Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash -ne $Digest) {
        throw "Checksum mismatch for $Path"
    }
}

function Get-NorthstarDownload([string]$Relative, [string]$Path, [string]$Digest) {
    & curl.exe --fail --silent --show-error --max-time 180 --retry 2 "$site/$Relative" -o $Path
    if ($LASTEXITCODE -ne 0) { throw "Download failed for $Relative" }
    if ($Digest) { Assert-NorthstarDigest $Path $Digest }
}

function Invoke-NorthstarProcess([string]$Program, [string]$Arguments, [string]$Log) {
    $logs = @{ RedirectStandardOutput = "$work\$Log.out"; RedirectStandardError = "$work\$Log.err" }
    $process = Start-Process -FilePath $Program -ArgumentList $Arguments -WindowStyle Hidden -PassThru @logs
    if (!$process.WaitForExit(120000)) {
        $process.Kill()
        throw "Timed out running $Program"
    }
    if ($process.ExitCode -ne 0) { throw "$Program failed. $(Get-Content -LiteralPath "$work\$Log.err" -Raw)" }
}

function Test-NorthstarInstall([string]$Name, [string]$Version, [string]$Pack) {
    $directory = "$work\$Name"
    # NSIS requires /D to be the final, unquoted argument.
    Invoke-NorthstarProcess "$directory.exe" "/S /D=$directory" "$Name-install"
    Assert-NorthstarDigest "$directory\core-modular.crystalpack" $Pack
    Invoke-NorthstarProcess "$directory\Northstar.exe" '--check-installation' "$Name-check"
    $lines = Get-Content -LiteralPath "$work\$Name-check.out"
    $slot = @($lines | Where-Object { $_.StartsWith('Save: ') })
    $versions = @($lines | Where-Object { $_.StartsWith('Northstar release: ') })
    if ($slot.Count -ne 1 -or (($Name -eq 'current' -or $versions.Count -gt 0) -and
        ($versions.Count -ne 1 -or $versions[0] -cne "Northstar release: $Version"))) {
        throw "Unexpected $Name installation report"
    }
    if ($Name -eq 'current' -and $update.PSObject.Properties['views'] -and
        $lines -cnotcontains 'Northstar views: 2D + 3D') {
        throw 'The installed Windows renderer does not match the signed desktop views.'
    }
    $path = $slot[0].Substring(6)
    if ([IO.Path]::GetDirectoryName($path) -ne $saves -or
        [IO.Path]::GetFileName($path) -cnotmatch "^[a-zA-Z0-9_+-]{1,16}-$Pack-[0-9a-f]{64}\.crystalsave$") {
        throw "Unexpected $Name save path"
    }
    return $path
}

Get-NorthstarDownload "Northstar-Windows.exe?v=$env:VERSION" "$work\current.exe" $env:EXPECTED
[void][IO.Directory]::CreateDirectory($cache)
Get-NorthstarDownload 'updates/windows.signed' "$cache\release.signed" ''
# Verify the current installer against the project's public key before running
# it.
$signed = @'
import { readFileSync } from 'node:fs';
import { readUpdate } from './tools/northstar-release.mjs';
console.log(JSON.stringify(readUpdate(readFileSync(process.argv[2]), 'windows')));
'@ | node --input-type=module - "$cache\release.signed"
if ($LASTEXITCODE -ne 0) { throw 'Invalid signed Windows update.' }
$update = $signed | ConvertFrom-Json
if ($update.version -ne [long]$env:VERSION -or $update.installer -cne $env:EXPECTED) { throw 'Installer is not the signed Windows release.' }

# No GPU is needed to verify the pack and compare the installed files with the
# content-addressed update. Only use URLs derived from the checked installers.
$buildData = $env:LOCALAPPDATA
$env:LOCALAPPDATA = "$work\profile"
[void][IO.Directory]::CreateDirectory($saves)
$current = Test-NorthstarInstall current $env:VERSION $release.raw
$newDigest = (Get-FileHash -LiteralPath "$work\current\Northstar.exe").Hash.ToLowerInvariant()
$entry = $update.files[0]
Get-NorthstarDownload "updates/$entry" "$cache\Northstar.exe" $entry
Get-NorthstarDownload "updates/$($release.raw)" "$cache\core-modular.crystalpack" $release.raw
if ($entry -cne $newDigest) {
    # A game over the legacy per-file limit has a signed update launcher.
    # Exercise its extraction using the installer already authenticated above.
    $env:NORTHSTAR_OFFLINE_INSTALLER = "$work\current.exe"
    Invoke-NorthstarProcess "$cache\Northstar.exe" '--check-installation' 'update-check'
    Remove-Item Env:NORTHSTAR_OFFLINE_INSTALLER
    $private = "$work\profile\Geothite\windows-releases\$env:EXPECTED\northstar"
    Assert-NorthstarDigest "$private\Northstar.exe" $newDigest
    Assert-NorthstarDigest "$private\core-modular.crystalpack" $release.raw
}
$env:LOCALAPPDATA = $buildData
