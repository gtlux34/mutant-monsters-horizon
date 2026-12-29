//! Creeper mutant: first combat milestone, no native vanilla self-detonation.
//! Checked on join rather than scanning the world. Special jumps/death, minions follow.
use mod_api::*;
use std::{collections::{HashMap,HashSet},sync::Mutex};
const KIND:&str="mutantmonsters:mutant_creeper";const CHARGED:&str="mm_horizon_creeper_charged";
#[derive(Default)]pub struct CreeperBridge{known:Mutex<HashMap<u32,(EntityRef,bool)>>,charged:Mutex<HashSet<u32>>,heals:Mutex<HashMap<u32,f32>>,hits:Mutex<Vec<(u32,u32)>>,actions:crate::creeper_actions::CreeperActions}
fn explosion(kind:&str)->bool{matches!(kind,"minecraft:explosion"|"minecraft:player_explosion"|"mutantmonsters:mutant_creeper_blast"|"mutantmonsters:creeper_minion_blast")}
impl CreeperBridge{
 pub fn is_charged(&self,id:u32)->bool{self.charged.lock().unwrap().contains(&id)}
 pub fn stop_actions(&self,id:u32){self.actions.leave(id);}
 pub fn join(&self,host:&mut dyn ServerHost,event:&EntityJoinLevelEvent<'_>){if event.kind!=KIND{return;}if let Some(e)=host.entity(event.entity){self.known.lock().unwrap().insert(event.entity,(e,false));if e.tags(host).unwrap_or_default().iter().any(|t|t==CHARGED){self.charged.lock().unwrap().insert(event.entity);}}}
 pub fn leave(&self,event:&EntityLeaveLevelEvent<'_>){if event.kind==KIND{self.known.lock().unwrap().remove(&event.entity);self.charged.lock().unwrap().remove(&event.entity);self.heals.lock().unwrap().remove(&event.entity);self.actions.leave(event.entity);}}
 pub fn incoming(&self,event:&LivingIncomingDamageEvent<'_>)->Flow{
  if event.kind!=KIND{return Flow::Continue;}
  let id=event.entity as u32;
  if explosion(event.source.damage_type){
   if !self.known.lock().unwrap().contains_key(&(event.source.causing as u32)){
    let amount=event.container.new_damage()*0.5;
    if amount.is_finite()&&amount>0.{*self.heals.lock().unwrap().entry(id).or_default()+=amount;}
   }
   return Flow::Cancel;
  }
  if self.charged.lock().unwrap().contains(&id)&&matches!(event.source.damage_type,"minecraft:in_fire"|"minecraft:on_fire"|"minecraft:lava"|"minecraft:hot_floor"){return Flow::Cancel;}
  self.actions.incoming(event);Flow::Continue
 }
 pub fn damaged(&self,event:&LivingDamagePostEvent<'_>){if event.kind==KIND{self.actions.damaged(event);}if event.source.damage_type=="minecraft:mob_attack"&&event.source.causing>0&&self.known.lock().unwrap().contains_key(&(event.source.causing as u32)){self.hits.lock().unwrap().push((event.source.causing as u32,event.entity as u32));}}
 pub fn lightning(&self,host:&mut dyn ServerHost,event:&EntityStruckByLightningEvent)->Flow{
  let id=event.entity.id();if !self.known.lock().unwrap().contains_key(&id){return Flow::Continue;}self.charged.lock().unwrap().insert(id);event.entity.add_tag(host,CHARGED);let _=event.entity.clear_fire(host);crate::creeper_visual::broadcast(host,event.entity,true,0,0);Flow::Cancel
 }
 pub fn tracking(&self,host:&mut dyn ServerHost,event:&PlayerStartTrackingEvent<'_>){if event.kind==KIND{if let Some(p)=host.player(event.player){crate::creeper_visual::send(host,p,event.entity,self.charged.lock().unwrap().contains(&event.entity),0,0);}}}
 pub fn prevent_vanilla(&self,event:&ExplosionStartEvent<'_>)->Flow{if event.explosion.damage_type!="mutantmonsters:mutant_creeper_blast"&&event.explosion.source.map(|id|self.known.lock().unwrap().contains_key(&id)).unwrap_or(false){Flow::Cancel}else{Flow::Continue}}
 pub fn tick(&self,host:&mut dyn ServerHost,event:&ServerTickEvent<'_>){
  if !matches!(event.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}
  let initial:Vec<_>=self.known.lock().unwrap().iter().filter(|(_,(_,init))|!*init).map(|(id,(e,_))|(*id,*e)).collect();
  for(id,e)in initial{
   if !matches!(host.entity_residency(e),EntityResidency::InPlace){continue;}
   let Some(m)=host.mob(e)else{continue;};self.actions.on_join(host,e);let Some(goals)=m.goals(host)else{continue;};
   let diagnostic=e.tags(host).unwrap_or_default().iter().any(|t|t=="mm_horizon_test_goals");
   if diagnostic{for g in &goals{e.add_tag(host,&format!("mm_goal_{}",g.id.replace(':',"_")));}}
   // The SDK calls exposed builtins by id. Always probe swell even if not exposed by listing.
   let mut removed=0;for g in &goals{if g.id.to_ascii_lowercase().contains("swell"){removed+=m.remove_goal(host,g.id).unwrap_or(0);}else if g.id=="avoid_entity"||g.id=="melee_attack"{let _=m.remove_goal(host,g.id);}}
   let ok=m.add_goal(host,1,&GoalSpec::MeleeAttack{speed:1.3,follow_unseen:true});
   if diagnostic{let remaining=m.goals(host).unwrap_or_default();if remaining.iter().any(|g|g.id.to_ascii_lowercase().contains("swell")){e.add_tag(host,"mm_swell_remaining");}e.add_tag(host,&format!("mm_swell_removed_{removed}"));e.add_tag(host,if ok{"mm_melee_added"}else{"mm_melee_failed"});}
   if ok{if let Some(v)=self.known.lock().unwrap().get_mut(&id){v.1=true;}}
  }
  let charged:Vec<_>=self.charged.lock().unwrap().iter().copied().collect();
  for &id in &charged{if let Some(e)=host.entity(id){if e.fire_ticks(host).unwrap_or(0)>0{let _=e.clear_fire(host);}}}
  let known:Vec<_>=self.known.lock().unwrap().values().filter(|(_,init)|*init).map(|(e,_)|*e).collect();
  self.actions.tick(host,&known,&charged);
  let heals=std::mem::take(&mut *self.heals.lock().unwrap());
  for(id,amount)in heals{if let Some(e)=host.entity(id){if e.is_alive(host)==Some(true){if let Some(l)=host.living(e){let _=l.heal(host,amount);}}}}
  let hits=std::mem::take(&mut *self.hits.lock().unwrap());
  for(a,t)in hits{if let(Some(e),Some(target))=(host.entity(a),host.entity(t)){let charged=self.charged.lock().unwrap().contains(&a);crate::creeper_visual::broadcast(host,e,charged,6,0);if let(Some(p),Some(q))=(e.position(host),target.position(host)){let[x,y,z]=[q[0]-p[0],q[1]-p[1],q[2]-p[2]];let d=x.hypot(y).hypot(z);if d>1e-6{let _=target.push(host,[x/d*0.5,y/d*0.05+0.15,z/d*0.5]);}}}}
 }
}






