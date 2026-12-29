# Development backlog / PR drafts

## PR 001 — Registry and isolated test foundation
Scope: JSON entity registry and egg, original localized names, pinned SDK, separated revival logic, deterministic smoke script. Current prototype only. Acceptance: registered entity summons, egg works, survival combat, health and scale verified, game does not crash.

## Issue 002 — Custom renderer and animation parity
Expected: original zombie mutant silhouette and animations; no protected art bundled. Use player's original JAR as external runtime resource, with native client renderer. Verify animation pose, bounds, resource reload and multiplayer. This is a port implementation task, not a confirmed SDK defect.

## Issue 003 — Damage, revival and persistence
Expected: upstream death, fire and recovery semantics, synchronized and surviving world reload. Native EntityPart and event ordering need isolated verification. The pure state machine is provisional, not a claim of upstream parity.

## Issue 004 — Natural spawn and special attacks
Verify original 26.4.2 source/config, add biome and spawn controls, melee/slam/throw effects, rewards. Test coexistence with vanilla and multiplayer. Do not spawn unfinished mobs naturally.

## Issue 005 — Remaining monsters
Inventory all original IDs and features; implement one at a time with real-world tests and visual comparison. Do not pretend vanilla templates implement original gameplay.

## Known SDK constraint
EntityPart with native custom goals is documented native-only. Confirm the runtime path in an integration test. File an upstream PR/issue only with a minimal concrete reproduction, expected/actual and build hash.

## Entity inventory (verified upstream 26.4.2)

| Registry path | Upstream bounds (blocks) | Implementation |
| --- | --- | --- |
| mutant_zombie | 1.8 x 3.2 | Registry/attributes verified; model port under test; AI/death/loot pending |
| mutant_creeper | 1.99 x 2.8 | Pending |
| mutant_enderman | 1.2 x 4.2 | Pending |
| mutant_skeleton | 1.2 x 3.6 | Pending |
| mutant_snow_golem | 1.15 x 2.3 | Pending; check SDK template support |
| spider_pig | 1.4 x 0.9 | Pending; check SDK template support |
| creeper_minion | 0.3 x 0.85 | Pending |
| body_part | 0.7 x 0.7 | Pending |
| creeper_minion_egg | 0.5625 x 0.75 | Pending |
| endersoul_clone | 0.6 x 2.9 | Pending |
| endersoul_fragment | 0.75 x 0.75 | Pending |
| mutant_arrow | upstream lazy registration | Pending |
| skull_spirit | upstream lazy registration | Pending |
| throwable_block | 1 x 1 | Pending |

Keep incomplete mobs absent from production spawn tables. Model and animation alone do not establish gameplay parity.

## PR 006 — Experimental WASM resurrection bridge
Verified a staged local client after spawning a mutant: first lethal damage held at 1 HP; after 140 server ticks it returned with 37.5 HP; repeated 3 times; fourth lethal hit removes it; setting Fire on downed mob prevented revival. Used actual runtime control, not just unit tests. No per-entity global tick scan: one server tick hook iterates only the active downed handles; join/death hooks filter the mutant id. Dying pose synchronized through vanilla pose and displayed on client.

## Issue 007 — Finish revival fidelity and persistence
Current temporary health is 1, original remains dead until revival. Current final death uses vanilla death delay rather than original 100 ticks, and original loot/attacker context not ported. Persistent life-count tags exist, but exact remaining timer resets on unload/reload; implement attachment-backed timer and respect an existing AI pause. Falling/rising transitions are static pose jumps, require synced phase to animate. Verify reload, dedicated server and multiplayer, fire in all damage paths, death loot and peaceful cleanup.

## Issue 008 — Rendering overhead / regression
Current WASM renderer clones model geometry and sends it on every frame. Prefer kept model with only changing part poses once supported in the renderer's context, then compare 1, 10, 50 mobs against equal scene and settings. Avoid per-frame/global world scans, keep vanilla visuals unchanged.

## PR 009 - Durable downed countdown
Implemented persistent remaining-tick tag with add-before-remove and restoration of previous mod AI pause. Runtime full restart passed: 104 ticks before close, 70 after launch, 37.5 HP after recovery. Regression first/second/third revive, fourth defeat, fire all passed. Eight unit tests passed. Still test dedicated multiplayer, unloading into other dimensions and externally paused mobs; tags are prototype storage, not a production attachment codec. Final death delay and attacks remain open.

## PR 010 - Original Java visual parity + synced revival animation
Real original 26.4.2 running in isolated Fabric Java 26.4.1. Same disposable platform and camera recreated via test harness. Standing approximate silhouette overlap 94.22%, same 364 px height; mean RGB difference 1.61/255 over shared saturated pixels. Original downed image exposed rotation basis/offset mismatch; corrected and visually confirmed. Added phase packets and original animation curves, tested actual early/middle/rising/recovered screenshots in integrated Horizon; nine unit tests. Still validate Java intermediate states, remote tracking and final disappearance/loot, then implement special attacks. No original art or JAR in packages.

## PR 011 - First working slam combat
Actual runtime controlled and natural-AI melee both passed, health 20 before/early and 10 after impact, with synchronized windup and contact. Original Java tick-5/tick-12 captures visually compare closely. Spatial candidates queried once per attack; prototype currently only emits block particles, no terrain changes. RNG/hunger and original external sound references added and unit-tested; runtime smoke pending on new revision.
## Issue 012 - Hurt overlay missing on custom ModelPart
Original red/orange flash obvious at Java falling tick 5; Horizon custom ModelPart rendering has correct shape but no additive red overlay. SDK draw.model_part accepts RGB tint only. Need a proper overlay-capable renderer/SDK path; don't call dark red multiplicative tint pixel-faithful. Original intermediate rise visually matches, including native hand clipping.
## Issue 013 - Slam follow-up
Template melee cooldown and only slam selection differ from upstream's 80/20 slam/throw and separate ranged slam/roar rules. Test repeat interval, terrain handling under mobGriefing, exact per-mob random stream, candidates entering during wave, AI interruption/death/unload and remote client sync. No spawning in production until finished.

## PR 014 - Creeper Mutant visual port and stronger natural slam smoke
17 unit tests passed. Creeper exact mesh hierarchy and original external texture rendered in actual Horizon world, 120 HP. Real Java screenshot at matching camera closely matches the port. Prototype remains manual-only because attacks, charged rendering, explosion/death, minions and interaction are not implemented. Natural zombie slam retested with 100 HP target: 100 before/early, 77 after. Audio resources packaged as local external references, not listening-tested. Need strict per-hit damage and cooldown testing.

## PR 015 - Real zombie roar and summoned minions
Controlled original timing implemented in Horizon, actual smoke passed with 100 to 98 HP and six delayed minions. Area query once, queue bounded to six per roar. Original sound definitions only reference external user-local art/sound JAR; muted harness does not verify audio. Pending precise original visual comparison, natural AI chance and multiplayer, armor bypass regression, resource use and persistence of minion summoner tracking. Defer original water/biome details until SDK path verified.

## PR 016 - Zombie throw, launch/physics and player velocity
Actual Horizon active villager test verified airborne launch to Y153.1 and attacker leap to Y148.1 with 100->88 HP contact. Player test separately confirmed use of SDK player-specific motion and Y153.5, health 100->88.83. Fixed false-positive NoAI test by requiring real positions. 22 unit tests. Original visual roar phase comparison matches closely; throw Java comparison pending. Remaining exact shield/ravager effects, target immunity under real multiplayer, final death/drops, wave terrain and all other mutant gameplay. No natural mutant spawns until completion.

## PR 017 - Final death and registered Hulk Hammer loot
100-tick final state, original loot table, original external item model resources and registry properties. Actual runtime verified no early hammer, exactly one drop, entity removed. Original final translucency/flash not implemented due SDK RGB-only draw, native corpse may last 20 more ticks, attribution across full reload generic currently. Hammer seismic right-click, in-hand model and actual combat stats pending. Final death reload and full resurrection regression running.

## PR 018 - Hulk Hammer real ability and death persistence regression
Actual survival click generated original 6–8 seismic damage (7 observed), one durability point, immediate second attempt blocked by cooldown. Damage/particles verified and source attributed. Final death timer survived full reboot and emitted one original loot item. Full resurrection/fire/egg regression passed. Terrain interaction and extra elevated wave cells, hand model and real audio, multiplayer tests remain. Creeper gameplay still next.

## PR 019 - Creeper melee and explosion healing
Actual Horizon runtime removed vanilla Swell goal, placed original-style melee, healed 10 from explosion 20, charged by lightning, fire damage immune, attacked player and survived. Visual charged shell not verified (sprite missing or not drawn) and fire overlay lingered after lightning, fix before release. Special jump, charge heal, minion spawn, death explosion and loot remain in progress.

## PR 020 - Creeper jump, charge and hostile minions
Real jump rose ~6.85 blocks, landing explosion confirmed and mutant survived; charge restored 30 HP. Two minions spawned at half parent health with 4 HP and owner UUID, both exploded; original baby model adapted. Charged Java comparison: current layer uses actual vanilla electric texture but opacity differs (SDK model_part not additive), no exact visual parity claim. Original pet behavior still pending. Public code snapshot published separately at gtlux34/mutant-monsters-horizon; protected resources excluded.

## Issue 021 - Final death/egg compatibility
100-tick final death and disappearance validated, egg creation failed using declared general type despite registered selector. Direct summon failed too. Testing neutral paused living carrier fallback with original renderer, 8 HP, age and owner. Need verify actual conditional drop with mob_drops, egg reload and hatch, owner and tamed minion sitting/following. This is temporary until general entity spawning works on supported SDK. Original fade/flashing and charged blast resistance differ.

## PR 021 - Creeper final death and owned egg (runtime verified)
100-tick delayed death, final blast and correct owner egg all passed actual isolated Horizon test. Temporary neutral carrier renders original egg. General entity spawning remains open; hatch and tame follow.

## PR 022 - Egg hatch and initial pet
Verified runtime force-accelerated egg hatch creates owned and sitting minion, egg disappears. Actual sitting geometry implemented. Right-click and follow not yet verified. Original defense, targeting, damage immunity, upgrade items, shoulder riding and persistence across peaceful difficulty remain open.

## PR 023 - Minion follows owner after actual click
Actual owner main-hand right-click toggles SIT and pet moves 9.82 blocks, stops near owner. Prior generic use-item and mouse tests did not toggle because client predicted off-hand too; main-hand restriction/predicted consuming result resolves actual entity interaction. Tamed combat and upgrades, non-owner and save/reload tests still open.

## PR 024 - Original pet upgrades (validated)
Gunpowder increases max and current HP by one; TNT increases radius by 0.2; each consumes one survival item. Actual test confirms 4->5, radius2.2 and both count2->1. Repeat explosion, owner defense and explosion damage immunity separately in test.

## PR 025 - Skeleton initial geometry (validated)
150 HP and original 3D ribcage, limbs and jaw appear in Horizon, including idle breathing. Deep wire tree caused Decode(Eof); flattened posed geometry into 36-face batches to keep original UVs/transforms. Crossbow, AI, animations, sound, drops and side-by-side Java reference outstanding.

## PR 026 - Upgraded mini Creeper combat (validated)
Clean night test confirms TNT upgraded pet follows owner target and detonates repeatedly while preserving its 5 HP and immunity. Target100->50.5. Friendly target filtering excludes players, own pets and mutant creepers; precise PvP/team logic, passive owner defense, tracker GUI and persistence tests remain.

## PR 027 - Skeleton crossbow visual validated
Original right-forearm crossbow rendered and compared side by side with Java original at identical camera scale. Body proportions, rib geometry, pose and crossbow match very closely. Ranged attack and exact left-handed/multishot crossbow animations pending.

## Issue 028 - Skeleton attacks prototype
Implemented melee timing and initial constrict. Deterministic live damage/screenshot test started; no claim until results. Ranged shoot/multishot, darkness regeneration, shatter and bone drops, shield behavior, sounds and multiplayer open.

## PR 028 - Skeleton melee and constrict damage runtime pass
Villager100->97->88 (3 and 9 damage). Original phase durations and first melee pose replicated; constrict swell pictured but exact rib angles, knockback against moving target and shield disable not validated. Next ranged and death.

## PR 029 - Skeleton side/back visual comparison
Actual same-camera Java and Horizon images confirm extremely close static front/side/back/three-quarter silhouette/texture and crossbow. Original Java test had old bone parts on floor. Lighting/shadow and dynamic attack animations remain to verify.

## Issue 030 - Native projectile compatibility
SDK SpawnBody cannot spawn arrows; vanilla summon probe succeeded with native motion and damage. Isolated fixed command adapter implements actual single and multishot, original times/velocity, owner, no gravity; test in progress. Mutant projectile renderer, effects, hit removal, original animation and natural AI remain to validate.

## PR 030 - Skeleton physical projectile adapter (runtime pass)
Single and multi registered arrows with native flight/collision, both hit villager100->94. Multi trail captured; jump not yet confirmed due NoAI target setup. Original special arrow visual, lifetime, effects, charge and leap poses outstanding; adapter is temporary for this pinned SDK.

## PR 031 - Arrow status effects and lifetime proven
Actual NBT confirms all three original effects in deterministic target test; after 210 ticks no marked projectiles remained. Crossbow loading posture pictured. Forced effect tag used only for test. Exact visual mutant arrow and multishot jump pending current test.

## PR 032 - Mutant arrow geometry and texture (runtime pass)
Actual screenshot shows the large 3D original mutant arrows. Per-tag visual override preserves ordinary arrow rendering, and native projectile collisions/effects/expiry remain functional. Original arrow model uses locally referenced protected texture, not redistributed. Jump still under test.

## Issue 033 - Skeleton shatter/regeneration and body parts
Shatter damage7 and heal2/100 ticks at night implemented, not checked; 18 original interactive parts with original bone item loot, movement and rendering outstanding.

## PR 033 - Airborne multishot verified
Actual jump y140 to145.13, 18 physical mutant arrows spawned, target hurt. NoAI in previous test disabled real movement; native AI enabled and remove repeated stop fixed verified trajectory. Death/regen next.

## PR 034 - Night healing and shatter damage verified
Skeleton recovered 2 HP at midnight; death did original 7 HP to nearby target and none to distant. Entity removed. Bone-part items/entities next.

## PR 035 - Skeleton eighteen body parts and collection (runtime pass)
All 18 original segments scatter with original geometry and original referenced texture. Distinct neutral carriers allow collection until SDK supports general body-part entities. Skull count1 verified in actual saved player's inventory, then second ground-drop test PASS; original items registered. Airborne contact damage and exact 6000-tick lifetime still need dedicated tests.

## Issue 036 - Skeleton armor and crafting
Original five recipes, crafted armor equipment and stats/resources implemented, live test underway. Skull item custom model fallback; original placeable skull block, special head model and potion brewing/reagent remain open.

## PR 036 - Skeleton armor attributes and appearance validated
All five recipe IDs registered, all four armor items equip, total armor15, movement0.14, jump0.62, step1.1, safe fall5. Original armor textures and worn skull model visible. Actual crafting separate test pending, skull placeable block and repair/enchant interactions remain.

## Issue 037 - Enderman base model
Original four-arm model and eyes adapted with calm lower arms hidden. Native visual test and Java comparison next, then aggression scaling, teleport, blocks and abilities.

## PR 037 - Enderman baseline visual
Four-angle comparison and test arm expansion passed, 200 HP. Java and Horizon show comparable silhouette, not exact camera or animation yet. Skeleton boots actual crafting pass.

## Issue 038 - Enderman melee and further moves
Original sweep and arm pose added, 27 unit tests pass. Live upper/lower damage and side exclusion test pending. Teleport, scream, stare, clones, held blocks, telesmash and death remain open.


## PR 038 - Enderman directed melee runtime verified
Upper10, lower8 and side20 unaffected; original phase curves visible in real screenshot. Natural lower-arm selection and mobile knockback regression still pending.


## PR 039 - Teleport and Tele-Smash validated
Origin and destination take 4 HP, distant unaffected, landed eight blocks away. Tele-Smash lifts 7.92 blocks, deals piercing6 and nausea. Original dual-body teleport fade and sounds pending; natural probabilities and mobile player test pending.


## PR 040 - Enderman scream verified in clear weather
165-tick phase, damage at 40, 20-block range, five status effects, 600-tick cooldown and invulnerability. Deterministic forced effects actual test pass. Rain caused premature vanilla template teleport; native self-teleport hook identified, correction pending. Sound refs external only; audible playback not checked.


## PR 041 - Native teleport interference blocked
Wet-world scream now hits correctly, invulnerability relative HP199->199 then179. Native teleport cancel scoped to mutant; explicit teleport regression and weather clearing still to verify.


## PR 042 - Stare mechanic validated
Actual survival player holds gaze unharmed, looks away and takes2, blindness256, pulled 6.54 blocks. Natural onset, full duration, hit interrupt and random teleport probabilities still to validate.


## PR 043 - Endersoul clone basic runtime validated
Eight ghosts, copied HP200, one-hit removal, target damage and parent hit restores form and cleans remaining clones. Original visual angles and clone AI teleport/target diversion need regression.


## PR 044 - Enderman death runtime validated
280-tick phase, fragment burst and capture, exact 8 pearl/eye drops, final removal and fragment cleanup. Original death dissolve shader, original clone/fragment tint, direct fragment interaction and player XP need follow-up.


## PR 045 - Held block & throw validated
Four physical held block states, removal when allowed, mobGriefing false leaves original block, target damage4 and projectile removal. Actual screenshots sent. Original idle placement, natural selection and scatter splash further regression.


## PR 046 - Endersoul Hand actual runtime validated
Original fragment crafting and repair, block grab/rethrow and teleport damage/durability all pass. Original texture referenced; 3D item renderer pending, as are exact thrown-block placement and teleport blindness/cooldown tests.

## PR 047 - Snow golem visual baseline validated
Original snow body, articulated walking, pumpkin and glow; 80HP, four real angles. Current SDK cannot use snow_golem template or set eye_height in entity JSON. Neutral villager carrier is temporary; ownership, shearing, snowball heal, throw and environment logic not yet ported. Do not treat model as feature complete.

## PR 048 - Snow golem actions validated, environment pending
User ownership and shears/durability/drop proven. Real snowball consumes one and heals 1. Correct .06 gravity verified damage to hostile only, friendly unchanged. Temporary sweep fallback for snowball impact. Nature test and exact AI/weather behavior pending; template villager adapter and owner persistence tags need save/reload coverage.

## PR 049 - Snow golem natural combat and terrain verified
Natural hostile attack, protected villager, snow placement visible and water freeze; mobGriefing false preserves water. Temperature approximation and actual weather/owner reload still pending.

## PR 050 - Chemical X cloud prototype (unit tests only)
Original six conversion mapping and 75% successful mutation, bottle/Skull Spirit interaction and countdown implemented. 31 unit tests passed in cloud. Need real Horizon splash, recipes and explosion/particle fidelity; not published or installed. Desktop gameplay test prior to cloud validated Spider Pig conversion, owner and food/saddle; rider attachment unverified.

## PR 051 - Four Chemical X recipes, Skull Spirit particle and Creeper Shard
Original ingredient choices, egg shard drop, shard explosion/repair/cooldown, custom original texture-referencing skull spirit particle behavior and conversion timing added. 35 cloud Rust tests pass; all resource JSON and manifest syntactically valid. Native brewing, egg drop and shard behavior require game tests; no public push of new untested code yet.

### PR052 — Spider Pig rider controls and breeding (cloud, runtime pending)
Read existing movement mappings only during an actual ride; server verifies authenticated owner, saddle, and vehicle, and rejects stale input. Added charge/exhaustion, wall climb, breeding and persisted cooldown tags. Native 37/37 tests pass. Need integrated host/guest mount and actual keyboard/controller tests, seat offset, original jump charge gauge, exact cobweb collision immunity, breeding adult aging and persistence; six new spawn eggs need engine validation. No in-game test performed on this cloud executor.

### PR053 — Minion tracker, spawn weights and missing loot (cloud)
Original tracker recipe, native widget screen, server-validated ownership/name/terrain option and creative tame, shoulder preference tag (actual shoulder riding remains open), original external egg icon references, four 5%-weight spawn additions matched to vanilla counterparts, exact missing loot tables. 40/40 native tests pass. Runtime issues: shoulder rendering/attachment, GUI assets and text/controller, payload host+guest, natural spawn frequency and structure pool, XP/loot, all cloud changes need actual integration. Plain cargo wasm target cannot link shared `horizon_group_state`; use exact genuine Horizon packer instead. Do not claim compiled standalone WASM or game validation.

### PR054 — Original config, Chemical X safeguards, original audio and shard hit identity
44 native unit tests pass. Exact upstream defaults, authoritative reload, conversion eligibility/terrain bounds, original external sound event metadata (35), actual item-specific hit queue. Runtime checks: configuration loading on native/wasm; custom mapping registry and failed spawn; all sounds and subtitles; potion effects and advancement; damage-resistant component; shard melee durability and PvP/mob attackers not covered by player-on-mob item part; game XP, charged loot and shoulder riding still pending. Original art/audio referenced, never distributed.

### PR055 — Original XP and charged killer loot
Original base XP 20 for Zombie/Creeper/Skeleton, 50 for Enderman (26.4.1 generated Enemy constants); contextual charged-creeper death loot, single minion roll persisted. Native 46 passed. Runtime verify actual drops, gamerule, charged kills from explosion and melee, recently-hit player credit and persistence across delayed deaths. Official pinned cargo-horizon-mod builder compiled; package validation still in progress.

### PR056 — Recent-player credit, minion fuse fidelity, kept model optimization
49 native tests pass. Player attribution through delayed death persisted; original minion swelling/ignition/lightning/fall, peaceful tame survival and explosion immunity. Kept geometry for zombie and minion with exact pose-tree fallback, runtime visual/CPU comparison pending (no measured gain). Actual shoulder riding and white-flash overlay still unsupported, verify controller and sound in real Horizon. Official compiler building 46-test stage first, then re-stage latest and validate.

### PR057 — Genuine cloud WASM package and static validation
Official exact Horizon source cargo-horizon-mod build succeeded (Rust 1.99.1); package check `ok:true`, SHA256 5150482949b4c9731be249219c5176d8585b3435fec86fca6f91382979582663. Fixed tracker top-level max stack size after first packer error; validated all 163 entries and module hash. 50 tests pass. External JAR lookup unchecked due TLS issuer error; no art/audio inside archive. Actual game test is still required, including retained models, spawn, configuration, tracker and Chemical X. Candidate not a release.

## PR 046 - Desktop candidate smoke and brewing schema fix

Runtime, 2026-12-28: seven actual eggs each spawned one expected custom entity in a disposable Horizon world, using the original local JAR. The candidate's four brewing recipes were rejected because Horizon's 26.4.1 `PotionIngredient` codec expects `reagent: {"item": "..."}` instead of a bare ID. Corrected all four; the user's installed Nightly 0ee5716 loaded 49 pack files instead of 45, with no recipe parse errors. Actual brewing completion remains untested. Chemical X spawned eight Skull Spirits and one mutant zombie from a tightly clustered group in both the candidate runtime and 0ee5716; nearby blasts killed other targets, so this is not an isolated probability measurement. The old Spider Pig test produced a conversion and an owner tag, but did not confirm feeding, saddle or passenger relation; retest with a single uniquely targeted pig. Local development candidate installed with explicit user permission; no existing user saves opened or modified. No public binary or original assets published.

## PR 047 - Creative inventory and localization

User found no dedicated creative page. Added `data/mutantmonsters/horizon/creative_tab/monsters.json` with every registered item (22 unique IDs), Chemical X icon and a language key. Completed the Brazilian Portuguese armor/part names, removed prototype suffixes from displayed names and kept the development marker in the mod manifest. Official a397cae package checker passed. Actual user-launcher 0ee5716 in a separate world displayed page 2/2 titled Monstros Mutantes and all 22 item slots; compared the returned UI item IDs with the declarations. The English language file covers the same 54 keys; English GUI and all tracker labels are not fully runtime verified. Updated the local development package with user permission; no production world touched.

## Issue 048 - Red damage overlay on custom entity renderers

User reproduced absent red hurt flash in the real game. `LivingRenderState.has_red_overlay` is exposed by the SDK; however, native/WASM custom EntityRenderer submit draws through BlockEntityDrawContext, and model_part/kept_model implement multiplicative RGB tint. This cannot reproduce the vanilla additive/semitransparent red overlay faithfully (black pixels remain black). Expected: the red damage flash on custom model textures and retained geometry with the same timing and alpha/cutout as vanilla; normal frames unchanged. Reproduction: create a creative test world, summon mutantmonsters:mutant_zombie, apply nonlethal damage; compare against vanilla and original Java mod. Proposed upstream API: expose an explicit hurt overlay parameter or scoped draw state on custom entity model submission, apply the same shader blending and light semantics as built-in living models, and ensure the WASM and retained-geometry paths both honor it. Test bright and black texture pixels, normal/hurt frames, emissive eyes, charged shell, damage/death timing and no additional geometry serialization. No overlay workaround has been shipped yet.

## PR 049 - Skeleton, Spider Pig, snow-golem and performance regression review

Confirmed from original Java and real Horizon: Spider Pig with a single owned target consumes one carrot and heals 30 to 33 HP, accepts a saddle, and actual rider and vehicle co-move nearly five blocks in 30 ticks of forward input. Horizon command NBT does not expose the passenger relation in this test; movement and aligned rider position are the proof. Charged leap, controller and multiplayer remain open.

Skeleton fixes preserve original shot eye position with scale, accuracy rules, prepared volleys and sounds. The original shaft and four tip fins match the five parts of the local model. Real 0.1.0 RC2 targeted scripts passed: one shot reduced a 100 HP villager to 90 and applied all three forced test effects; airborne multi-shot left 17 projectiles after a hit and cleaned up by expiry; shatter reduced a nearby villager to 13, left distant target at 20, removed the intact body, spawned 18 original body pieces and allowed head collection. Native arrow larger hit inflation and underwater drag remain SDK limitations. Shatter uses the post-death event after native loot/XP to avoid duplicates.

Golem-owned ice projectiles now use their own hostile filter instead of the Enderman's attack exclusions; narrow damage aliases for mutant enderman/clone avoid carrier projectile immunity, without affecting friendly targets or scream/teleport immunity. Real isolated test: Mutant Enderman 200 to 192 HP; friendly cow stayed 10 HP. No world edits or graphics reduction. Optimized weather reads, cached classifications within a tick, avoided redundant snowball collision work and proved pumpkin face equivalence in unit tests. 57 unit tests passed; official pinned WASM compiler and checker succeeded.

## Issue 050 - Packer rewrites brewing PotionIngredient

The a397cae WASM packer's recipe compatibility normalization reverts the correctly nested brewing reagent into a bare string. The runtime rejects it (invalid ingredient null). The post-build repair in scripts/fix-brewing-package.py restores the four reagent objects without modifying WASM, original art, or any other recipe. Runtime RC3 verified all four actual brewing stands finished and produced Chemical X after the 400-tick brewing cycle. Candidate remains a development preview.
