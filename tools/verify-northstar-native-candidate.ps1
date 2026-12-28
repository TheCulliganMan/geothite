# Local native candidate QA only. No build, installer, git mutation or deployment.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('Base2603Diagnostic','ReleaseCandidate')][string]$Mode,
    [Parameter(Mandatory)][ValidatePattern('^[a-f0-9]{40}$')][string]$ExpectedSource,
    [Parameter(Mandatory)][string]$RawPack,
    [Parameter(Mandatory)][string]$HostedPack,
    [Parameter(Mandatory)][string]$Output,
    [Parameter(Mandatory)][string]$BuildReceipt,
    [Parameter(Mandatory)][string]$NativeTest,
    [Parameter(Mandatory)][ValidateRange(1,10000)][int]$ExpectedMaps,
    [Parameter(Mandatory)][string]$GuideExe,
    [Parameter(Mandatory)][string]$VerifyExe,
    [string]$MaterializeExe,
    [switch]$GenerateHosted
)
$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$baseVersion = 2026122603
$baseRaw = 'e682f4473626b5c0062e7886bb6f4dd5a749506da226191bbaf5bc1e210d88e5'
$baseHosted = 'dd083bf8db3812f941e6205b7c1d7f0770875f405f1a317a0901e709fb326a04'
$baseContent = '43246225b99a6666435f6ed0a974a85b042e2f0a1747be0ee279864f89f4ad72'
function Sha([string]$Path) {
    (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}
function Require($Condition, [string]$Message) {
    if (!$Condition) { throw $Message }
}
function Run([string]$Executable, [string[]]$Arguments, [string]$Log) {
    & $Executable @Arguments 2>&1 | Tee-Object -FilePath $Log
    if ($LASTEXITCODE -ne 0) { throw "$Executable failed (exit $LASTEXITCODE); see $Log" }
}
function FullPath([string]$Path) {
    [IO.Path]::GetFullPath($Path, (Get-Location).Path)
}
function RequireIgnored([string]$Path) {
    & git check-ignore --quiet --no-index -- $Path
    Require ($LASTEXITCODE -eq 0) "Generated artifacts must be ignored: $Path"
}
function AssertFrozen {
    $head = (& git rev-parse HEAD).Trim()
    $tree = (& git rev-parse 'HEAD^{tree}').Trim()
    Require ($head -ceq $ExpectedSource -and $tree -ceq $build.tree) 'Frozen source/tree mismatch'
    $dirty = & git status --porcelain
    Require ($LASTEXITCODE -eq 0 -and !$dirty) 'Frozen checkout is not clean'
    Require ((Sha $planPath) -ceq $build.plan) 'Release plan changed after exact binary build'
}
$envNames = @('MN_BADGE_TRAILS_PACK','NORTHSTAR_MAP_DIR','NORTHSTAR_MAP_SOURCE',
    'NORTHSTAR_MAP_ONLY','CRYSTAL_KEEPSAKES_PACK','POKEDEX_RENDER_DIR',
    'NORTHSTAR_AGENT_SITE','RUST_MIN_STACK','CRYSTAL_NORTHSTAR_RELEASE',
    'NORTHSTAR_HABITAT_FIXTURE_DIR','NORTHSTAR_HABITAT_FRESH_PONDS')
$oldEnv = @{}
foreach ($name in $envNames) { $oldEnv[$name] = [Environment]::GetEnvironmentVariable($name,'Process') }
# Resolve caller-relative paths before selecting the frozen checkout.
foreach ($name in @('RawPack','HostedPack','Output','BuildReceipt','NativeTest','GuideExe','VerifyExe')) {
    Set-Variable -Name $name -Value (FullPath (Get-Variable $name -ValueOnly))
}
if ($MaterializeExe) { $MaterializeExe = FullPath $MaterializeExe }
Push-Location $repo
try {
    $planPath = Join-Path $repo 'tools/northstar-release.json'
    $plan = Get-Content -LiteralPath $planPath -Raw | ConvertFrom-Json
    $build = Get-Content -LiteralPath $BuildReceipt -Raw | ConvertFrom-Json
    Require ($build.source -ceq $ExpectedSource) 'Build receipt source mismatch'
    Require ((FullPath $build.worktree).TrimEnd('\','/') -eq $repo.TrimEnd('\','/')) 'Binaries must have been compiled from this same frozen worktree'
    AssertFrozen
    Require ($plan.raw -match '^[a-f0-9]{64}$' -and $plan.hosted -match '^[a-f0-9]{64}$' -and
        $plan.content -match '^[a-f0-9]{64}$' -and $plan.raw -cne $plan.hosted) 'Invalid raw/hosted/content plan identities'
    Require ($plan.raw -ceq $plan.desktop.raw -and $plan.version -eq $plan.desktop.version) 'Desktop and browser plan differ'
    if ($Mode -eq 'Base2603Diagnostic') {
        Require ($plan.version -eq $baseVersion -and $plan.raw -ceq $baseRaw -and
            $plan.hosted -ceq $baseHosted -and $plan.content -ceq $baseContent) 'Not the accepted 2603 base diagnostic plan'
    } else {
        Require ($plan.version -gt $baseVersion -and $plan.version -gt $plan.previousVersion -and
            $plan.desktop.version -gt $plan.desktop.previousVersion) 'Release candidate needs an increased committed version'
    }
    Require ((Sha $RawPack) -ceq $plan.raw) 'Raw source archive is not the committed plan'
    Require ($RawPack -ne $HostedPack) 'Raw source and hosted output must be separate'
    foreach ($entry in @(@($NativeTest,$build.nativeTest),@($GuideExe,$build.guideExe),@($VerifyExe,$build.verifyExe))) {
        Require ($entry[1] -match '^[a-f0-9]{64}$' -and (Sha $entry[0]) -ceq $entry[1]) "Exact binary receipt mismatch: $($entry[0])"
    }
    Require (!(Test-Path -LiteralPath $Output)) 'Choose a fresh ignored candidate output directory'
    RequireIgnored $Output
    New-Item -ItemType Directory -Path $Output | Out-Null
    if ($GenerateHosted) {
        Require ($MaterializeExe -and $build.materializeExe -match '^[a-f0-9]{64}$' -and
            (Sha $MaterializeExe) -ceq $build.materializeExe) 'Exact hosted materializer receipt mismatch'
        Require (!(Test-Path -LiteralPath $HostedPack)) 'Choose a fresh hosted archive destination'
        RequireIgnored $HostedPack
        Run $MaterializeExe @($RawPack,$HostedPack) (Join-Path $Output 'hosted-build.log')
        Require ((Get-Content (Join-Path $Output 'hosted-build.log') -Raw).Trim().EndsWith($plan.content)) 'Materialized internal content digest differs from plan'
    }
    Require ((Sha $HostedPack) -ceq $plan.hosted) 'Hosted file differs from committed plan'
    Run $VerifyExe @($HostedPack,'--desktop') (Join-Path $Output 'pack-verify.log')
    AssertFrozen

    $env:RUST_MIN_STACK = '67108864'
    $env:MN_BADGE_TRAILS_PACK = $HostedPack
    $env:NORTHSTAR_MAP_SOURCE = $ExpectedSource
    $env:NORTHSTAR_MAP_DIR = Join-Path $Output 'world'
    $env:NORTHSTAR_MAP_ONLY = $null
    $env:CRYSTAL_NORTHSTAR_RELEASE = $null
    $env:CRYSTAL_KEEPSAKES_PACK = $HostedPack
    $env:POKEDEX_RENDER_DIR = Join-Path $Output 'dex'
    $env:NORTHSTAR_AGENT_SITE = Join-Path $Output 'web'
    $env:NORTHSTAR_HABITAT_FIXTURE_DIR = $env:NORTHSTAR_MAP_DIR
    $env:NORTHSTAR_HABITAT_FRESH_PONDS = '1'

    Run $NativeTest @('bevy_shell::tests::overworld_explorer::export_maps','--exact','--ignored','--nocapture') (Join-Path $Output 'map-export.log')
    Require ((Get-Content (Join-Path $Output 'map-export.log') -Raw) -match '1 passed') 'Native map-export test did not actually run'
    Run $GuideExe @() (Join-Path $Output 'guide-index.log')
    AssertFrozen
    Run 'node' @('tools/stage-northstar-client.mjs',$env:NORTHSTAR_AGENT_SITE) (Join-Path $Output 'guide-stage.log')
    Run 'py' @('-3','tools/native-northstar-guide-encounter-qa.py',$env:NORTHSTAR_MAP_DIR,'--source',$ExpectedSource,
        '--version',"$($plan.version)",'--pack',$HostedPack,'--expected-maps',"$ExpectedMaps",'--receipt',(Join-Path $Output 'encounters-receipt.json')) (Join-Path $Output 'encounters-qa.log')
    Run 'node' @('--test','tools/world-guide-release.test.mjs','tools/agent-guide.test.mjs','web-client/explorer/habitats.test.mjs') (Join-Path $Output 'guide-tests.log')
    AssertFrozen
    Run $NativeTest @('bevy_shell::tests::northstar_dex::dex_reconciliation::northstar_effective_dex_records_and_water_starter',
        '--exact','--ignored','--nocapture') (Join-Path $Output 'dex-export.log')
    Require ((Get-Content (Join-Path $Output 'dex-export.log') -Raw) -match '1 passed') 'Native Dex test did not actually run'

    $manifest = Get-Content (Join-Path $env:NORTHSTAR_MAP_DIR 'manifest.json') -Raw | ConvertFrom-Json
    $m = $manifest.capture
    $builds = @($m.builds.PSObject.Properties)
    Require ($builds.Count -gt 0 -and @($manifest.maps).Count -eq $ExpectedMaps) 'Unexpected map inventory or missing native build witnesses'
    foreach ($mapBuild in $builds) {
        Require ($mapBuild.Value.source -ceq $ExpectedSource -and $mapBuild.Value.executableSha256 -ceq $build.nativeTest) "Native map build identity mismatch: $($mapBuild.Name)"
    }
    foreach ($view in $manifest.maps) {
        Require ($view.build -cin $builds.Name) "Missing native build witness for $($view.id)"
    }
    $d = Get-Content (Join-Path $env:POKEDEX_RENDER_DIR 'provenance.json') -Raw | ConvertFrom-Json
    Require ($m.source -ceq $ExpectedSource -and $m.packSha256 -ceq $plan.hosted -and
        $m.contentSha256 -ceq $plan.content -and $m.hostedEdition -ceq $plan.edition -and
        $m.hostedVersion -eq $plan.version) 'Guide identity mismatch'
    Require ($d.pack_sha256 -ceq $plan.hosted -and $d.pack_content_hash -ceq $plan.content -and
        $d.species -eq 225) 'Effective Dex identity or roster mismatch'
    Require ((Sha $RawPack) -ceq $plan.raw -and (Sha $HostedPack) -ceq $plan.hosted) 'Input archive changed during QA'
    AssertFrozen
    $hashes = [ordered]@{}
    foreach ($file in @('world/manifest.json','world/encounters.json','world/world-audit.json','world/trainers.json',
        'dex/provenance.json','dex/records.json','dex/moves.json','dex/areas.json','encounters-receipt.json')) {
        $hashes[$file] = Sha (Join-Path $Output $file)
    }
    [ordered]@{ schema=1; mode=$Mode; result='PASS_NATIVE_GUIDE_AND_DEX'; source=$ExpectedSource; tree=$build.tree;
        plan=$build.plan; version=$plan.version; edition=$plan.edition; raw=$plan.raw; hosted=$plan.hosted;
        content=$plan.content; same2603Archives=($plan.raw -ceq $baseRaw -and $plan.hosted -ceq $baseHosted);
        buildReceipt=(Sha $BuildReceipt); files=$hashes; releaseReady=$false } |
        ConvertTo-Json -Depth 5 | Set-Content -Encoding utf8 (Join-Path $Output 'candidate-native-qa.json')
    Write-Host "Native Guide/Dex PASS ($Mode), no deployment: $Output"
} finally {
    foreach ($name in $envNames) { [Environment]::SetEnvironmentVariable($name,$oldEnv[$name],'Process') }
    Pop-Location
}
