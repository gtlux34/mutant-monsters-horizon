#Requires -Version 7
<# An isolated smoke test for the post-cloud candidate. Requires the authorized game resources
   and the exact original JAR. Does not use or edit an existing player's world or instance. #>
param(
 [Parameter(Mandatory)][string]$Package,
 [Parameter(Mandatory)][string]$Runtime,
 [Parameter(Mandatory)][string]$Resources,
 [Parameter(Mandatory)][string]$OriginalJar,
 [string]$TestRoot="$PSScriptRoot/../test-run"
)
$ErrorActionPreference='Stop'
$Package=(Resolve-Path -LiteralPath $Package).Path
$Runtime=(Resolve-Path -LiteralPath $Runtime).Path
$Resources=(Resolve-Path -LiteralPath $Resources).Path
$OriginalJar=(Resolve-Path -LiteralPath $OriginalJar).Path
$hash=(Get-FileHash -LiteralPath $OriginalJar -Algorithm SHA512).Hash.ToLowerInvariant()
if($hash -ne '932dfe21560fe53cfc3c222ef7b1411c684f463654f6c2c489f81971d7361822a83c3b3bd389cf2a73ac4f1e1ec16d999752d8ad8765b2a6494bc3307c8d6e68'){throw 'Original Mutant Monsters JAR SHA512 mismatch'}
$run=Join-Path $TestRoot ('cloud-candidate-'+[Guid]::NewGuid().ToString('N'))
$game=Join-Path $run 'game';$socket=Join-Path $run 'horizon.json'
$ctl=(Resolve-Path "$Runtime/horizon-ctl.exe").Path;$client=(Resolve-Path "$Runtime/horizon-client.exe").Path
New-Item -ItemType Directory -Force "$game/horizon-mods","$game/jars"|Out-Null
Copy-Item -LiteralPath $Package -Destination "$game/horizon-mods/mutantmonsters.hmod"
Copy-Item -LiteralPath $OriginalJar -Destination "$game/jars/$hash.jar"
Set-Content -LiteralPath "$game/horizon-mods.txt" -Value 'mod.mutantmonsters:true' -Encoding ascii
$oldHome=$env:HORIZON_HOME;$oldAudio=$env:HORIZON_NO_AUDIO
$env:HORIZON_HOME=$game;$env:HORIZON_NO_AUDIO='1'
function C {
 $r=& $ctl --socket $socket --timeout 120 @args
 if($LASTEXITCODE){throw "Control failed: $args $r"}
 $j=($r -join "`n")|ConvertFrom-Json
 if($j.error -or $j.ok -eq $false){throw "Control error: $args $r"};return $j
}
try{
 C launch --game $client --world CloudCandidate --creative --seed 17 --wait --offscreen --resources $Resources --game-dir $game --home $game --render-distance 3 --width 1280 --height 720 | Out-Null
 C fill 0 139 0 200 139 45 minecraft:sea_lantern|Out-Null
 C command time set midnight|Out-Null;C command weather clear|Out-Null
 C command gamerule minecraft:spawn_mobs false|Out-Null;C command gamerule minecraft:mob_griefing false|Out-Null
 $types=@('mutant_zombie','mutant_creeper','mutant_skeleton','mutant_enderman','mutant_snow_golem','spider_pig','creeper_minion')
 $eggResults=@();$at=20
 foreach($kind in $types){
  $type="mutantmonsters:$kind";$egg="${type}_spawn_egg"
  C command tp '@p' "${at}.5" 140 25.5 180 0|Out-Null
  $before=@((C entities 14 $type).entities).Count
  $give=C command item replace entity '@p' weapon.mainhand with $egg
  C look-at block $at 139 22 up|Out-Null; C use-item|Out-Null; C wait 10|Out-Null
  $after=@((C entities 14 $type).entities).Count
  $eggResults+=@{kind=$kind;before=$before;after=$after;item=$give.chat}
  $eggResults|ConvertTo-Json -Depth 6|Set-Content -LiteralPath "$run/eggs.json"
  if($after -le $before){throw "Egg did not produce expected custom entity: $egg ($before -> $after)"}
  C key f1 tap|Out-Null;C screenshot "$run/egg-$kind.png"|Out-Null;C key f1 tap|Out-Null
  # Separate spawn locations; avoid custom death/blast interactions.
  C command data merge entity "@e[type=$type,distance=..12,limit=1,sort=nearest]" '{NoAI:1b,PersistenceRequired:1b}'|Out-Null
  $at+=20
 }
 Write-Host 'PASS: all seven spawn eggs produce their registered custom entity.'
 foreach($item in @('chemical_x','creeper_shard','creeper_minion_tracker')){C command give '@p' "mutantmonsters:$item"|Out-Null}
 C command tp '@p' 180.5 140 27.5 180 0|Out-Null
 # Eight eligible adults clustered around the splash. Deterministic spawn seed does not imply
 # all conversions succeed (original success probability is 75% per target).
 foreach($x in 179,180,181,182){foreach($z in 21,22){C command summon minecraft:zombie "${x}.5" 140 "${z}.5" '{NoAI:1b,PersistenceRequired:1b,Tags:["chemical_test"]}'|Out-Null}}
 $before=@((C entities 14 mutantmonsters:mutant_zombie).entities).Count
 C command item replace entity '@p' weapon.mainhand with mutantmonsters:chemical_x|Out-Null
 C look-at block 180 139 22 up|Out-Null;C use-item|Out-Null;C wait 40|Out-Null
 $spirits=@((C entities 14 mutantmonsters:skull_spirit).entities)
 C screenshot "$run/chemical-spirit.png"|Out-Null
 $spirits|ConvertTo-Json -Depth 7|Set-Content -LiteralPath "$run/chemical-spirits.json"
 if($spirits.Count -eq 0){throw 'No Skull Spirit found after Chemical X splash'}
 C wait 180|Out-Null
 $after=@((C entities 20 mutantmonsters:mutant_zombie).entities).Count
 @{before=$before;after=$after;spirits=$spirits.Count}|ConvertTo-Json|Set-Content -LiteralPath "$run/chemical-conversion.json"
 C screenshot "$run/chemical-converted.png"|Out-Null
 if($after -le $before){throw 'No mutant zombie converted; investigate splash, conversion and RNG'}
 Write-Host 'PASS: Chemical X produced a Skull Spirit and transformed at least one adult zombie.'
 Write-Host "Evidence: $run"
}finally{
 try{C quit|Out-Null}catch{Write-Warning "Isolated client shutdown: $_"}
 $env:HORIZON_HOME=$oldHome;$env:HORIZON_NO_AUDIO=$oldAudio
}
