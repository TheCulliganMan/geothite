# Run isolated, immutable test executables; never builds or plays the campaign.
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][string]$BinaryDir,
    [Parameter(Mandatory=$true)][string]$OutputDir,
    [string]$Pack,
    [string[]]$Scope,
    [string[]]$Crate,
    [switch]$InventoryOnly
)
$ErrorActionPreference = 'Stop'
$BinaryDir=(Resolve-Path -LiteralPath $BinaryDir).Path
$OutputDir=(New-Item -ItemType Directory -Force -Path $OutputDir).FullName
if($Pack){$Pack=(Resolve-Path -LiteralPath $Pack).Path}
$rows=@(Import-Csv -Delimiter "`t" -LiteralPath (Join-Path $PSScriptRoot 'targeted-native-release-tests.tsv') | Where-Object {(!$Scope -or $_.Scope -in $Scope) -and (!$Crate -or $_.Crate -in $Crate)})
if(!$rows.Count){throw 'Empty scope selection'}
$env:RUST_MIN_STACK='67108864'
$inventory=@{}
$bins=@{}
$hashes=@{}
foreach($pkg in ($rows.Crate | Sort-Object -Unique)){
  $exe=Join-Path $BinaryDir (($pkg -replace '-','_')+'-tests.exe')
  if(!(Test-Path -LiteralPath $exe -PathType Leaf)){throw "Missing immutable binary $exe"}
  $names=@(& $exe --list | ForEach-Object {if($_ -match '^(.*): test$'){$Matches[1]}})
  if($LASTEXITCODE -ne 0 -or !$names.Count){throw "Inventory failed for $pkg"}
  $inventory[$pkg]=$names
  $bins[$pkg]=$exe
  $hashes[$pkg]=(Get-FileHash -LiteralPath $exe).Hash
}
$resolved=@(foreach($r in $rows){
    $short=$r.Test
    $matches=@($inventory[$r.Crate] | Where-Object {$_ -eq $short -or $_.EndsWith("::$short",[StringComparison]::Ordinal)})
    if($matches.Count -ne 1){throw "Expected exactly one $($r.Crate)/$short, got $($matches.Count): $matches"}
    [pscustomobject]@{Crate=$r.Crate;Scope=$r.Scope;Mode=$r.Mode;Test=$r.Test;Exact=$matches[0];PackEnv=$r.PackEnv;ProofEnv=$r.ProofEnv;Hash=$hashes[$r.Crate]}
})
$resolved | Export-Csv -NoTypeInformation -LiteralPath (Join-Path $OutputDir 'exact-test-inventory.csv')
if($InventoryOnly){$resolved | Format-Table Crate,Scope,Exact;return}
foreach($r in $resolved){
    if($r.PackEnv){
        if($Pack){[Environment]::SetEnvironmentVariable($r.PackEnv,$Pack,'Process')}
        $required=[Environment]::GetEnvironmentVariable($r.PackEnv,'Process')
        if(!$required -or !(Test-Path -LiteralPath $required -PathType Leaf)){throw "Provide verified Minnesota pack in $($r.PackEnv), or -Pack"}
    }
}
$results=@()
foreach($r in $resolved){
    $proofDir=Join-Path $OutputDir ($r.Test+'-proof')
    if($r.ProofEnv){$null=New-Item -ItemType Directory -Force -Path $proofDir;[Environment]::SetEnvironmentVariable($r.ProofEnv,$proofDir,'Process')}
    # Native save() requires the event folder; continued() accepts a Winona
    # folder. Give every pack fixture independent disposable save roots, even
    # when it reaches those helpers indirectly, rather than using caller state.
    if($r.PackEnv){
        $env:CRYSTAL_NORTHSTAR_EVENTS_SAVE_DIR=(New-Item -ItemType Directory -Force -Path (Join-Path $proofDir 'events')).FullName
        $env:CRYSTAL_WINONA_SAVE_DIR=(New-Item -ItemType Directory -Force -Path (Join-Path $proofDir 'continue')).FullName
    }
    $args=@('--exact',$r.Exact,'--nocapture','--test-threads=1')
    if($r.Mode -eq 'ignored'){$args+='--ignored'}
    $log=Join-Path $OutputDir ('test-'+$r.Test+'.log')
    $begin=Get-Date
    & $bins[$r.Crate] @args *> $log
    $exit=$LASTEXITCODE
    $one=Select-String -LiteralPath $log -Pattern '^running 1 test\s*$' -Quiet
    $pass=Select-String -LiteralPath $log -Pattern '^test result: ok\. 1 passed; 0 failed; 0 ignored;' -Quiet
    $ok=$exit -eq 0 -and $one -and $pass
    $results+=[pscustomobject]@{Crate=$r.Crate;Scope=$r.Scope;Exact=$r.Exact;Pass=$ok;Exit=$exit;Seconds=[math]::Round(((Get-Date)-$begin).TotalSeconds,2);Log=$log}
    $results | Export-Csv -NoTypeInformation -LiteralPath (Join-Path $OutputDir 'targeted-results.csv')
    Write-Host "$($r.Test): $ok"
}
$failed=@($results | Where-Object {!$_.Pass})
if($failed.Count){$failed | Format-Table;throw "$($failed.Count)/$($results.Count) exact targeted tests failed"}
Write-Host "$($results.Count) exact targeted tests passed"