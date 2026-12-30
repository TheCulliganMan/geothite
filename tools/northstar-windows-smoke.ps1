# NSIS registers an HKCU uninstall entry and a Start shortcut. Run only on a
# disposable hosted runner. All fixtures, downloads and installs stay private.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if (!$IsWindows -or $env:GITHUB_ACTIONS -cne 'true' -or $env:RUNNER_KIND -cne 'github-hosted') {
    throw 'Requires the Northstar Windows installer workflow on a hosted Windows runner.'
}
$release = (Get-Content -LiteralPath "$PSScriptRoot/northstar-release.json" -Raw | ConvertFrom-Json).desktop
if ($env:EXPECTED -cnotmatch '^[0-9a-f]{64}$' -or $env:PREVIOUS -cnotmatch '^[0-9a-f]{64}$' -or
    $env:OLD -cnotmatch '^northstar-[a-z0-9-]+$' -or $env:OLD -cne $release.previousRelease -or
    $env:VERSION -cne [string]$release.version -or $release.version -le $release.previousVersion) {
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
    if ($Name -eq 'previous') {
        # Daybreak shipped before --check-installation printed a release.
        # Pin the executable from the previous verified windows.signed.
        Assert-NorthstarDigest "$directory\Northstar.exe" $release.previousWindowsClient
    }
    Invoke-NorthstarProcess "$directory\Northstar.exe" '--check-installation' "$Name-check"
    $lines = Get-Content -LiteralPath "$work\$Name-check.out"
    $slot = @($lines | Where-Object { $_.StartsWith('Save: ') })
    $versions = @($lines | Where-Object { $_.StartsWith('Northstar release: ') })
    if ($slot.Count -ne 1 -or (($Name -eq 'current' -or $versions.Count -gt 0) -and
        ($versions.Count -ne 1 -or $versions[0] -cne "Northstar release: $Version"))) {
        throw "Unexpected $Name installation report"
    }
    if ($Name -eq 'current' -and $release.PSObject.Properties['views'] -and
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

$archive = "releases/$env:OLD"
Get-NorthstarDownload "$archive/SHA256SUMS.txt" "$work\previous.txt" $release.previousChecksums
if ((Get-Content -LiteralPath "$work\previous.txt") -cnotcontains "$env:PREVIOUS  Northstar-Windows.exe") {
    throw 'Archived Windows installer checksum does not match the release.'
}
Get-NorthstarDownload "$archive/Northstar-Windows.exe" "$work\previous.exe" $env:PREVIOUS
Get-NorthstarDownload "Northstar-Windows.exe?v=$env:VERSION" "$work\current.exe" $env:EXPECTED
[void][IO.Directory]::CreateDirectory($cache)
Get-NorthstarDownload 'updates/windows.signed' "$cache\release.signed" ''
# Verify the current installer against the project's public key before running
# it. The previous client will authenticate these same bytes independently.
$signed = @'
import { readFileSync } from 'node:fs';
import { readUpdate } from './tools/northstar-release.mjs';
console.log(JSON.stringify(readUpdate(readFileSync(process.argv[2]), 'windows')));
'@ | node --input-type=module - "$cache\release.signed"
if ($LASTEXITCODE -ne 0) { throw 'Invalid signed Windows update.' }
$update = $signed | ConvertFrom-Json
if ($update.installer -cne $env:EXPECTED) { throw 'Installer is not the signed Windows release.' }

# No GPU is needed to verify the pack and compare the installed files with the
# content-addressed update. Only use URLs derived from the checked installers.
$buildData = $env:LOCALAPPDATA
$env:LOCALAPPDATA = "$work\profile"
[void][IO.Directory]::CreateDirectory($saves)
$previous = Test-NorthstarInstall previous $release.previousVersion $release.previousPack
$current = Test-NorthstarInstall current $release.version $release.raw
$env:LOCALAPPDATA = $buildData
$oldBinary = "$work\previous\Northstar.exe"
$oldDigest = (Get-FileHash -LiteralPath $oldBinary).Hash
$newDigest = (Get-FileHash -LiteralPath "$work\current\Northstar.exe").Hash.ToLowerInvariant()
if ($update.files[0] -cne $newDigest) { throw 'Windows client differs from the signed executable.' }
Get-NorthstarDownload "updates/$newDigest" "$cache\Northstar.exe" $newDigest
Get-NorthstarDownload "updates/$($release.raw)" "$cache\core-modular.crystalpack" $release.raw

$env:NORTHSTAR_PREVIOUS_PACK = "$work\previous\core-modular.crystalpack"
$env:CRYSTAL_POLISH_TARGET = "$work\current\core-modular.crystalpack"
$env:NORTHSTAR_UPGRADE_FIXTURES = "$work\fixtures"
$check = if ($previous -eq $current) { 'desktop_code_update_keeps_the_existing_slot' } else { 'desktop_update_imports_previous_checkpoint' }
& 'C:\Program Files\Git\usr\bin\df.exe' -h .
if (Test-Path -LiteralPath 'target') { & 'C:\Program Files\Git\usr\bin\du.exe' -sh target }
$volume = Get-PSDrive -Name (Get-Location).Drive.Name
$size = $volume.Used + $volume.Free
if ($volume.Free -lt $size * 0.15 -or ($size -ge 500GB -and $volume.Free -lt 100GB)) {
    throw 'Insufficient free space for the checkpoint test.'
}
cargo test --locked -p crystal-runtime --test harbor_saves $check -- --ignored --exact
if ($LASTEXITCODE -ne 0) { throw 'Desktop save certification failed.' }
$target = "$work\fixtures\current.crystalsave"
$source = if ($previous -eq $current) { $target } else { "$work\fixtures\previous.crystalsave" }
foreach ($suffix in @('', '.bak')) { [IO.File]::Copy($source, "$previous$suffix", $false) }

# Only normal startup checks the Ed25519 signature and launches the newer
# executable. Migration runs before graphics initialization. Send no input.
$env:LOCALAPPDATA = "$work\profile"
$launcher = Start-Process -FilePath $oldBinary -WindowStyle Hidden -PassThru
$child = $null
try {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt 90) {
        if (!$child) {
            $child = Get-Process -Name Northstar -ErrorAction SilentlyContinue |
                Where-Object { $_.Path -eq "$cache\Northstar.exe" } | Select-Object -First 1
        }
        if ($child -and $launcher.HasExited -and [IO.File]::Exists($current) -and [IO.File]::Exists("$current.bak")) { break }
        Start-Sleep -Milliseconds 100
    }
    if (!$child -or !$launcher.HasExited -or $launcher.ExitCode -ne 0) {
        throw 'The old client did not hand off to the signed Windows update.'
    }
    foreach ($suffix in @('', '.bak')) {
        Assert-NorthstarDigest "$previous$suffix" (Get-FileHash -LiteralPath $source).Hash
        Assert-NorthstarDigest "$current$suffix" (Get-FileHash -LiteralPath $target).Hash
    }
    Assert-NorthstarDigest $oldBinary $oldDigest
    Write-Host "Windows verified signed handoff to $env:VERSION and the expected save and backup bytes."
} finally {
    $env:LOCALAPPDATA = $buildData
    foreach ($process in @($launcher, $child)) {
        if ($process -and !$process.HasExited) { $process.Kill() }
    }
}
