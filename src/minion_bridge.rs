//! Hostile minion behavior; tamed egg ownership, shoulder riding and pet interactions follow.
use mod_api::*;use std::sync::Mutex;use std::collections::HashMap;
pub const KIND:&str="mutantmonsters:creeper_minion";pub const OWNER:&str="mm_horizon_minion_owner_";pub const CHARGED:&str="mm_horizon_minion_charged";pub const TAMED:&str="mm_horizon_minion_tamed";pub const SIT:&str="mm_horizon_minion_sit";const RADIUS:&str="mm_horizon_minion_radius_";const FUSE:&str="mm_horizon_minion_fusing";const IGNITED:&str="mm_minion_ignited";const BLAST:&str="mutantmonsters:creeper_minion_blast";
#[derive(Clone,Copy)]struct Minion{e:EntityRef,init:bool,owner:Option<u128>,tamed:bool,charged:bool,ticks:u8,old_pause:bool,recover:u8}
#[derive(Default)]pub struct MinionBridge{known:Mutex<HashMap<u32,Minion>>,hits:Mutex<Vec<(u32,u32)>>}
pub fn spawn_pet(host:&mut dyn ServerHost,level:LevelRef,pos:[f64;3],owner:u128,charged:bool)->Option<EntityRef>{
 let e=level.spawn_mob(host,KIND,pos,SpawnReason::MobSummoned)?;e.add_tag(host,&format!("{OWNER}{owner:032x}"));e.add_tag(host,TAMED);e.add_tag(host,SIT);if charged{e.add_tag(host,CHARGED);}if let Some(m)=host.mob(e){let _=m.set_persistence_required(host);let _=m.set_target(host,None);let _=m.stop(host);let _=m.set_ai_paused(host,true);}let _=e.set_pose(host,Pose::Sitting,false);Some(e)
}
pub(crate) fn radius(tags:&[String])->u8{tags.iter().filter_map(|t|t.strip_prefix(RADIUS)?.parse::<u8>().ok()).filter(|n|(20..=40).contains(n)).max().unwrap_or(20)}
fn d2(p:[f64;3],q:[f64;3])->f64{(p[0]-q[0]).powi(2)+(p[1]-q[1]).powi(2)+(p[2]-q[2]).powi(2)}
impl MinionBridge{
 pub fn join(&self,host:&mut dyn ServerHost,event:&EntityJoinLevelEvent<'_>){if event.kind==KIND{if let Some(e)=host.entity(event.entity){self.known.lock().unwrap().insert(event.entity,Minion{e,init:false,owner:None,tamed:false,charged:false,ticks:0,old_pause:false,recover:0});}}}
 pub fn leave(&self,event:&EntityLeaveLevelEvent<'_>){if event.kind==KIND{self.known.lock().unwrap().remove(&event.entity);}}
 pub fn tracking(&self,host:&mut dyn ServerHost,event:&PlayerStartTrackingEvent<'_>){if event.kind==KIND{if let Some(p)=host.player(event.player){let charged=host.entity(event.entity).and_then(|e|e.tags(host)).unwrap_or_default().iter().any(|t|t==CHARGED);crate::creeper_visual::send(host,p,event.entity,charged,0,0);let fuse=self.known.lock().unwrap().get(&event.entity).map(|x|x.ticks).unwrap_or(0);crate::minion_fuse::send(host,p,event.entity,fuse);}}}
 pub fn interact(&self,side:HostSide,event:&EntityInteractEvent<'_>)->Option<InteractionResult>{if event.kind!=KIND{return None;}let host=match side{HostSide::Server(host)=>host,HostSide::Client(client)=>{return if event.hand==Hand::Main&&event.stack.map(|s|matches!(s.item().id(client).as_str(),"minecraft:gunpowder"|"minecraft:tnt"|"minecraft:flint_and_steel"|"minecraft:fire_charge"|crate::minion_tracker::ITEM)).unwrap_or(true){Some(InteractionResult::Success)}else{None};}};let e=host.entity(event.entity as u32)?;let tags=e.tags(host)?;if event.hand==Hand::Main&&event.stack.is_some_and(|s|s.item().id(host)==crate::minion_tracker::ITEM){if let Some(p)=host.acting_player(){if crate::minion_tracker::interact(host,e,p){if !tags.iter().any(|t|t==TAMED){if let Some(a)=self.known.lock().unwrap().get_mut(&e.id()){a.init=false;}}return Some(InteractionResult::SuccessServer);}}return None;}if !tags.iter().any(|t|t==TAMED){if tags.iter().any(|t|t==IGNITED){return None;}let stack=event.stack?;let k=stack.item().id(host);if !matches!(k.as_str(),"minecraft:flint_and_steel"|"minecraft:fire_charge"){return None;}let p=host.acting_player()?;let living=host.living(p.entity())?;let slot=if event.hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand};let held=living.equipment(host,slot)?;if held.item().id(host)!=k{return None;}
 if p.is_creative(host)!=Some(true){if k=="minecraft:flint_and_steel"{let _=living.hurt_and_break(host,slot,1);}else if living.set_equipment(host,slot,held.shrink(1)).is_err(){return None;}}e.add_tag(host,IGNITED);let _=p.award_stat(host,StatType::Used,&k,1);let _=e.play_sound(host,"minecraft:item.flintandsteel.use",1.,1.);return Some(InteractionResult::SuccessServer);}let debug=tags.iter().any(|t|t=="mm_horizon_test_pet");if debug{e.add_tag(host,if event.hand==Hand::Main{"mm_horizon_interact_main"}else{"mm_horizon_interact_off"});}if event.hand!=Hand::Main{return Some(InteractionResult::Consume);}let Some(p)=host.acting_player()else{if debug{e.add_tag(host,"mm_horizon_actor_missing");}return None;};let owner=p.uuid();if debug{e.add_tag(host,&format!("mm_horizon_actor_{owner:032x}"));}if !tags.iter().any(|t|t==&format!("{OWNER}{owner:032x}")){return None;}if let Some(stack)=event.stack{
   let kind=stack.item().id(host);
   if kind=="minecraft:gunpowder"||kind=="minecraft:tnt"{
     let m=host.mob(e)?;let slot=p.selected_slot(host)? as u32;let held=p.inventory_slots(host)?.into_iter().find(|(i,_)|*i==slot).map(|(_,s)|s)?;if debug{e.add_tag(host,&format!("mm_upgrade_slot_{slot}"));}
     let held_kind=held.item().id(host);if debug{e.add_tag(host,&format!("mm_upgrade_held_{held_kind}"));e.add_tag(host,&format!("mm_upgrade_event_{kind}"));}if held_kind!=kind{if debug{e.add_tag(host,"mm_upgrade_mismatch");}return None;}
     let l=m.living();let old=l.max_health(host).unwrap_or(4.) as f64;let hp=l.health(host).unwrap_or(old as f32);if debug{e.add_tag(host,&format!("mm_upgrade_health_{hp}_max_{old}"));}
     let r=radius(&tags);
     if kind=="minecraft:gunpowder"&&hp as f64>=old&&old>=20.||kind=="minecraft:tnt"&&r>=40{return None;}
     if p.is_creative(host)!=Some(true){if p.set_inventory_slot(host,slot,held.clone().shrink(1)).is_err(){if debug{e.add_tag(host,"mm_upgrade_consumption_refused");}return None;}}
     let ok=if kind=="minecraft:gunpowder"{l.set_attribute_base(host,"minecraft:max_health",(old+1.).min(20.))||l.set_attribute_base(host,"max_health",(old+1.).min(20.))}else{e.add_tag(host,&format!("{RADIUS}{}",r+2))};
     if !ok{if debug{e.add_tag(host,"mm_upgrade_mutation_failed");}if p.is_creative(host)!=Some(true){let _=p.set_inventory_slot(host,slot,Some(held));}return None;}
     if kind=="minecraft:gunpowder"{let _=l.heal(host,1.);}else if r>20{e.remove_tag(host,&format!("{RADIUS}{r}"));}
     return Some(InteractionResult::SuccessServer);
   }
  }
  let sit=!tags.iter().any(|t|t==SIT);if sit{e.add_tag(host,SIT);}else{e.remove_tag(host,SIT);}if let Some(m)=host.mob(e){let _=m.set_target(host,None);let _=m.stop(host);let _=m.set_ai_paused(host,sit);}let _=e.set_pose(host,if sit{Pose::Sitting}else{Pose::Standing},false);Some(InteractionResult::SuccessServer)}
 pub fn incoming(&self,event:&mut LivingIncomingDamageEvent<'_>)->Flow{
  if event.kind!=KIND{return Flow::Continue;}if !matches!(event.source.damage_type,"minecraft:explosion"|"minecraft:player_explosion"|"mutantmonsters:mutant_creeper_blast"|"mutantmonsters:creeper_minion_blast"){return Flow::Continue;}
  if self.known.lock().unwrap().get(&(event.entity as u32)).map(|a|a.tamed).unwrap_or(false){return Flow::Cancel;}
  if event.container.new_damage()>2.{event.container.set_new_damage(2.);}Flow::Continue
 }
 pub fn lightning(&self,h:&mut dyn ServerHost,e:EntityRef){if let Some(a)=self.known.lock().unwrap().get_mut(&e.id()){a.charged=true;e.add_tag(h,CHARGED);}else{return;}crate::creeper_visual::broadcast(h,e,true,0,0);}
 pub fn fall(&self,event:&LivingFallEvent){if event.kind==KIND&&!event.cancelled&&event.distance.is_finite(){if let Some(a)=self.known.lock().unwrap().get_mut(&event.entity){a.ticks=a.ticks.saturating_add((event.distance.max(0.)*1.5)as u8).min(21);}}}
 pub fn detonate(&self,h:&dyn ServerHost,event:&mut ExplosionDetonateEvent){event.entities.retain(|e|e.kind(h).map(|k|k.id(h)).as_deref()!=Some(KIND)||!e.tags(h).unwrap_or_default().iter().any(|t|t==TAMED));}
 pub fn damaged(&self,event:&LivingDamagePostEvent<'_>){
  if event.source.causing<=0||event.container.health_damage()<=0.||event.source.damage_type==BLAST{return;}
  if self.known.lock().unwrap().values().any(|a|a.tamed){let mut hits=self.hits.lock().unwrap();if hits.len()<64{hits.push((event.source.causing as u32,event.entity as u32));}}
 }
 pub fn prevent_vanilla(&self,event:&ExplosionStartEvent<'_>)->Flow{if event.explosion.damage_type!=BLAST&&event.explosion.source.map(|id|self.known.lock().unwrap().contains_key(&id)).unwrap_or(false){Flow::Cancel}else{Flow::Continue}}
 pub fn tick(&self,host:&mut dyn ServerHost,event:&ServerTickEvent<'_>){if !matches!(event.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}
  let entries:Vec<_>=self.known.lock().unwrap().values().copied().collect();let hits=std::mem::take(&mut *self.hits.lock().unwrap());
  for mut a in entries{let e=a.e;if !matches!(host.entity_residency(e),EntityResidency::InPlace){continue;}if e.is_alive(host)!=Some(true){self.known.lock().unwrap().remove(&e.id());continue;}
   let(Some(m),Some(level),Some(p))=(host.mob(e),e.level(host),e.position(host))else{continue;};
   if !a.init{let tags=e.tags(host).unwrap_or_default();a.owner=tags.iter().find_map(|t|u128::from_str_radix(t.strip_prefix(OWNER)?,16).ok());a.charged=tags.iter().any(|t|t==CHARGED);a.tamed=tags.iter().any(|t|t==TAMED);if a.tamed{if let Some(goals)=m.target_goals(host){for g in goals{let _=m.remove_target_goal(host,g.id);}}}if tags.iter().any(|t|t==FUSE){let _=m.set_ai_paused(host,false);e.remove_tag(host,FUSE);}
    if let Some(goals)=m.goals(host){for g in goals{if g.id.to_ascii_lowercase().contains("swell")||g.id=="melee_attack"||a.tamed&&g.id.to_ascii_lowercase().contains("stroll"){let _=m.remove_goal(host,g.id);}}let _=m.add_goal(host,2,&GoalSpec::MeleeAttack{speed:1.2,follow_unseen:true});a.init=true;crate::creeper_visual::broadcast(host,e,a.charged,0,0);}
   }
   let owner=a.owner.and_then(|u|level.entity_by_uuid(host,EntityUuid(u)));
   let tags=e.tags(host).unwrap_or_default();if !a.tamed&&level.difficulty(host)==Some("peaceful"){let _=e.discard(host);self.known.lock().unwrap().remove(&e.id());continue;}let last_fuse=a.ticks;
   if a.tamed{
    let hurt=hits.iter().any(|(_,victim)|*victim==e.id());
    let mut sit=tags.iter().any(|t|t==SIT);if hurt&&sit{e.remove_tag(host,SIT);sit=false;}
    let _=e.set_pose(host,if sit{Pose::Sitting}else{Pose::Standing},false);
    if sit{if a.ticks>0{crate::minion_fuse::broadcast(host,e,0);}let _=m.set_target(host,None);let _=m.stop(host);let _=m.set_ai_paused(host,true);a.ticks=0;e.remove_tag(host,FUSE);if let Some(v)=self.known.lock().unwrap().get_mut(&e.id()){*v=a;}continue;}
    if a.ticks==0&&m.ai_paused(host)==Some(true){let _=m.set_ai_paused(host,false);}
    if let Some(o)=owner{
      for &(attacker,victim) in hits.iter().rev(){
       let id=if attacker==o.id(){victim}else if victim==o.id()||victim==e.id(){attacker}else{continue;};
       if id==o.id()||id==e.id(){continue;}
       if let Some(target)=host.entity(id){let kind=target.kind(host).map(|k|k.id(host)).unwrap_or_default();if matches!(kind.as_str(),"minecraft:player"|"mutantmonsters:creeper_minion"|"mutantmonsters:mutant_creeper"|"mutantmonsters:creeper_minion_egg"){continue;}if target.level(host)!=Some(level)||target.is_alive(host)!=Some(true){continue;}if target.position(host).map(|q|d2(p,q)>1024.).unwrap_or(true){continue;}if let Some(l)=host.living(target){let _=m.set_target(host,Some(l));break;}}
      }
    }
    if let Some(t)=m.target(host){if t.entity().is_alive(host)!=Some(true)||t.entity().level(host)!=Some(level)||t.entity().position(host).map(|q|d2(p,q)>1024.).unwrap_or(true){let _=m.set_target(host,None);}}
    if m.target(host).is_none()&&level.game_time(host).unwrap_or(0)%10==0{if let Some(q)=owner.and_then(|o|o.position(host)){if d2(p,q)>100.{let _=m.move_to(host,q,1.2);}else if d2(p,q)<25.{let _=m.stop(host);}}}
   }
   // Follow original parent's target, not the parent itself.
   if let Some(om)=owner.filter(|_|!a.tamed).and_then(|o|host.mob(o)){if let Some(t)=om.target(host){if t.entity()!=e&&Some(t.entity())!=owner{let _=m.set_target(host,Some(t));}}}
   let target=m.target(host).map(|l|l.entity()).filter(|t|Some(*t)!=owner);
   if a.recover>0{a.recover-=1;if let Some(v)=self.known.lock().unwrap().get_mut(&e.id()){*v=a;}continue;}
   let visible=tags.iter().any(|s|s==IGNITED)||target.and_then(|t|t.position(host).map(|q|(t,q))).map(|(t,q)|d2(p,q)<if a.ticks>0{36.}else{9.}&&m.living().has_line_of_sight(host,t)==Some(true)).unwrap_or(false);
   if visible{if a.ticks==0{a.old_pause=m.ai_paused(host).unwrap_or(false);let _=m.stop(host);let _=m.set_ai_paused(host,true);e.add_tag(host,FUSE);let mut rng=e.id()as u64^level.game_time(host).unwrap_or(0)as u64;let pitch=1.5+(crate::combat::attack_rand(&mut rng,1000)as f32-crate::combat::attack_rand(&mut rng,1000)as f32)*0.0002;let _=e.play_sound(host,"mutantmonsters:entity.creeper_minion.primed",1.,pitch);}a.ticks=a.ticks.saturating_add(1);}
   else if a.ticks>0{a.ticks-=1;if a.ticks==0{let _=m.set_ai_paused(host,a.old_pause);e.remove_tag(host,FUSE);}}
   if let(Some(t),Some(v),Some([min,max]))=(target,e.velocity(host),e.bounding_box(host)){if v.iter().map(|x|x*x).sum::<f64>()>0.8&&t.bounding_box(host).is_some_and(|[lo,hi]|(0..3).all(|i|hi[i]>=min[i]+v[i].min(0.)-0.5&&lo[i]<=max[i]+v[i].max(0.)+0.5)){a.ticks=26;}}
   if last_fuse!=a.ticks{crate::minion_fuse::broadcast(host,e,a.ticks);}if a.ticks>=26{let settings=ExplosionSettings{damage_type:Some(BLAST.into()),..Default::default()};let result=level.explode(host,Some(e),p,radius(&tags) as f32/10.+if a.charged{2.}else{0.},false,if tags.iter().any(|t|t==crate::minion_tracker::NO_BLOCKS){ExplosionInteraction::None}else{ExplosionInteraction::Mob},settings);if result.is_ok(){if let Some(o)=owner{if o.tags(host).unwrap_or_default().iter().any(|t|t=="mm_horizon_test_minion_check"){o.add_tag(host,"mm_horizon_minion_exploded");}}}else{a.ticks=0;let _=m.set_ai_paused(host,a.old_pause);e.remove_tag(host,FUSE);self.known.lock().unwrap().insert(e.id(),a);continue;}if a.tamed&&radius(&tags)>20{a.ticks=0;crate::minion_fuse::broadcast(host,e,0);a.recover=26;let _=m.set_ai_paused(host,false);e.remove_tag(host,FUSE);self.known.lock().unwrap().insert(e.id(),a);continue;}let _=e.discard(host);self.known.lock().unwrap().remove(&e.id());continue;}
   if let Some(v)=self.known.lock().unwrap().get_mut(&e.id()){*v=a;}
  }
 }
}












