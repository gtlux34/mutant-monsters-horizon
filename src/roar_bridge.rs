//! Original roar timing; uses only registered mutant handles and bounded ground/area queries.
use mod_api::*;
use std::{collections::HashMap,sync::{Mutex,atomic::{AtomicU64,Ordering}}};
use crate::{animation_sync,combat::attack_rand,roar,slam_bridge::{ACTIVE_TAG,PAUSED_TAG,eligible,get_dir,ground,motion}};
const ROAR_TAG:&str="mm_horizon_roar_active";
const FORCE_TAG:&str="mm_horizon_test_roar";
const DOWN:&str="mm_horizon_downed";
const DAMAGE:&str="mutantmonsters:piercing_mob_attack";
#[derive(Clone,Copy)]struct Roaring{e:EntityRef,target:Option<EntityRef>,tick:u16,previous_pause:bool,rng:u64}
#[derive(Clone,Copy)]struct Pending{e:EntityRef,pos:[i32;3],remaining:u16,rng:u64,target:Option<EntityRef>}
#[derive(Default)]pub struct RoarBridge{active:Mutex<HashMap<u32,Roaring>>,pending:Mutex<Vec<Pending>>,clock:AtomicU64}
impl RoarBridge{
 pub fn is_active(&self,id:u32)->bool{self.active.lock().unwrap().contains_key(&id)}
 pub fn tracking(&self,host:&mut dyn ServerHost,ev:&PlayerStartTrackingEvent<'_>){let t=self.active.lock().unwrap().get(&ev.entity).map(|a|roar::ROAR_TICKS.saturating_sub(a.tick)).unwrap_or(0);if let Some(p)=host.player(ev.player){animation_sync::send_roar_player(host,p,ev.entity,t);}}
 pub fn leave(&self,id:u32){self.active.lock().unwrap().remove(&id);self.pending.lock().unwrap().retain(|p|p.e.id()!=id);}
 fn finish(host:&mut dyn ServerHost,a:Roaring){let e=a.e;let tags=e.tags(host).unwrap_or_default();if !tags.iter().any(|s|s==DOWN){if let Some(m)=host.mob(e){let _=m.set_ai_paused(host,a.previous_pause);}}e.remove_tag(host,ROAR_TAG);e.remove_tag(host,ACTIVE_TAG);e.remove_tag(host,PAUSED_TAG);animation_sync::broadcast_roar(host,e,0);}
 pub fn tick(&self,host:&mut dyn ServerHost,known:&[EntityRef],slam_active:&[u32]){
  let clock=self.clock.fetch_add(1,Ordering::Relaxed);
  // Check only live mutant roster every third tick. Cooldown includes pending summons.
  if clock%3==0{
   for &e in known{
    if slam_active.contains(&e.id())||self.is_active(e.id())||self.pending.lock().unwrap().iter().any(|p|p.e==e){continue;}
    if !matches!(host.entity_residency(e),EntityResidency::InPlace)||e.is_alive(host)!=Some(true){continue;}
    let tags=e.tags(host).unwrap_or_default();if tags.iter().any(|t|t==DOWN||t==ACTIVE_TAG){continue;}
    let force=tags.iter().any(|s|s==FORCE_TAG);let Some(m)=host.mob(e)else{continue;};
    let target=m.target(host).map(|t|t.entity());let Some(pos)=e.position(host)else{continue;};
    let mut rng=clock.wrapping_mul(0x9e3779b97f4a7c15)^(e.id() as u64);
    if !force{
     if m.ai_paused(host)==Some(true)||e.on_ground(host)!=Some(true){continue;}
     let Some(tp)=target.and_then(|t|t.position(host))else{continue;};
     if (tp[0]-pos[0]).powi(2)+(tp[1]-pos[1]).powi(2)+(tp[2]-pos[2]).powi(2)<=16.||attack_rand(&mut rng,10000)>=35{continue;}
    }
    e.remove_tag(host,FORCE_TAG);let previous_pause=m.ai_paused(host).unwrap_or(false);
    if previous_pause{e.add_tag(host,PAUSED_TAG);}e.add_tag(host,ACTIVE_TAG);e.add_tag(host,ROAR_TAG);
    let _=m.stop(host);let _=m.set_ai_paused(host,true);let _=e.set_invulnerable_time(host,20);
    animation_sync::broadcast_roar(host,e,roar::ROAR_TICKS);
    self.active.lock().unwrap().insert(e.id(),Roaring{e,target,tick:0,previous_pause,rng});
   }
  }
  let entries=std::mem::take(&mut *self.active.lock().unwrap());
  for (id,mut a) in entries{
   let e=a.e;
   if !matches!(host.entity_residency(e),EntityResidency::InPlace){continue;}
   let tags=e.tags(host).unwrap_or_default();if tags.iter().any(|s|s==DOWN)||e.is_alive(host)!=Some(true){Self::finish(host,a);continue;}
   let(Some(pos),Some(level))=(e.position(host),e.level(host))else{Self::finish(host,a);continue;};
   if a.tick<75{if let Some(tp)=a.target.and_then(|t|t.position(host)){if let Some(dir)=get_dir(pos,tp){let _=e.set_rotation(host,(-dir[0]).atan2(dir[1]).to_degrees() as f32,0.);}}}
   if a.tick==roar::ROAR_DAMAGE_TICK{
    let pitch=0.7+attack_rand(&mut a.rng,1000) as f32/999.*0.2;let _=e.play_sound(host,"mutantmonsters:entity.mutant_zombie.roar",3.,pitch);
    let dims=e.dimensions(host).unwrap_or([1.8,3.2]);let r=dims[0]*0.5+12.;
    let min=[pos[0]-r,pos[1]-8.,pos[2]-r];let max=[pos[0]+r,pos[1]+dims[1]+8.,pos[2]+r];
    for target in level.entities_in(host,min,max).unwrap_or_default(){
     if !eligible(host,target,e){continue;}let Some(tp)=target.position(host)else{continue;};
     if (tp[0]-pos[0]).powi(2)+(tp[1]-pos[1]).powi(2)+(tp[2]-pos[2]).powi(2)>196.{continue;}
     if let Some(dir)=get_dir(pos,tp){let _=motion(host,target,[dir[0]*0.7,0.3,dir[1]*0.7]);}
     let damage=2.+attack_rand(&mut a.rng,2) as f32;let _=target.hurt(host,DAMAGE,damage,Some(e),Some(e));
    }
   }
   if roar::resurrection_tick(a.tick){
    let x=pos[0].floor() as i32+(1+attack_rand(&mut a.rng,8) as i32)*if attack_rand(&mut a.rng,2)==0{-1}else{1};
    let z=pos[2].floor() as i32+(1+attack_rand(&mut a.rng,8) as i32)*if attack_rand(&mut a.rng,2)==0{-1}else{1};
    if let Some(y)=ground(host,level,x,pos[1].floor() as i32,z){
     let day=level.day_time(host).unwrap_or(0).rem_euclid(24000)<12000;
     if !day||level.can_see_sky(host,[x,y+1,z])!=Some(true)||attack_rand(&mut a.rng,3)==0{
      let remaining=100+attack_rand(&mut a.rng,40) as u16;
      self.pending.lock().unwrap().push(Pending{e,pos:[x,y,z],remaining,rng:a.rng,target:a.target});
     }
    }
   }
   a.tick+=1;if a.tick>=roar::ROAR_TICKS{Self::finish(host,a);}else{if a.tick%20==0{animation_sync::broadcast_roar(host,e,roar::ROAR_TICKS-a.tick);}self.active.lock().unwrap().insert(id,a);}
  }
  let pending=std::mem::take(&mut *self.pending.lock().unwrap());
  for mut p in pending{
   if !matches!(host.entity_residency(p.e),EntityResidency::InPlace){continue;}
   let Some(level)=p.e.level(host)else{continue;};let[x,y,z]=p.pos;
   if level.block_face_sturdy(host,[x,y,z],BlockFace::Up,SupportType::Full)!=Some(true)||level.block_face_sturdy(host,[x,y+1,z],BlockFace::Up,SupportType::Full)!=Some(false){continue;}
   let particle=attack_rand(&mut p.rng,15)==0||p.remaining==1;
   if particle{if let (Some(state),Some(key))=(level.block_state(host,p.pos),animation_sync::block_particle()){let _=level.send_particles(host,&ParticleOptions::simple(key),Some(state),[x as f64+0.5,y as f64+1.1,z as f64+0.5],[0.4,0.1,0.4],0.07,20);}}
   p.remaining-=1;
   if p.remaining>0{self.pending.lock().unwrap().push(p);continue;}
   let day=level.day_time(host).unwrap_or(0).rem_euclid(24000)<12000;
   let kind=if day&&level.can_see_sky(host,[x,y+1,z])==Some(true){"minecraft:husk"}else if attack_rand(&mut p.rng,20)==0{"minecraft:zombie_villager"}else{"minecraft:zombie"};
   if let Some(e)=level.spawn_mob(host,kind,[x as f64+0.5,y as f64+1.,z as f64+0.5],SpawnReason::MobSummoned){
    e.add_tag(host,"mm_horizon_roar_minion");
    if let Some(l)=host.living(e){let max=l.max_health(host).unwrap_or(20.);let hp=max*(0.6+attack_rand(&mut p.rng,1000) as f32/999.*0.4);let _=l.set_health(host,hp);}
    if let Some(m)=host.mob(e){if let Some(t)=p.target.and_then(|t|host.living(t)){let _=m.set_target(host,Some(t));}}
   }
  }
 }
}


