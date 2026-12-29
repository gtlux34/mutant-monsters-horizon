# Performance and fidelity review (development)

This review is based on the Rust/Horizon source and the exact-pinned original
Mutant Monsters source. It is not an FPS or tick-time benchmark.

## Confirmed duplicated work removed

- **Snow Golem terrain:** the unchanged 5 by 5 scan without corners examines
  21 cells and reads three current block states per cell (63 state reads per
  tick, at most 1,260/s per fully active golem at 20 TPS). Each read previously
  crossed the guest/host boundary again to produce the canonical state name.
  A per-tick immutable `BlockState` classification cache keeps the same
  positional reads, order, survival checks, random rolls and block updates,
  but converts each distinct state to its name once in that scan. No position
  is cached; earlier writes can still change later reads.
- **Snow Golem weather:** rain/sky reads are only needed by existing 20-tick
  warm-rain damage and 80-tick cold-rain healing. The water check, damage,
  healing and all terrain updates retain the original tick cadence.
- **Snowball healing sweep:** normal snowballs remain tracked and stale
  handles cleaned. The extra wall ray is required only when their segment
  intersects a golem. Nearest-hit order, equality with wall intersection and
  other living-entity occlusion remain unchanged.
- **Snow Golem rendering:** the pumpkin previously cloned a second whole
  golem UV model and ran the entire pose routine a second time. Only its outer
  head shell contributes pixels. Reuse the same posed body's head hierarchy
  and the cached outer pumpkin shell with the original pumpkin UVs. The
  comparison test checks output polygon positions, UVs and normals against
  the previous whole-UV-model routine.
- **Kept models:** after a result is cached, initialization avoids another
  local-player host lookup. Collect overrides once instead of counting every
  part and then traversing the same tree. The fallback pose copy checks the
  hierarchy while walking it instead of repeatedly counting each subtree.

## Remaining hotspots (not benchmarked)

1. Skeleton, Enderman and Spider Pig still flatten posed model polygons on the
   guest side during rendering. Preserving tree/pose data for the native kept
   model API may save serialization and CPU, but the current flattened
   transformation path has prior visual verification. Do not switch by
   assumption. Validate exact head/body visibility, scale, normals, eyes/glow,
   death, held blocks, crossbow and saddle in matching screenshots first.
2. Snow terrain still performs positional block-state reads every active tick.
   A lower tick rate, stale position cache, or smaller radius would alter
   gameplay, so none are proposed here.
3. Some AI targeting reads and projectile swept intersections operate per
   active entity. Profile before reducing cadence or replacing collision math.
   Avoid introducing a full-world scan.
4. Renderer and server-state caches are cleared on client world unload or
   tracking changes where applicable. Test long sessions, save/reload and
   many unload/reload cycles for memory growth, rather than treating the
   absence of an obvious leak as proof.

## Valid A/B performance comparison

- Use the same world seed/dimension, resolution, render distance, viewing
  angle, graphics/light options, active game state and mob counts; cap FPS
  identically or uncapped for both runs. Warm up before measuring.
- In original Java vs Horizon, compare against that runtime's own vanilla/no
  mod baseline in matched scenes. Absolute FPS includes the engine difference
  and cannot by itself establish the mod's incremental overhead.
- Compare before/after candidate on the same Horizon build with 0/1/10/50
  active mobs; repeat moving/fighting, nearby/distant, snow/ice terrain
  mutation, projectiles and multiple concurrent renders. Keep all behavior
  and quality settings identical.
- Report average FPS, frame-time p95/p99 and 1% lows, CPU/GPU utilization
  and process memory, server tick time/TPS, median of repeated runs, and
  screenshot/state parity. Do not benchmark simultaneous Java/Horizon games
  competing for CPU and GPU. No measured performance percentages available.

## Scoped ice compatibility fix

The original ThrowableBlock performs 4..6 splash damage before the 4-point
direct hit for ice thrown by Mutant Snow Golem, with a separate hostile filter.
The prior Rust port accidentally also used the Enderman-owned target predicate
for golem collision and splash, excluding Mutant Endermen. The corrected
golem-owned path uses the existing golem hostile predicate and alive/living
checks. It cannot silently become an Enderman-owned shot when the golem's
owner handle no longer resolves; it keeps its launch identity and does not
damage friendly entities. Enderman/player-owned target rules stay unchanged.

The pinned Horizon's native Enderman carrier rejects tagged projectile
damage before the LivingIncomingDamage hook. The original Mutant Enderman and
Endersoul Clone are not blanket-immune; their custom damage logic decides
whether a hit is accepted. For golem shots against these two *custom* targets
only, internal damage aliases use the equivalent amount/owner/direct entity,
message/scaling/exhaustion and normal damage pipeline, but omit the
`is_projectile` tag so the original mutant's custom hook can decide.
No direct health mutation or invulnerability bypass is used. This is an SDK
compatibility approximation: projectile-specific enchantment/tag behavior for
those two custom targets differs until the API can override the carrier's
projectile immunity independently of the damage source. Vanilla Enderman
keeps its projectile-dodge behavior. Test actual ordinary/enderman/clone
hits, normal friendly entities, owner disappearance, and scream/teleport
immunity before claiming runtime parity.

### Short active-scene sample (not a statistical benchmark)

With the same 1280x720, render distance 3, seed and 5-second W-key path, the baseline and RC3 each spawned 10 mutant skeletons, 10 mutant snow golems and 10 zombies. Both used mob_griefing false, so the full terrain-mutating snow path was not exercised; fight outcomes are not identical. Average FPS 46.49 -> 48.47, 1% low 32.50 -> 36.70, CPU frame time 21.37 -> 20.50 ms; GPU time approximately 0.19 ms in both. Empty route approximately 120 FPS in both. This is a single short sample per version, not proven general improvement or comparison to the original Java mod. Repeated runs, active gameplay with mob_griefing true, and matching Java scenes remain pending.
