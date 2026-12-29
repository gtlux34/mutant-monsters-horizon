//! World effects of the upstream snow golem. Temperature is the exposed SDK
//! approximation for the Java environment attribute SNOW_GOLEM_MELTS.
use mod_api::*;
use std::{collections::HashMap, hash::Hash};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct BlockFlags {
    air: bool,
    water: bool,
    flowing: bool,
}

fn classify_name(n: &str) -> BlockFlags {
    let water = n == "minecraft:water" || n.starts_with("minecraft:water[");
    BlockFlags {
        air: matches!(n, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"),
        water,
        flowing: water && n.contains("level=") && !n.contains("level=0]"),
    }
}

// Reuse the classification of an immutable state only within this tick. Never
// cache a block's position: preceding snow/ice placements can change later reads.
fn cached_flags<K: Eq + Hash>(
    cache: &mut HashMap<K, BlockFlags>,
    key: K,
    name: impl FnOnce() -> Option<String>,
) -> BlockFlags {
    *cache.entry(key).or_insert_with(|| {
        name().as_deref().map(classify_name).unwrap_or_default()
    })
}

fn block(
    h: &dyn ServerHost,
    l: LevelRef,
    p: [i32; 3],
    cache: &mut HashMap<BlockState, BlockFlags>,
) -> BlockFlags {
    let Some(state) = l.block_state(h, p) else {
        return BlockFlags::default();
    };
    cached_flags(cache, state, || h.block_state_string(state))
}

fn needs_weather(t: i64, temp: f32) -> bool {
    (t % 80 == 0 && temp < 0.15) || (t % 20 == 0 && temp >= 0.15)
}

pub fn tick(h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, p: [f64; 3], rng: &mut u64) {
    let q = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let Some(temp) = l.temperature_at(h, q) else { return; };
    let t = l.game_time(h).unwrap_or(0);
    if temp > 1.0 && t % 60 == 0 {
        let _ = e.hurt(h, "minecraft:on_fire", 1., None, None);
    }
    // Rain exposure is only consumed by these two periodic effects.
    let exposed = needs_weather(t, temp)
        && l.is_raining(h) == Some(true)
        && l.can_see_sky(h, q) == Some(true);
    if t % 80 == 0 && exposed && temp < 0.15 {
        if let Some(a) = h.living(e) { let _ = a.heal(h, 1.); }
    }
    if t % 20 == 0
        && (e.is_in_water(h) == Some(true)
            || exposed && temp >= 0.15 && l.is_raining_at(h, q) == Some(true))
    {
        let _ = e.hurt(h, "minecraft:drown", 1., None, None);
    }
    if temp > 1.0
        || e.on_ground(h) != Some(true)
        || matches!(
            l.game_rule(h, "minecraft:mob_griefing").ok().flatten(),
            Some(GameRuleValue::Bool(false))
        )
    {
        return;
    }
    let (Some(snow), Some(ice)) = (
        h.block_state_id("minecraft:snow"),
        h.block_state_id("minecraft:ice"),
    ) else { return; };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let mut cache = HashMap::with_capacity(8);
    for dx in -2i32..=2 {
        for dz in -2i32..=2 {
            if dx.abs() == 2 && dz.abs() == 2 { continue; }
            let at = [q[0] + dx, q[1], q[2] + dz];
            let down = [at[0], at[1] - 1, at[2]];
            let above = [at[0], at[1] + 1, at[2]];
            if !l.is_loaded(h, at) { continue; }
            let here = block(h, l, at, &mut cache);
            let below = block(h, l, down, &mut cache);
            let high = block(h, l, above, &mut cache);
            let can_snow = here.air && l.can_survive(h, at, snow).unwrap_or(false);
            let can_ice = below.water;
            if here.flowing { let _ = l.set_block(h, at, ice, flags); }
            if high.flowing { let _ = l.set_block(h, above, ice, flags); }
            let outer = dx.abs() == 2 || dz.abs() == 2;
            let inner = dx.abs() == 1 || dz.abs() == 1;
            if can_snow
                && (!outer || crate::combat::attack_rand(rng, 20) == 0)
                && (!inner || crate::combat::attack_rand(rng, 10) == 0)
            {
                let _ = l.set_block(h, at, snow, flags);
            }
            if can_ice
                && (!outer || crate::combat::attack_rand(rng, 14) == 0)
                && (!inner || crate::combat::attack_rand(rng, 6) == 0)
            {
                let _ = l.set_block(h, down, ice, flags);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weather_query_is_needed_only_on_original_effect_ticks() {
        for t in 0..=480 {
            for temp in [-1., 0.14999, 0.15, 0.5, 2., f32::NAN] {
                for rain_exposed in [false, true] {
                    let old_heal = t % 80 == 0 && rain_exposed && temp < 0.15;
                    let old_drown_rain = t % 20 == 0 && rain_exposed && temp >= 0.15;
                    let new_exposed = needs_weather(t, temp) && rain_exposed;
                    assert_eq!(old_heal, t % 80 == 0 && new_exposed && temp < 0.15);
                    assert_eq!(old_drown_rain, t % 20 == 0 && new_exposed && temp >= 0.15);
                }
            }
        }
    }

    #[test]
    fn repeated_states_keep_original_classification_with_one_metadata_lookup() {
        let names = [
            "minecraft:air",
            "minecraft:cave_air",
            "minecraft:void_air",
            "minecraft:water",
            "minecraft:water[level=0]",
            "minecraft:water[level=7]",
            "minecraft:stone",
            "minecraft:oak_stairs[facing=east,waterlogged=true]",
            "",
        ];
        let mut cache = HashMap::new();
        let mut calls = 0;
        for _ in 0..10 {
            for (key, name) in names.iter().enumerate() {
                let actual = cached_flags(&mut cache, key, || {
                    calls += 1;
                    if name.is_empty() { None } else { Some(name.to_string()) }
                });
                let old_water = *name == "minecraft:water" || name.starts_with("minecraft:water[");
                assert_eq!(actual.air, matches!(*name, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"));
                assert_eq!(actual.water, old_water);
                assert_eq!(actual.flowing, old_water && name.contains("level=") && !name.contains("level=0]"));
            }
        }
        assert_eq!(calls, names.len());
    }
}
