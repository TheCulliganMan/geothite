# Windows PowerShell 5.1, no Pester, Cargo, player data, or game launch.
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'desktop-windows.ps1')

function Assert-DesktopTest([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Write-TestFile([string]$File, [string]$Content) {
    [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($File))
    [IO.File]::WriteAllText($File, $Content)
}

# Exercise compression and extraction with inert fixture files.
function Test-DesktopInstallation([string]$Directory, [string]$Scratch) {
    Assert-DesktopTest ($Directory -eq (Join-Path $Scratch 'unpacked\Geothite')) 'Checked the source instead of the extracted app'
    Assert-DesktopTest ([IO.File]::ReadAllText((Join-Path $Directory 'Geothite.exe')) -eq 'fixture') 'Missing ZIP executable'
    Assert-DesktopTest (Test-Path -LiteralPath (Join-Path $Directory 'assets\open-models\house.mesh.json')) 'Missing bundled artwork'
    if ($script:rejectPackage) { throw 'fixture rejected' }
}

$temporary = (Get-Item -LiteralPath ([IO.Path]::GetTempPath())).FullName
$name = 'geothite distribution test ' + [Guid]::NewGuid().ToString('N')
$root = Join-Path $temporary $name
[void][IO.Directory]::CreateDirectory($root)
try {
    $arch = Get-DesktopArchitecture (Get-Process -Id $PID).Path
    Assert-DesktopTest ($arch -in 'x86','x64','arm64') 'Invalid PE architecture'
    $source = Join-Path $root 'art'
    $game = Join-Path $root 'Geothite'
    $assets = Join-Path $game 'assets\open-models'
    Write-TestFile "$source\house.mesh.json" '{}'
    Write-TestFile "$source\notes.blend" 'work in progress'
    Write-TestFile "$source\nested\extra.crystalpack" 'private'
    Write-TestFile "$source\nested\p.crystalsave" 'player data'
    Copy-DesktopArtwork $source $assets
    Assert-DesktopTest (@(Get-ChildItem -LiteralPath $assets -Recurse -File).Count -eq 1) 'Unexpected private file in artwork'
    $probeAssets = Join-Path $root 'probe-artwork'
    Write-TestFile "$source\people\kenney\human-male.glb" 'human fixture'
    Write-TestFile "$source\people\kenney\human-female.glb" 'human fixture'
    Copy-DesktopArtwork $source $probeAssets -ProbeOnly
    Assert-DesktopTest (@(Get-ChildItem -LiteralPath $probeAssets -Recurse -File).Count -eq 2) 'Probe copied unnecessary artwork'
    Assert-DesktopTest (Test-Path -LiteralPath "$probeAssets\people\kenney\human-male.glb") 'Probe missing male rig'
    Assert-DesktopTest (Test-Path -LiteralPath "$probeAssets\people\kenney\human-female.glb") 'Probe missing female rig'
    Write-TestFile "$source\pointer.png" 'version https://git-lfs.github.com/spec/v1'
    $rejected = $false
    try { Copy-DesktopArtwork $source "$root\invalid" } catch { $rejected = $_.Exception.Message -like '*LFS pointer*' }
    Assert-DesktopTest $rejected 'Git LFS pointer was accepted'
    $rejected = $false
    try { Copy-DesktopArtwork $source "$root\invalid-probe" -ProbeOnly } catch { $rejected = $_.Exception.Message -like '*LFS pointer*' }
    Assert-DesktopTest $rejected 'Probe accepted an LFS pointer in uncopied artwork'

    Write-TestFile "$game\Geothite.exe" 'fixture'
    Write-TestFile "$game\core-modular.crystalpack" 'test pack'
    $zip = Join-Path $root 'Geothite-test.zip'
    $script:rejectPackage = $false
    $stamp = Join-Path $root 'cache.stamp'
    $key = New-DesktopZip $game $zip $root
    Assert-DesktopTest (!(Test-DesktopZipCache $game $zip $stamp)) 'An unrecorded ZIP was trusted'
    Write-DesktopZipStamp $stamp $key
    Assert-DesktopTest (Test-DesktopZipCache $game $zip $stamp) 'A verified ZIP could not be reused'
    $hash = Get-DesktopDigest $zip
    Assert-DesktopTest ((Get-DesktopDigest "$source\house.mesh.json") -ceq '44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a') 'Incorrect SHA-256 of known input'
    Assert-DesktopTest ([IO.File]::ReadAllText("$zip.sha256") -ceq "$hash  Geothite-test.zip`n") 'Incorrect checksum'
    $contents = [IO.Compression.ZipFile]::OpenRead($zip)
    try {
        Assert-DesktopTest ($contents.Entries.FullName -contains 'Geothite/assets/open-models/house.mesh.json') 'ZIP paths must use forward slashes'
    } finally { $contents.Dispose() }
    [IO.File]::SetLastWriteTimeUtc("$game\core-modular.crystalpack", [DateTime]::UtcNow.AddDays(-5))
    Assert-DesktopTest (Test-DesktopZipCache $game $zip $stamp) 'An irrelevant timestamp invalidated the ZIP'
    $repeat = New-DesktopZip $game "$root\repeat.zip" "$root\repeated"
    Assert-DesktopTest ($repeat -ceq $key) 'Identical packages have different cache keys'
    Assert-DesktopTest ((Get-DesktopDigest "$root\repeat.zip") -eq $hash) 'Repacking changed the download bytes'
    $script:rejectPackage = $true
    Write-TestFile "$game\core-modular.crystalpack" 'next pack'
    Assert-DesktopTest (!(Test-DesktopZipCache $game $zip $stamp)) 'An equal-size content edit was missed'
    Write-TestFile "$game\core-modular.crystalpack" 'test pack'
    Write-TestFile "$zip.sha256" 'invalid checksum'
    Assert-DesktopTest (!(Test-DesktopZipCache $game $zip $stamp)) 'Invalid checksum was accepted'
    Write-TestFile $zip 'untrusted replacement'
    Write-TestFile "$zip.sha256" "$(Get-DesktopDigest $zip)  Geothite-test.zip`n"
    Assert-DesktopTest (!(Test-DesktopZipCache $game $zip $stamp)) 'A replaced ZIP and checksum passed the private stamp'
    $rejected = $false
    try { New-DesktopZip $game "$root\bad.zip" "$root\rejected" } catch { $rejected = $_.Exception.Message -eq 'fixture rejected' }
    Assert-DesktopTest ($rejected -and !(Test-Path -LiteralPath "$root\bad.zip.sha256")) 'An unchecked game was approved'

    $publish = Join-Path $root 'publish'
    $dist = Join-Path $root 'dist'
    Write-TestFile "$dist\game.zip" 'old archive'
    Write-TestFile "$dist\game.zip.sha256" 'old hash'
    Write-TestFile "$publish\game.zip" 'next archive'
    Write-TestFile "$publish\game.zip.sha256" 'next hash'
    # Prevent the new checksum rename after the ZIP is in place.
    $lock = [IO.File]::Open("$publish\game.zip.sha256", 'Open', 'Read', 'None')
    $rejected = $false
    try { Publish-DesktopFiles $publish $dist "$root\failed-publish" -Archive } catch { $rejected = $true }
    finally { $lock.Dispose() }
    Assert-DesktopTest $rejected 'Locked checksum should have blocked publication'
    Assert-DesktopTest ([IO.File]::ReadAllText("$dist\game.zip") -eq 'old archive') 'Previous archive was not restored'
    Assert-DesktopTest ([IO.File]::ReadAllText("$dist\game.zip.sha256") -eq 'old hash') 'Previous checksum was not restored'
    Publish-DesktopFiles $publish $dist "$root\complete-publish" -Archive
    Assert-DesktopTest ([IO.File]::ReadAllText("$dist\game.zip") -eq 'next archive') 'Archive did not update'
    Assert-DesktopTest ([IO.File]::ReadAllText("$dist\game.zip.sha256") -eq 'next hash') 'Checksum did not update'

    $install = Join-Path $root 'installed'
    $updates = Join-Path $root 'update'
    Write-TestFile "$install\Geothite.exe" 'previous'
    Write-TestFile "$install\saves\player.crystalsave" 'preserve'
    Write-TestFile "$updates\Geothite.exe" 'next'
    Write-TestFile "$updates\LICENSE" 'new file'
    # A conflicting directory forces a failure after some files have changed.
    Write-TestFile "$updates\z\content" 'new content'
    Write-TestFile "$install\z\content\obstruction" 'existing directory'
    $rejected = $false
    try { Publish-DesktopFiles $updates $install "$root\rollback" } catch { $rejected = $true }
    Assert-DesktopTest $rejected 'Update should have failed'
    Assert-DesktopTest ([IO.File]::ReadAllText("$install\Geothite.exe") -eq 'previous') 'Previous executable was lost'
    Assert-DesktopTest (!(Test-Path -LiteralPath "$install\LICENSE")) 'Partial update was left behind'
    Assert-DesktopTest ([IO.File]::ReadAllText("$updates\Geothite.exe") -eq 'next') 'Pending executable was lost'
    Publish-DesktopFiles $game $install "$root\success"
    Assert-DesktopTest ([IO.File]::ReadAllText("$install\Geothite.exe") -eq 'fixture') 'Replacement did not take effect'
    Assert-DesktopTest ([IO.File]::ReadAllText("$install\saves\player.crystalsave") -eq 'preserve') 'Update changed unrelated saves'
    Write-Host 'Windows packaging, archive validation, rollback and save preservation passed.'
} finally {
    $folder = Get-Item -LiteralPath $root -Force
    if ($folder.Parent.FullName -eq $temporary.TrimEnd('\') -and $folder.Name -eq $name -and -not ($folder.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        Remove-Item -LiteralPath $folder.FullName -Recurse -Force
    }
}
