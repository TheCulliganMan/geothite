# Capture native 3D town views directly from the pack, without player saves or inputs.
[CmdletBinding()]
param(
    [string[]] $Map,
    [string] $Renderer,
    [string] $Pack,
    [string] $OutputDirectory,
    [switch] $List
)

$ErrorActionPreference = 'Stop'
$repository = Split-Path -Parent $PSScriptRoot
# Movement coordinates, local hour and camera pitch in Town Map order.
$views = [ordered]@{
    MnWinona               = @(11, 8, 13, 35)
    MnRochester            = @(23, 12, 14, 45)
    MnMankato              = @(10, 14, 16, 35)
    MnMinneapolis          = @(22, 12, 15, 35)
    MnStPaul               = @(40, 13, 10, 35)
    MnStCloud              = @(37, 7, 13, 35)
    MnBrainerd             = @(23, 18, 12, 35)
    MnLeechLake            = @(9, 38, 14, 35)
    MnBemidji              = @(10, 12, 11, 35)
    MnGrandRapids          = @(21, 25, 15, 35)
    MnDuluth               = @(72, 43, 16, 35)
    MnGrandMarais          = @(15, 29, 13, 35)
    MnBoundaryWaters       = @(43, 22, 10, 35)
    MnEly                  = @(25, 16, 13, 35)
    MnLakeItasca           = @(19, 22, 13, 35)
    MnDetroitLakes         = @(11, 8, 13, 35)
    MnMoorhead             = @(17, 10, 16, 35)
    MnInternationalFalls   = @(9, 10, 14, 35)
    MnMilleLacs            = @(24, 22, 12, 35)
}

# A town can be categorized as a ROUTE in the pack. Match the player's Town
# Map, including its order, and fail if a new destination has no view yet.
$routes = Get-Content -Raw -LiteralPath (Join-Path $repository 'crates/crystal-bevy/src/bevy_shell/minnesota_atlas_routes.rs')
$table = [regex]::Match($routes, '(?s)const\s+TOWN_MAPS\s*:.*?=\s*\[(.*?)\];')
$towns = [regex]::Matches($table.Groups[1].Value, '"(Mn\w+)"') | ForEach-Object { $_.Groups[1].Value }
if (($towns -join ',') -cne ($views.Keys -join ',')) {
    throw 'The Town Map and the render locations disagree. Check TOWN_MAPS and the views in this script.'
}
if (!$Map) { $Map = $towns }
foreach ($name in $Map) {
    if ($name -cnotin $towns) { throw "Unknown Town Map destination '$name'." }
}
if ($List) {
    foreach ($name in $Map) {
        $x, $y, $hour, $pitch = $views[$name]
        [pscustomobject]@{ Map = $name; X = $x; Y = $y; Hour = $hour; Pitch = $pitch }
    }
    return
}

$target = $env:CARGO_TARGET_DIR
if (!$target) { $target = Join-Path $repository 'target' }
if (!$Renderer) { $Renderer = Join-Path $target 'debug/examples/render_at_location.exe' }
if (!$Pack) { $Pack = Join-Path $repository 'content-packs/minnesota-first-light-v01.crystalpack' }
if (!$OutputDirectory) { $OutputDirectory = Join-Path $target 'town-renders' }
$Renderer = (Resolve-Path -LiteralPath $Renderer).Path
$Pack = (Resolve-Path -LiteralPath $Pack).Path
$directory = [System.IO.Directory]::CreateDirectory($OutputDirectory).FullName
$previous = @{}
foreach ($key in 'CRYSTAL_RENDER_TEST_HEADLESS','CRYSTAL_RENDER_TEST_CAPTURE_TARGET','CRYSTAL_RENDER_TEST_CAMERA','GEOTHITE_REDUCED_MOTION') {
    $previous[$key] = [Environment]::GetEnvironmentVariable($key)
}
try {
    $env:CRYSTAL_RENDER_TEST_HEADLESS = '1'
    $env:CRYSTAL_RENDER_TEST_CAPTURE_TARGET = 'image'
    $env:GEOTHITE_REDUCED_MOTION = '1'
    foreach ($name in $Map) {
        $x, $y, $hour, $pitch = $views[$name]
        $env:CRYSTAL_RENDER_TEST_CAMERA = "0 0 $pitch 0"
        $png = Join-Path $directory "$name.png"
        & $Renderer --pack $Pack --map $name --x $x --y $y --hour $hour --view 3d --screenshot $png
        if ($LASTEXITCODE -ne 0 -or !(Test-Path -LiteralPath $png -PathType Leaf)) {
            throw "Native render failed at $name ($x, $y)."
        }
    }
} finally {
    foreach ($key in $previous.Keys) {
        [Environment]::SetEnvironmentVariable($key, $previous[$key])
    }
}
