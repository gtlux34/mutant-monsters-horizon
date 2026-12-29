//! Native arrow fallback for the current pinned SDK (SpawnBody has no Arrow).
//! Finite numeric parameters only, fixed namespaced command, no player input.
//! Replace this isolated adapter when the SDK supports native projectile spawning.
use mod_api::*;use std::{collections::{HashMap,HashSet},sync::Mutex};
pub const TAG:&str="mm_horizon_mutant_arrow";
pub fn shoot(h:&mut dyn ServerHost,e:EntityRef,target:EntityRef,speed:f64,spread:f64,effects:bool,rng:&mut u64)->bool{
 let(Some(p),Some(q),Some(uuid))=(e.position(h),target.position(h),e.known_uuid(h))else{return false;};
 let height=target.dimensions(h).map(|x|x[1]).unwrap_or(1.8);
 let p=[p[0],p[1]+3.15,p[2]];let random=|r:&mut u64|(crate::combat::attack_rand(r,10001)as f64/5000.-1.)*spread;
 let d=[q[0]-p[0]+random(rng),q[1]+height*0.8-p[1]+random(rng),q[2]-p[2]+random(rng)];
 let n=d[0].hypot(d[1]).hypot(d[2]);if !n.is_finite()||n<1e-6||!speed.is_finite()||!p.iter().all(|v|v.is_finite()){return false;}
 let v=[d[0]/n*speed,d[1]/n*speed,d[2]/n*speed];let owner=[(uuid>>96)as i32,(uuid>>64)as i32,(uuid>>32)as i32,uuid as i32];
 let yaw=180.+d[0].atan2(d[2]).to_degrees();let pitch=d[1].atan2(d[0].hypot(d[2])).to_degrees();
 let mut tags=format!("\"{TAG}\"");
 if effects{let force=e.tags(h).unwrap_or_default().iter().any(|t|t=="mm_horizon_test_arrow_effects");for(i,n)in ["poison","hunger","slowness"].iter().enumerate(){if force||crate::combat::attack_rand(rng,4)==0{let ticks=(if i==0{80}else{120})+crate::combat::attack_rand(rng,60);tags.push_str(&format!(",\"mm_arrow_{n}_{ticks}\""));}}}
 let cmd=format!("summon minecraft:arrow {:.6} {:.6} {:.6} {{Motion:[{:.6}d,{:.6}d,{:.6}d],Rotation:[{:.6}f,{:.6}f],NoGravity:1b,pickup:0b,crit:1b,damage:2.0d,Owner:[I;{},{},{},{}],Tags:[{}]}}",p[0],p[1],p[2],v[0],v[1],v[2],yaw,pitch,owner[0],owner[1],owner[2],owner[3],tags);
 e.run_command_silent(h,&cmd,PermissionLevel::Gamemasters)
}

#[derive(Clone,Copy)]struct Arrow{e:EntityRef,age:u16,effects:[i32;3]}
#[derive(Default)]pub struct ArrowBridge{arrows:Mutex<HashMap<u32,Arrow>>,impacts:Mutex<HashSet<u32>>,effects:Mutex<Vec<(u32,[i32;3])>>}
impl ArrowBridge{
 pub fn join(&self,h:&mut dyn ServerHost,ev:&EntityJoinLevelEvent<'_>){if ev.kind!="minecraft:arrow"{return;}if let Some(e)=h.entity(ev.entity){let tags=e.tags(h).unwrap_or_default();if !tags.iter().any(|t|t==TAG){return;}let mut effects=[0;3];for(i,n)in ["poison","hunger","slowness"].iter().enumerate(){let prefix=format!("mm_arrow_{n}_");effects[i]=tags.iter().find_map(|t|t.strip_prefix(&prefix)?.parse::<i32>().ok()).unwrap_or(0).clamp(0,179);}self.arrows.lock().unwrap().insert(e.id(),Arrow{e,age:0,effects});}}
 pub fn tracking(&self,h:&mut dyn ServerHost,ev:&PlayerStartTrackingEvent<'_>){if ev.kind!="minecraft:arrow"{return;}if let Some(e)=h.entity(ev.entity){if e.tags(h).unwrap_or_default().iter().any(|t|t==TAG){let a=crate::skeleton_arrow_visual::angle(h,e);if let Some(p)=h.player(ev.player){crate::skeleton_arrow_visual::send(h,p,e.id(),a);}}}}
 pub fn stop_tracking(&self,h:&mut dyn ServerHost,ev:&PlayerStopTrackingEvent<'_>){if ev.kind=="minecraft:arrow"{if let Some(p)=h.player(ev.player){crate::skeleton_arrow_visual::send(h,p,ev.entity,None);}}}
 pub fn impact(&self,h:&mut dyn ServerHost,ev:&ProjectileImpactEvent<'_>)->Flow{if ev.kind!="minecraft:arrow"{return Flow::Continue;}let Some(e)=h.entity(ev.projectile)else{return Flow::Continue;};if !e.tags(h).unwrap_or_default().iter().any(|t|t==TAG){return Flow::Continue;}if ev.entity_kind==crate::skeleton_bridge::KIND{return Flow::Cancel;}self.impacts.lock().unwrap().insert(ev.projectile);Flow::Continue}
 pub fn damaged(&self,ev:&LivingDamagePostEvent<'_>){if ev.source.direct<=0||ev.container.health_damage()<=0.{return;}if let Some(a)=self.arrows.lock().unwrap().get(&(ev.source.direct as u32)).copied(){if a.effects.iter().any(|d|*d>0){self.effects.lock().unwrap().push((ev.entity as u32,a.effects));}}}
 pub fn tick(&self,h:&mut dyn ServerHost,ev:&ServerTickEvent<'_>){if !matches!(ev.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}let effects=std::mem::take(&mut*self.effects.lock().unwrap());for(id,ds)in effects{if let Some(e)=h.entity(id){if let Some(l)=h.living(e){for(i,n)in ["minecraft:poison","minecraft:hunger","minecraft:slowness"].iter().enumerate(){if ds[i]>0{if let Some(key)=h.effect_key(n){let _=l.add_effect(h,&ActiveEffect::new(key,ds[i],if i==0{0}else{1},false,true,true));}}}}}}
 let impacts=std::mem::take(&mut*self.impacts.lock().unwrap());let entries=std::mem::take(&mut*self.arrows.lock().unwrap());for(id,mut a)in entries{if !matches!(h.entity_residency(a.e),EntityResidency::InPlace){continue;}a.age+=1;if a.age<=2||a.age%10==0{crate::skeleton_arrow_visual::report(h,a.e);}if impacts.contains(&id)||a.age>200{let _=a.e.discard(h);}else{self.arrows.lock().unwrap().insert(id,a);}}
 }
}

