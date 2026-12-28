# Run ONLY after the exact native build has been copied and its receipt written.
# No saves, campaign progression, deployment, build, or synthetic encounter claims.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$BuildDirectory,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{40}$')][string]$Source,
    [Parameter(Mandatory)][string]$Pack,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$PackSha256,
    [Parameter(Mandatory)][string]$OutputDirectory,
    [ValidateSet('all','pond','kettlurk','arenas','rooms')][string]$Group = 'all'
)
$ErrorActionPreference = 'Stop'
$build = (Resolve-Path -LiteralPath $BuildDirectory).Path
$packPath = (Resolve-Path -LiteralPath $Pack).Path
$renderer = Join-Path $build 'render_at_location.exe'
$battle = Join-Path $build 'immersive_battle_3d.exe'
$receiptPath = Join-Path $build 'receipt.json'
$receipt = Get-Content -LiteralPath $receiptPath -Raw | ConvertFrom-Json
function Hash([string]$Path) { (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash }
if ($receipt.source -ne $Source -or (Hash $renderer) -ne $receipt.renderer -or (Hash $battle) -ne $receipt.battle) { throw 'Exact copied build receipt does not match the requested source and executable hashes.' }
if ((Hash $packPath) -ne $PackSha256) { throw 'Candidate pack SHA-256 mismatch.' }
# Never silently overwrite old screenshots, identities, or unrelated data.
if (Test-Path -LiteralPath $OutputDirectory) {
    if (!(Test-Path -LiteralPath $OutputDirectory -PathType Container) -or @(Get-ChildItem -LiteralPath $OutputDirectory -Force).Count) { throw 'Output directory must be new or empty.' }
} else { New-Item -ItemType Directory -Path $OutputDirectory | Out-Null }
$out = (Resolve-Path -LiteralPath $OutputDirectory).Path
$envBackup = @{}
# Strip inherited diagnostic knobs (including source/actor/camera override knobs).
foreach ($entry in Get-ChildItem Env:) {
    if ($entry.Name -like 'CRYSTAL_RENDER_TEST_*' -or $entry.Name -in 'CRYSTAL_ENCOUNTER_TRACE','CRYSTAL_RENDER_QUALITY') { $envBackup[$entry.Name] = $entry.Value; Remove-Item -LiteralPath ('Env:'+$entry.Name) }
}
$env:CRYSTAL_RENDER_TEST_HEADLESS='1'
$env:CRYSTAL_RENDER_TEST_CAPTURE_TARGET='image'
$env:CRYSTAL_RENDER_TEST_SECOND_VIEW='toggle'
$env:CRYSTAL_RENDER_TEST_WALK_INPUT='synthetic'
$env:CRYSTAL_RENDER_QUALITY='high'
$results = [System.Collections.Generic.List[object]]::new()
$manifest = [ordered]@{ source=$Source; pack=$packPath; pack_sha256=(Hash $packPath); renderer_sha256=$receipt.renderer; battle_sha256=$receipt.battle; group=$Group; cases=$results }
function Write-Manifest { $manifest | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $out 'queue-receipt.json') -Encoding UTF8 }
function Require-File([string]$Path) { if (!(Test-Path -LiteralPath $Path -PathType Leaf) -or (Get-Item -LiteralPath $Path).Length -eq 0) { throw "Missing or zero-byte output: $Path" } }
function Require-Png([string]$Path) {
    Require-File $Path
    # Native renderer already checks visible image luma/color. Validate PNG signature/IHDR too.
    $stream=[IO.File]::OpenRead($Path)
    try { $h=[byte[]]::new(24); if ($stream.Read($h,0,24) -ne 24 -or [BitConverter]::ToString($h,0,8) -ne '89-50-4E-47-0D-0A-1A-0A' -or [Text.Encoding]::ASCII.GetString($h,12,4) -ne 'IHDR') { throw "Invalid PNG: $Path" }; if ([BitConverter]::ToUInt32($h,16) -eq 0 -or [BitConverter]::ToUInt32($h,20) -eq 0) { throw "Zero-size PNG: $Path" } } finally { $stream.Dispose() }
}
function Invoke-Capture([string]$Name,[string]$Exe,[string[]]$Arguments) {
    $log=Join-Path $out "$Name.log"
    Write-Host "Native capture: $Name"
    & $Exe @Arguments *> $log
    if ($LASTEXITCODE -ne 0) { throw "$Name exited $LASTEXITCODE; see $log" }
    Require-File $log
    $output = Get-Content -LiteralPath $log -Raw
    # Visible PNG and paired-state success do not prove the GPU compiled
    # materials. Bevy can render partial fallback surfaces after a shader error.
    if ($output -match '(?im)failed to process shader error|shader validation error|pipeline_cache:\s+failed to process shader|wgpu.*(?:validation|pipeline).*error') {
        throw "$Name has a native GPU shader/pipeline failure; inspect $log"
    }
    $output
}
function Require-Pair([string[]]$Images,[string]$ExpectedIdentity,[switch]$WitnessedBattle) {
    foreach ($image in $Images) { Require-Png $image }
    if ($Images.Count -ne 2 -or (Hash $Images[0]) -eq (Hash $Images[1])) {
        throw 'Paired captures are identical or incomplete (entry curtain or inactive renderer).'
    }
    $pair = @($Images | ForEach-Object { [IO.Path]::ChangeExtension($_,'paired-state.txt') } | Where-Object { Test-Path -LiteralPath $_ })
    if ($pair.Count -ne 1) { throw 'Expected one native paired-state receipt.' }
    $proof=Get-Content -LiteralPath $pair[0] -Raw
    if ($proof -notmatch '(?m)^state_preserved=true\s*$' -or $proof -notmatch $ExpectedIdentity) { throw "Paired state or expected native identity missing: $($pair[0])" }
    if ($WitnessedBattle -and ($proof -match 'no witnessed map geometry' -or $proof -notmatch '(?m)^presentation=battle\|.*fallback=None')) { throw "Actual battle geometry not witnessed: $($pair[0])" }
}
function Run-Case([string]$Name,[string]$Kind,[scriptblock]$Body) {
    $entry=[ordered]@{name=$Name; kind=$Kind; status='running'; started=(Get-Date).ToUniversalTime().ToString('o')}
    $results.Add($entry); Write-Manifest
    try { & $Body; $entry.status='passed' } catch { $entry.status='failed'; $entry.error=$_.Exception.Message; Write-Warning "$Name : $($entry.error)" } finally { $entry.finished=(Get-Date).ToUniversalTime().ToString('o'); Write-Manifest }
}
function Map-Case([string]$Name,[string]$Map,[int]$X,[int]$Y,[int]$Hour=12,[switch]$Fishing) {
    Run-Case $Name $(if($Fishing){'actual-rod-battle'}else{'native-map-fixture'}) {
        $prefix=Join-Path $out "$Name.png"
        $arguments=@('--pack',$packPath,'--map',$Map,'--x',"$X",'--y',"$Y",'--date','2026-07-01','--hour',"$Hour",'--view','both','--screenshot',$prefix)
        if ($Fishing) { $env:CRYSTAL_RENDER_TEST_HOLD_BATTLE='1'; $env:CRYSTAL_ENCOUNTER_TRACE='1'; $arguments += @('--native-fishing','--walk',('FAAAAAAAA'*12)) }
        try { $log=Invoke-Capture $Name $renderer $arguments } finally { if($Fishing){Remove-Item Env:CRYSTAL_RENDER_TEST_HOLD_BATTLE,Env:CRYSTAL_ENCOUNTER_TRACE -ErrorAction SilentlyContinue} }
        $id=Join-Path $out "$Name-2.5d.identity"; Require-File $id
        $identity=Get-Content -LiteralPath $id -Raw
        if ($identity -notmatch [regex]::Escape("|$Map|$X|$Y|$Hour|")) { throw "Map fixture identity differs from $Map ($X,$Y) hour $Hour" }
        if ($Name -like 'cherry-*') {
            if ([regex]::Matches($log,'verified visible Bevy screenshot:.*\(960x864,').Count -ne 2) { throw 'Pond pair does not match the exact 17f viewport.' }
            $pondProof=@('2d','2.5d' | ForEach-Object { Join-Path $out "$Name-$_.paired-state.txt" } | Where-Object { Test-Path -LiteralPath $_ })
            if ($pondProof.Count -ne 1) { throw 'Missing or ambiguous pond pair state receipt.' }
            $proofPath=$pondProof[0]; Require-File $proofPath
            if ((Get-Content -LiteralPath $proofPath -Raw) -notmatch 'VoxelCameraControls \{ zoom_step: 0\.75, rotation_step: 0\.0, pitch_degrees: 35\.0, first_person: false \}') { throw 'Pond camera differs from exact 17f camera.' }
        }
        if ($Fishing) {
            if ($log -notmatch 'native regional rod contact: MnLeechLake \(31,22\) facing Right -> \(32,22\)') {throw 'Actual rod shore target did not match.'}
            Require-Pair @((Join-Path $out "$Name-2d.png"),(Join-Path $out "$Name-2.5d.png")) ('(?m)^presentation=battle\|'+[regex]::Escape($Map)+'\|') -WitnessedBattle
        } else { Require-Pair @((Join-Path $out "$Name-2d.png"),(Join-Path $out "$Name-2.5d.png")) ('(?m)^presentation='+[regex]::Escape($Map)+'\|') }
    }
}
function Kettle-Case([string]$Name,[switch]$Action) {
    Run-Case $Name 'disposable-native-species-study' {
        $dir=Join-Path $out $Name
        $arguments=@($packPath,'--wild-species','KETTLURK','--regional-opponent','KETTLURK','--size','1024x576','--record',$dir,'--seconds','3')
        if ($Action) { $arguments+=@('--study-move','BUBBLEBEAM','--record-on-move') }
        $log=Invoke-Capture $Name $battle $arguments
        if ($log -notmatch 'native paired fixture: player=KETTLURK, opponent=KETTLURK, map=MnDevilsKettle') {throw 'Wrong native Kettlurk study identity.'}
        $timing=Join-Path $dir 'battle-timing.csv'; Require-File $timing
        $rows=@(Import-Csv -LiteralPath $timing); $frames=@(Get-ChildItem -LiteralPath $dir -Filter 'frame-*.png' -File)
        if ($rows.Count -lt 60 -or $frames.Count -lt 30) {throw "Insufficient real recording: $($rows.Count) updates, $($frames.Count) frames."}
        foreach($frame in $frames){Require-Png $frame.FullName}
        $uniqueFrames = @($frames | ForEach-Object {Hash $_.FullName} | Sort-Object -Unique)
        if ($uniqueFrames.Count -lt 8) {throw 'Native motion recording has too few distinct actual frames.'}
        if (@($rows | Where-Object {$_.map -ne 'MnDevilsKettle' -or $_.player_species -ne 'KETTLURK' -or $_.enemy_species -ne 'KETTLURK' -or $_.view_mode -ne 'modeled_3d'}).Count) {throw 'Kettlurk view/species/map changed during recording.'}
        # The mirror matchup has the same species on both sides; the 17f native CSV
        # records Player, not the battle textbox's apparent wild nickname. Either actual
        # presentation side is valid, but the exact move, species, map and 3D mode must remain.
        $moves=@($rows|Where-Object{$_.cues -match 'Move:(Player|Enemy):BUBBLEBEAM:[0-9.]+'})
        if ($Action -and $moves.Count -lt 5) {throw 'Actual Bubblebeam move animation not captured.'}
        if (!$Action -and @($rows|Where-Object{$_.cues -match 'Move:'}).Count) {throw 'Held recording unexpectedly includes combat action.'}
    }
}
function Trainer-Case([string]$Name,[string]$Map,[string]$NativeScript) {
    Run-Case $Name 'actual-native-trainer-entry' {
        $three=Join-Path $out "$Name-3d.png"; $two=Join-Path $out "$Name-2d.png"
        $env:CRYSTAL_RENDER_TEST_NATIVE_TRAINER_ENTRY='1'; $env:CRYSTAL_RENDER_TEST_HOLD_BATTLE='1'; $env:CRYSTAL_ENCOUNTER_TRACE='1'
        try { $log=Invoke-Capture $Name $battle @($packPath,'--regional-trainer',"${Map}:$NativeScript",'--walk',('A'*48),'--size','1024x576','--screenshot',$three,'--second',$two) } finally { Remove-Item Env:CRYSTAL_RENDER_TEST_NATIVE_TRAINER_ENTRY,Env:CRYSTAL_RENDER_TEST_HOLD_BATTLE,Env:CRYSTAL_ENCOUNTER_TRACE -ErrorAction SilentlyContinue }
        if ($log -notmatch ('(?m)trainer review contact: map='+[regex]::Escape($Map)+'.*script: '+[char]34+[regex]::Escape($NativeScript)+[char]34)) { throw 'Actual native trainer contact did not match the named script.' }
        Require-Pair @($three,$two) ('(?m)^presentation=battle\|'+[regex]::Escape($Map)+'\|') -WitnessedBattle
    }
}
try {
    Write-Manifest
    if ($Group -in 'all','pond') {
        # Match immutable 17f source camera and viewport for meaningful comparison.
        $env:CRYSTAL_RENDER_TEST_WINDOW_SIZE='960x864'
        $env:CRYSTAL_RENDER_TEST_CAMERA='0.75 0 35 0'
        try {
            Map-Case 'cherry-canonical' 'MnR04C00R00' 28 19 13
            Map-Case 'cherry-south' 'MnR04C00R00' 31 29 13
            Map-Case 'cherry-east' 'MnR04C00R00' 35 25 13
            Map-Case 'cherry-west' 'MnR04C00R00' 23 25 13
        } finally { Remove-Item Env:CRYSTAL_RENDER_TEST_WINDOW_SIZE,Env:CRYSTAL_RENDER_TEST_CAMERA -ErrorAction SilentlyContinue }
    }
    if ($Group -in 'all','kettlurk') { Kettle-Case 'kettlurk-held'; Kettle-Case 'kettlurk-action' -Action }
    if ($Group -in 'all','arenas') {
        Trainer-Case 'prairie-trainer' 'MnR16C00R00' 'MN_R16_T01'
        Trainer-Case 'cave-trainer' 'MnR01Cave1F' 'MN_CAVE_DRIFTLESS_ROOKIE'
        Trainer-Case 'gym-trainer' 'MnMinneapolisGym' 'MN_GYM_3_TRAINER_1'
        Trainer-Case 'shore-trainer' 'MnR18C00R00' 'MN_R18_T01'
        Map-Case 'real-lake' 'MnLeechLake' 31 22 -Fishing
    }
    if ($Group -in 'all','rooms') {
        Map-Case 'winona-field-station' 'MnWinonaFieldStation' 4 10
        Map-Case 'link-club' 'Pokecenter2F' 12 9
        Map-Case 'jo-home' 'MnMinneapolisDispatcherHouse' 7 4
        Map-Case 'north-bell-deck' 'MnDuluthOreDeck' 8 9
        Map-Case 'north-bell-bridge' 'MnDuluthOreBridge' 5 5
        Map-Case 'champion-hall' 'MnLeagueChampion' 13 11
    }
    if ((Hash $packPath) -ne $PackSha256 -or (Hash $renderer) -ne $receipt.renderer -or (Hash $battle) -ne $receipt.battle) {throw 'Immutable capture inputs changed during the queue.'}
    if (@($results | Where-Object {$_.status -ne 'passed'}).Count) {throw "Native capture failures; see $out/queue-receipt.json and per-case logs. No failed capture is accepted."}
} finally {
    foreach ($entry in Get-ChildItem Env:) { if ($entry.Name -like 'CRYSTAL_RENDER_TEST_*' -or $entry.Name -in 'CRYSTAL_ENCOUNTER_TRACE','CRYSTAL_RENDER_QUALITY') { Remove-Item -LiteralPath ('Env:'+$entry.Name) } }
    foreach ($name in $envBackup.Keys) { Set-Item -LiteralPath ('Env:'+$name) -Value $envBackup[$name] }
}
