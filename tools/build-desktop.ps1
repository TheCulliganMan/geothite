[CmdletBinding()]
param(
    [ValidateSet('Build', 'Install', 'Package', 'Run', 'Check')]
    [string]$Action = 'Install',
    [string]$Pack = 'content-packs/core-modular.crystalpack',
    [string]$InstallDirectory = '',
    [string]$CargoWorkspace = '',
    [ValidateSet('dev', 'wasm-dev', 'release')]
    [string]$Profile = $(if ($env:GEOTHITE_DESKTOP_PROFILE) { $env:GEOTHITE_DESKTOP_PROFILE } else { 'release' }),
    [ValidateRange(1, 64)]
    [int]$Jobs = 2,
    [string]$ValidatorDirectory = '',
    [string]$DistributionDirectory = '',
    [switch]$NoShortcut,
    [switch]$Launch,
    [switch]$Only2D,
    [switch]$SkipBuild
)
$ErrorActionPreference = 'Stop'
if ($Only2D -and ($Action -ne 'Package' -or $SkipBuild)) {
    throw 'Use -Only2D with a fresh package build.'
}
$repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
. (Join-Path $PSScriptRoot 'desktop-windows.ps1')

function New-DesktopIcon([string]$IconPath) {
    $python = if (Get-Command py -ErrorAction SilentlyContinue) { 'py' } else { 'python' }
    & $python -B -c 'import sys, pathlib; sys.path.insert(0, sys.argv[1]); import desktop; desktop.windows_icon(pathlib.Path(sys.argv[2]))' $PSScriptRoot $IconPath
    if ($LASTEXITCODE -ne 0) { throw 'Northstar icon generation failed.' }
}

function Update-DesktopResource([string]$Directory) {
    $compiler = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin/*/x64/rc.exe" -ErrorAction SilentlyContinue |
        Sort-Object FullName -Descending | Select-Object -First 1
    if (-not $compiler) { throw 'Install the Windows SDK (Desktop development with C++ in Visual Studio) to embed the executable icon.' }
    [void][IO.Directory]::CreateDirectory($Directory)
    $resource = Join-Path $Directory 'geothite.res'
    $pending = Join-Path $Directory ("geothite-" + [Guid]::NewGuid().ToString('N') + ".res")
    Push-Location -LiteralPath $Directory
    try {
        New-DesktopIcon (Join-Path $Directory 'geothite.ico')
        Set-Content -LiteralPath 'geothite.rc' -Encoding ascii -Value '1 ICON "geothite.ico"'
        & $compiler.FullName /nologo /fo $pending geothite.rc
        if ($LASTEXITCODE -ne 0) { throw 'Icon resource compilation failed.' }
        # Cargo watches the resource. Keep its timestamp on a warm build.
        if (-not [IO.File]::Exists($resource)) {
            [IO.File]::Move($pending, $resource)
        } elseif ((Get-DesktopDigest $pending) -ne (Get-DesktopDigest $resource)) {
            [IO.File]::Replace($pending, $resource, [NullString]::Value)
        }
    } finally {
        Pop-Location
        [IO.File]::Delete($pending)
    }
}

# App-data writes can be virtualized by packaged launchers. A user-owned Games
# directory remains accessible when Explorer launches the desktop shortcut.
if (-not $InstallDirectory) { $InstallDirectory = Join-Path $env:USERPROFILE 'Games/Geothite' }
$InstallDirectory = [IO.Path]::GetFullPath($InstallDirectory)
if ($Action -eq 'Run') {
    $executable = Join-Path $InstallDirectory 'Geothite.exe'
    if (-not (Test-Path -LiteralPath $executable)) { throw 'Run just desktop first.' }
    Start-Process -FilePath $executable -WorkingDirectory $InstallDirectory
    return
}
if (-not [IO.Path]::IsPathRooted($Pack)) { $Pack = Join-Path $repo $Pack }
if (-not (Test-Path -LiteralPath $Pack -PathType Leaf)) {
    throw 'Native content pack is missing. Run just desktop-content, then just desktop. To use another completed native pack, pass -Pack to this script.'
}
$packPath = (Resolve-Path -LiteralPath $Pack).Path
$buildDirectory = if ($env:CARGO_TARGET_DIR) { [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR) } else { Join-Path $repo 'target/desktop-build' }
$binaryProfile = if ($Profile -eq 'dev') { 'debug' } else { $Profile }
$binaryDirectory = Join-Path $buildDirectory $binaryProfile
$compile = -not $SkipBuild -and $Action -ne 'Check'
if ($ValidatorDirectory -and $compile) { throw 'Use -ValidatorDirectory only with -SkipBuild or Check.' }
if (-not $ValidatorDirectory) { $ValidatorDirectory = $binaryDirectory }
$ValidatorDirectory = [IO.Path]::GetFullPath($ValidatorDirectory)
if (-not $DistributionDirectory) { $DistributionDirectory = Join-Path $repo '.local/desktop-dist' }
$DistributionDirectory = [IO.Path]::GetFullPath($DistributionDirectory)
if ($Only2D) { $DistributionDirectory = Join-Path $DistributionDirectory '2d' }
$art = if ($env:CRYSTAL_OPEN_MODEL_ROOT) { [IO.Path]::GetFullPath($env:CRYSTAL_OPEN_MODEL_ROOT) } else { Join-Path $repo 'assets/open-models' }
$oldTarget = $env:CARGO_TARGET_DIR
$stage = $null
$published = $false
Push-Location $repo
try {
    $env:CARGO_TARGET_DIR = $buildDirectory
    $iconPath = Join-Path $buildDirectory 'geothite.ico'
    if ($compile) {
        Update-DesktopResource $buildDirectory
        $oldResource = $env:GEOTHITE_DESKTOP_RESOURCE
        if ($CargoWorkspace) { Push-Location -LiteralPath $CargoWorkspace }
        try {
            $env:GEOTHITE_DESKTOP_RESOURCE = Join-Path $buildDirectory 'geothite.res'
            $features = 'crystal-bevy/fullscreen-scaling,crystal-bevy/desktop-app'
            $modelTargets = @()
            if (-not $Only2D) {
                $features += ',crystal-bevy/voxel-view'
                $modelTargets = @('-p', 'crystal-voxel-view', '--bin', 'bundle_open_models', '--bin', 'bundle_open_people')
            }
            & cargo build --locked --profile $Profile --jobs $Jobs `
                -p crystal-bevy -p crystal-assets --no-default-features --features $features `
                --bin crystal-bevy --bin verify_crystalpack @modelTargets
            if ($LASTEXITCODE -ne 0) { throw 'Desktop build failed. Installation was not changed.' }
        } finally {
            $env:GEOTHITE_DESKTOP_RESOURCE = $oldResource
            if ($CargoWorkspace) { Pop-Location }
        }
    }
    $binary = Join-Path $binaryDirectory 'crystal-bevy.exe'
    $verify = Join-Path $ValidatorDirectory 'verify_crystalpack.exe'
    $scenery = Join-Path $ValidatorDirectory 'bundle_open_models.exe'
    $people = Join-Path $ValidatorDirectory 'bundle_open_people.exe'
    $required = @($binary, $verify)
    if (-not $Only2D) { $required += @($scenery, $people) }
    foreach ($tool in $required) {
        if (-not (Test-Path -LiteralPath $tool -PathType Leaf)) {
            throw "Missing $tool. Run just desktop-build with the same profile, or specify -ValidatorDirectory for prebuilt checks."
        }
    }
    $architecture = Get-DesktopArchitecture $binary
    $stageRoot = switch ($Action) {
        'Install' { [IO.Path]::GetDirectoryName($InstallDirectory) }
        'Package' { $DistributionDirectory }
        default { $buildDirectory }
    }
    $stageRoot = [IO.Directory]::CreateDirectory($stageRoot).FullName
    $stage = Join-Path $stageRoot ('.geothite-stage-' + [Guid]::NewGuid().ToString('N'))
    $game = Join-Path $stage 'Geothite'
    [void][IO.Directory]::CreateDirectory($game)
    $probeOnly = $Action -in 'Build','Check'
    $validationPack = $packPath
    if (-not $probeOnly -or [IO.Path]::GetExtension($packPath) -cne '.crystalpack') {
        # Published apps and packs with a nonstandard extension need the default name.
        $validationPack = Join-Path $game 'core-modular.crystalpack'
        [IO.File]::Copy($packPath, $validationPack)
    }
    & $verify $validationPack --desktop
    if ($LASTEXITCODE -ne 0) { throw 'Content validation failed. The previous installation and package are unchanged.' }
    if (-not $Only2D) {
        $models = Join-Path $game 'assets/open-models'
        Copy-DesktopArtwork $art $models -ProbeOnly:$probeOnly
        if ($probeOnly) { $models = $art }
        $oldValidation = $env:GEOTHITE_VALIDATE_ART_ONLY
        try {
            # Older prebuilt validators still need writable output paths.
            $env:GEOTHITE_VALIDATE_ART_ONLY = '1'
            & $scenery $models (Join-Path $stage 'scenery.json')
            if ($LASTEXITCODE -ne 0) { throw 'Scenery validation failed.' }
            & $people $models (Join-Path $stage 'people.json')
            if ($LASTEXITCODE -ne 0) { throw 'Character artwork validation failed.' }
        } finally { $env:GEOTHITE_VALIDATE_ART_ONLY = $oldValidation }
    }

    [IO.File]::Copy($binary, (Join-Path $game 'Geothite.exe'))
    if ($probeOnly) {
        Test-DesktopInstallation $game $stage -SourcePack $validationPack
        Write-Host "Desktop build verified: $binaryDirectory"
        return
    }
    [IO.File]::Copy((Join-Path $repo 'LICENSE'), (Join-Path $game 'LICENSE'))
    $gameIcon = Join-Path $game 'geothite.ico'
    if (Test-Path -LiteralPath $iconPath -PathType Leaf) { [IO.File]::Copy($iconPath, $gameIcon) }
    else { New-DesktopIcon $gameIcon }
    $versionLine = Select-String -LiteralPath (Join-Path $repo 'crates/crystal-bevy/Cargo.toml') -Pattern '^version = "([^"]+)"' | Select-Object -First 1
    $version = $versionLine.Matches[0].Groups[1].Value
    $instructions = @"
Geothite $version for Windows ($architecture)
Content: $([IO.Path]::GetFileName($packPath))

Extract the whole Geothite folder, then double-click Geothite.exe.
Keep all extracted files beside the program.
To create a shortcut, right-click Geothite.exe and choose Send to, then
Desktop (create shortcut). You may need to open Show more options first.

If Windows reports a missing VCRUNTIME140.dll, install Microsoft's
Visual C++ v14 Redistributable for $architecture, then try again.
https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist

Use the arrow keys to move, X to confirm and Z to go back.
Press Enter for Start and Backspace for Select.
F3 switches between 3D and classic views when available.

Save from the game's Start menu before closing. Your saves live in
%LOCALAPPDATA%\Geothite\saves. Each game pack can use its own save slot.
To update, close the game and extract the new folder separately. Keep your
old copy until you have confirmed that Continue works with your new version.
"@
    if ($Only2D) {
        $instructions = $instructions.Replace('F3 switches between 3D and classic views when available.', 'This edition includes the classic 2D view only.')
        $version += '-2d'
    }
    [IO.File]::WriteAllText((Join-Path $game 'README.txt'), $instructions + [Environment]::NewLine)
    if ($Action -eq 'Package') {
        $filename = "Geothite-$version-windows-$architecture.zip"
        $archive = Join-Path $DistributionDirectory $filename
        $stamp = Join-Path $buildDirectory "geothite-$binaryProfile-$architecture.zip.stamp"
        if (Test-DesktopZipCache $game $archive $stamp) {
            Write-Host "Reused verified archive and SHA-256: $archive"
            return
        }
        $publish = Join-Path $stage 'publish'
        [void][IO.Directory]::CreateDirectory($publish)
        $digest = New-DesktopZip $game (Join-Path $publish $filename) $stage
        Publish-DesktopFiles $publish $DistributionDirectory $stage -Archive
        $published = $true
        try { Write-DesktopZipStamp $stamp $digest }
        catch { Write-Warning "Published package. Could not cache ZIP stamp. $_" }
        Write-Host "Verified archive and SHA-256: $archive"
        return
    }
    Test-DesktopInstallation $game $stage

    Publish-DesktopFiles $game $InstallDirectory $stage
    $published = $true
    $executable = Join-Path $InstallDirectory 'Geothite.exe'
    if (-not $NoShortcut) {
        $desktop = [Environment]::GetFolderPath('Desktop')
        $shell = New-Object -ComObject WScript.Shell
        $shortcut = $shell.CreateShortcut((Join-Path $desktop 'Geothite.lnk'))
        $shortcut.TargetPath = $executable
        $shortcut.Arguments = ''
        $shortcut.WorkingDirectory = $InstallDirectory
        $shortcut.WindowStyle = 1
        $shortcut.IconLocation = "$(Join-Path $InstallDirectory 'geothite.ico'),0"
        $shortcut.Description = 'Play Geothite'
        $shortcut.Save()
    }
    Write-Host "Installed $executable"
    if ($Launch) { Start-Process -FilePath $executable -WorkingDirectory $InstallDirectory }
} finally {
    $env:CARGO_TARGET_DIR = $oldTarget
    Pop-Location
    if ($stage -and (Test-Path -LiteralPath $stage)) {
        $item = Get-Item -LiteralPath $stage -Force
        $backup = Join-Path $stage 'previous'
        if ($item.Parent.FullName -ne $stageRoot -or $item.Name -notmatch '^\.geothite-stage-[0-9a-f]{32}$' -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw "Unexpected staging path: $stage"
        }
        if (-not $published -and (Test-Path -LiteralPath $backup) -and (Get-ChildItem -LiteralPath $backup -Recurse -Force -File)) {
            Write-Warning "Rollback incomplete. Previous files retained at $backup"
        } else {
            Remove-Item -LiteralPath $item.FullName -Recurse -Force
        }
    }
}
