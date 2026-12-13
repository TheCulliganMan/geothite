[CmdletBinding()]
param(
    [ValidateSet('Build', 'Install', 'Package', 'Run', 'Check')]
    [string]$Action = 'Install',
    [string]$Pack = 'content-packs/core-modular.crystalpack',
    [string]$InstallDirectory = '',
    [ValidateSet('dev', 'wasm-dev', 'release')]
    [string]$Profile = $(if ($env:GEOTHITE_DESKTOP_PROFILE) { $env:GEOTHITE_DESKTOP_PROFILE } else { 'release' }),
    [ValidateRange(1, 64)]
    [int]$Jobs = 2,
    [string]$ValidatorDirectory = '',
    [string]$DistributionDirectory = '',
    [switch]$NoShortcut,
    [switch]$Launch,
    [switch]$SkipBuild
)
$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
. (Join-Path $PSScriptRoot 'desktop-windows.ps1')

function New-DesktopIcon([string]$IconPath) {
    # Draw an original crystal icon and write an ICO with a PNG image entry.
    Add-Type -AssemblyName System.Drawing
    $bitmap = New-Object Drawing.Bitmap 256,256
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    $graphics.SmoothingMode = 'AntiAlias'
    $graphics.Clear([Drawing.Color]::FromArgb(255,24,31,49))
    $points = [Drawing.Point[]]@([Drawing.Point]::new(128,22), [Drawing.Point]::new(207,91), [Drawing.Point]::new(181,183), [Drawing.Point]::new(128,235), [Drawing.Point]::new(49,164), [Drawing.Point]::new(53,83))
    $brush = [Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(255,76,205,223))
    $pen = [Drawing.Pen]::new([Drawing.Color]::FromArgb(255,205,251,255),7)
    $graphics.FillPolygon($brush,$points)
    $graphics.DrawPolygon($pen,$points)
    $graphics.DrawLine($pen,128,22,105,124)
    $graphics.DrawLine($pen,105,124,128,235)
    $graphics.DrawLine($pen,53,83,105,124)
    $graphics.DrawLine($pen,105,124,207,91)
    $stream = [IO.MemoryStream]::new()
    $bitmap.Save($stream,[Drawing.Imaging.ImageFormat]::Png)
    $bytes = $stream.ToArray()
    $writer = [IO.BinaryWriter]::new([IO.File]::Create($iconPath))
    try {
        $writer.Write([uint16]0); $writer.Write([uint16]1); $writer.Write([uint16]1)
        $writer.Write([byte]0); $writer.Write([byte]0); $writer.Write([byte]0); $writer.Write([byte]0)
        $writer.Write([uint16]1); $writer.Write([uint16]32)
        $writer.Write([uint32]$bytes.Length); $writer.Write([uint32]22); $writer.Write($bytes)
    } finally { $writer.Dispose(); $stream.Dispose(); $pen.Dispose(); $brush.Dispose(); $graphics.Dispose(); $bitmap.Dispose() }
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
$optimization = @()
if ($Profile -ne 'release') {
    foreach ($crate in @('crystal-core', 'crystal-assets', 'crystal-runtime', 'crystal-bevy', 'crystal-voxel-view', 'crystal-net')) {
        $optimization += @('--config', "profile.$Profile.package.$crate.opt-level=1", '--config', "profile.$Profile.package.$crate.incremental=true")
    }
}
$compile = -not $SkipBuild -and $Action -ne 'Check'
if ($ValidatorDirectory -and $compile) { throw 'Use -ValidatorDirectory only with -SkipBuild or Check.' }
if (-not $ValidatorDirectory) { $ValidatorDirectory = $binaryDirectory }
$ValidatorDirectory = [IO.Path]::GetFullPath($ValidatorDirectory)
if (-not $DistributionDirectory) { $DistributionDirectory = Join-Path $repo '.local/desktop-dist' }
$DistributionDirectory = [IO.Path]::GetFullPath($DistributionDirectory)
$art = if ($env:CRYSTAL_OPEN_MODEL_ROOT) { [IO.Path]::GetFullPath($env:CRYSTAL_OPEN_MODEL_ROOT) } else { Join-Path $repo 'assets/open-models' }
$oldTarget = $env:CARGO_TARGET_DIR
$stage = $null
$published = $false
Push-Location $repo
try {
    $env:CARGO_TARGET_DIR = $buildDirectory
    $iconPath = Join-Path $buildDirectory 'geothite.ico'
    if ($compile) {
        & cargo build --locked --profile $Profile --jobs $Jobs @optimization -p crystal-assets -p crystal-voxel-view --bin verify_crystalpack --bin bundle_open_models --bin bundle_open_people
        if ($LASTEXITCODE -ne 0) { throw 'Validator build failed.' }
        New-DesktopIcon $iconPath
        $resourceCompiler = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin/*/x64/rc.exe" -ErrorAction SilentlyContinue |
            Sort-Object FullName -Descending | Select-Object -First 1
        if (-not $resourceCompiler) { throw 'Install the Windows SDK (Desktop development with C++ in Visual Studio) to embed the executable icon.' }
        $resourcePath = Join-Path $buildDirectory 'geothite.res'
        $rcPath = Join-Path $buildDirectory 'geothite.rc'
        Set-Content -LiteralPath $rcPath -Encoding ascii -Value ('1 ICON "' + $iconPath.Replace('\','/') + '"')
        & $resourceCompiler.FullName /nologo /fo $resourcePath $rcPath
        if ($LASTEXITCODE -ne 0) { throw 'Icon resource compilation failed.' }
        & cargo rustc --locked --profile $Profile --jobs $Jobs @optimization -p crystal-bevy --bin crystal-bevy --features voxel-view,desktop-app -- -C "link-arg=$resourcePath"
        if ($LASTEXITCODE -ne 0) { throw 'Desktop executable build failed; installation was not changed.' }
    }
    $binary = Join-Path $binaryDirectory 'crystal-bevy.exe'
    $verify = Join-Path $ValidatorDirectory 'verify_crystalpack.exe'
    $scenery = Join-Path $ValidatorDirectory 'bundle_open_models.exe'
    $people = Join-Path $ValidatorDirectory 'bundle_open_people.exe'
    foreach ($tool in @($binary, $verify, $scenery, $people)) {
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
    $stagedPack = Join-Path $game 'core-modular.crystalpack'
    [IO.File]::Copy($packPath, $stagedPack)
    & $verify $stagedPack --desktop
    if ($LASTEXITCODE -ne 0) { throw 'Content validation failed. The previous installation and package are unchanged.' }
    $models = Join-Path $game 'assets/open-models'
    Copy-DesktopArtwork $art $models
    & $scenery $models (Join-Path $stage 'scenery.json')
    if ($LASTEXITCODE -ne 0) { throw 'Scenery validation failed.' }
    & $people $models (Join-Path $stage 'people.json')
    if ($LASTEXITCODE -ne 0) { throw 'Character artwork validation failed.' }

    [IO.File]::Copy($binary, (Join-Path $game 'Geothite.exe'))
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
Keep core-modular.crystalpack and the assets folder beside the program.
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
    [IO.File]::WriteAllText((Join-Path $game 'README.txt'), $instructions + [Environment]::NewLine)
    if ($Action -eq 'Package') {
        $publish = Join-Path $stage 'publish'
        [void][IO.Directory]::CreateDirectory($publish)
        $filename = "Geothite-$version-windows-$architecture.zip"
        New-DesktopZip $game (Join-Path $publish $filename) $stage
        Publish-DesktopFiles $publish $DistributionDirectory $stage -Archive
        $published = $true
        Write-Host "Verified archive and SHA-256: $(Join-Path $DistributionDirectory $filename)"
        return
    }
    Test-DesktopInstallation $game $stage
    if ($Action -in 'Check','Build') { Write-Host "Desktop build verified: $binaryDirectory"; return }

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
