//! 100-tick death implosion/explosion, including player-owned egg when mob loot is enabled.
use mod_api::*;use std::{collections::HashMap,sync::Mutex};
const KIND:&str="mutantmonsters:mutant_creeper";pub const DYING:&str="mm_horizon_creeper_final";const FINISH:&str="mm_horizon_creeper_finalizing";const TIMER:&str="mm_horizon_creeper_final_timer_";const OWNER:&str="mm_horizon_creeper_final_owner_";const BLAST:&str="mutantmonsters:mutant_creeper_blast";
#[derive(Clone)]struct Death{e:EntityRef,left:u8,charged:bool,cause:String,direct:Option<EntityRef>,causing:Option<EntityRef>,owner:Option<u128>}
#[derive(Default)]pub struct CreeperDeath{active:Mutex<HashMap<u32,Death>>}
impl CreeperDeath{
 pub fn join(&self,host:&mut dyn ServerHost,event:&EntityJoinLevelEvent<'_>){if event.kind!=KIND{return;}if let Some(e)=host.entity(event.entity){let tags=e.tags(host).unwrap_or_default();if tags.iter().any(|t|t==DYING){let left=tags.iter().filter_map(|t|t.strip_prefix(TIMER)?.parse::<u8>().ok()).filter(|t|*t>0&&*t<=100).min().unwrap_or(100);let owner=tags.iter().find_map(|t|u128::from_str_radix(t.strip_prefix(OWNER)?,16).ok());self.active.lock().unwrap().insert(e.id(),Death{e,left,charged:tags.iter().any(|t|t=="mm_horizon_creeper_charged"),cause:"minecraft:generic".into(),direct:None,causing:None,owner});}}}
 pub fn leave(&self,event:&EntityLeaveLevelEvent<'_>){if event.kind==KIND{self.active.lock().unwrap().remove(&event.entity);}}
 pub fn tracking(&self,host:&mut dyn ServerHost,event:&PlayerStartTrackingEvent<'_>){if let Some(a)=self.active.lock().unwrap().get(&event.entity).cloned(){if let Some(p)=host.player(event.player){crate::creeper_visual::send(host,p,event.entity,a.charged,0,(100-a.left).max(1));}}}
 pub fn death(&self,host:&mut dyn ServerHost,event:&LivingDeathEvent<'_>,charged:bool)->Flow{
  if event.kind!=KIND{return Flow::Continue;}let Some(e)=host.entity(event.entity)else{return Flow::Continue;};let tags=e.tags(host).unwrap_or_default();
  if tags.iter().any(|t|t==FINISH)||event.source.damage_type=="minecraft:out_of_world"{return Flow::Continue;}
  let Some(m)=host.mob(e)else{return Flow::Continue;};if !m.living().set_health(host,1.){return Flow::Continue;}
  if tags.iter().any(|t|t==DYING){return Flow::Cancel;}
  let direct=(event.source.direct>0).then(||host.entity(event.source.direct as u32)).flatten();let causing=(event.source.causing>0).then(||host.entity(event.source.causing as u32)).flatten();
  let owner=crate::rewards::credit(host,e,event.source.causing);crate::rewards::extend(host,e,100);
  e.add_tag(host,DYING);e.add_tag(host,&format!("{TIMER}100"));if let Some(u)=owner{e.add_tag(host,&format!("{OWNER}{u:032x}"));}let _=m.stop(host);let _=m.set_ai_paused(host,true);let _=e.set_pose(host,Pose::Dying,false);let _=e.play_sound(host,"mutantmonsters:entity.mutant_creeper.death",2.,1.);crate::creeper_visual::broadcast(host,e,charged,0,1);
  self.active.lock().unwrap().insert(e.id(),Death{e,left:100,charged,cause:event.source.damage_type.into(),direct,causing,owner});Flow::Cancel
 }
 pub fn tick(&self,host:&mut dyn ServerHost,event:&ServerTickEvent<'_>){if !matches!(event.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}let deaths:Vec<_>=self.active.lock().unwrap().values().cloned().collect();for mut a in deaths{
  let e=a.e;if !matches!(host.entity_residency(e),EntityResidency::InPlace){continue;}let(Some(p),Some(level),Some(m))=(e.position(host),e.level(host),host.mob(e))else{continue;};let _=m.set_ai_paused(host,true);let _=e.set_pose(host,Pose::Dying,false);
  let power=if a.charged{12.}else{8.};let radius=power as f64*1.5;let dims=e.dimensions(host).unwrap_or([1.99,2.8]);let r=radius+dims[0]/2.;let scale=(101-a.left)as f64/100.*0.09;
  let min=[p[0]-r,p[1]-radius,p[2]-r];let max=[p[0]+r,p[1]+dims[1]+radius,p[2]+r];
  for t in level.entities_in(host,min,max).unwrap_or_default(){if t==e{continue;}if let Some(u)=t.known_uuid(host){if let Some(pl)=host.player(u){if pl.is_creative(host)==Some(true)||pl.is_spectator(host)==Some(true){continue;}}}if let Some(q)=t.position(host){let v=[p[0]-q[0],p[1]-q[1],p[2]-q[2]];let d=v[0].hypot(v[1]).hypot(v[2]);if d>1e-6{let _=t.push(host,[v[0]/d*scale,v[1]/d*scale,v[2]/d*scale]);}}}
  if a.left%10==0{crate::creeper_visual::broadcast(host,e,a.charged,0,(100-a.left).max(1));}
  if a.left>1{let next=format!("{TIMER}{}",a.left-1);if e.add_tag(host,&next){e.remove_tag(host,&format!("{TIMER}{}",a.left));a.left-=1;self.active.lock().unwrap().insert(e.id(),a);}continue;}
  self.active.lock().unwrap().remove(&e.id());e.add_tag(host,FINISH);e.remove_tag(host,DYING);e.remove_tag(host,&format!("{TIMER}1"));
  let settings=ExplosionSettings{damage_type:Some(BLAST.into()),..Default::default()};let fire=e.is_on_fire(host)==Some(true);let _=level.explode(host,Some(e),p,power,fire,ExplosionInteraction::Mob,settings);

  if let Some(owner)=a.owner{let loot=level.game_rule(host,"minecraft:mob_drops").ok().flatten().or_else(||level.game_rule(host,"mob_drops").ok().flatten());if matches!(loot,Some(GameRuleValue::Bool(true))){let _=crate::egg_bridge::spawn(host,level,p,owner,a.charged);}}
  let _=e.set_damage_cooldown_time(host,0);let r=e.hurt(host,&a.cause,1000.,a.direct,a.causing);if r!=Some(true){let _=e.hurt(host,"minecraft:generic_kill",1000.,None,None);}
 }}
}


