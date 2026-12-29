//! World effects of the upstream snow golem. Temperature is the exposed SDK
//! approximation for the Java environment attribute SNOW_GOLEM_MELTS.
use mod_api::*;
fn block(h:&dyn ServerHost,l:LevelRef,p:[i32;3])->Option<String>{h.block_state_string(l.block_state(h,p)?)}
fn water(n:&str)->bool{n=="minecraft:water"||n.starts_with("minecraft:water[")}
fn flowing(n:&str)->bool{water(n)&&n.contains("level=")&&!n.contains("level=0]")}
fn air(n:&str)->bool{matches!(n,"minecraft:air"|"minecraft:cave_air"|"minecraft:void_air")}
pub fn tick(h:&mut dyn ServerHost,e:EntityRef,l:LevelRef,p:[f64;3],rng:&mut u64){
 let q=[p[0].floor()as i32,p[1].floor()as i32,p[2].floor()as i32];let Some(temp)=l.temperature_at(h,q)else{return;};let t=l.game_time(h).unwrap_or(0);
 if temp>1.0&&t%60==0{let _=e.hurt(h,"minecraft:on_fire",1.,None,None);}
 let exposed=l.is_raining(h)==Some(true)&&l.can_see_sky(h,q)==Some(true);
 if t%80==0&&exposed&&temp<0.15{if let Some(a)=h.living(e){let _=a.heal(h,1.);}}
 if t%20==0&&(e.is_in_water(h)==Some(true)||exposed&&temp>=0.15&&l.is_raining_at(h,q)==Some(true)){let _=e.hurt(h,"minecraft:drown",1.,None,None);}
 if temp>1.0||e.on_ground(h)!=Some(true)||matches!(l.game_rule(h,"minecraft:mob_griefing").ok().flatten(),Some(GameRuleValue::Bool(false))){return;}
 let(Some(snow),Some(ice))=(h.block_state_id("minecraft:snow"),h.block_state_id("minecraft:ice"))else{return;};let flags=BlockUpdateFlags::NEIGHBORS|BlockUpdateFlags::CLIENTS;
 for dx in -2i32..=2{for dz in -2i32..=2{if dx.abs()==2&&dz.abs()==2{continue;}let at=[q[0]+dx,q[1],q[2]+dz];let down=[at[0],at[1]-1,at[2]];let above=[at[0],at[1]+1,at[2]];if !l.is_loaded(h,at){continue;}
 let here=block(h,l,at).unwrap_or_default();let below=block(h,l,down).unwrap_or_default();let high=block(h,l,above).unwrap_or_default();let can_snow=air(&here)&&l.can_survive(h,at,snow).unwrap_or(false);
 let can_ice=water(&below);
 if flowing(&here){let _=l.set_block(h,at,ice,flags);}if flowing(&high){let _=l.set_block(h,above,ice,flags);}
 let outer=dx.abs()==2||dz.abs()==2;let inner=dx.abs()==1||dz.abs()==1;
 if can_snow&&(!outer||crate::combat::attack_rand(rng,20)==0)&&(!inner||crate::combat::attack_rand(rng,10)==0){let _=l.set_block(h,at,snow,flags);}
 if can_ice&&(!outer||crate::combat::attack_rand(rng,14)==0)&&(!inner||crate::combat::attack_rand(rng,6)==0){let _=l.set_block(h,down,ice,flags);}
 }}
}
