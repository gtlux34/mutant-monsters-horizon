//! Throw action uses the original launch, pursuit leap, contact hit and landing recovery.
use mod_api::*;
use std::{collections::HashMap,sync::Mutex};
use crate::{animation_sync::{self,ThrowPhase},throw_attack,slam_bridge::{ACTIVE_TAG,PAUSED_TAG,get_dir,eligible,motion}};
const THROW_TAG:&str="mm_horizon_throw_active";const DOWN:&str="mm_horizon_downed";
const DAMAGE:&str="mutantmonsters:mutant_zombie_throw";
#[derive(Clone,Copy)]struct Throw{e:EntityRef,target:EntityRef,phase:ThrowPhase,previous_pause:bool}
#[derive(Default)]pub struct ThrowBridge{active:Mutex<HashMap<u32,Throw>>}
impl ThrowBridge{
 pub fn immune_to(&self,mutant:u32,target:u32)->bool{self.active.lock().unwrap().get(&mutant).map(|a|a.target.id()==target).unwrap_or(false)}
 pub fn active(&self,id:u32)->bool{self.active.lock().unwrap().contains_key(&id)}
 pub fn start(&self,host:&mut dyn ServerHost,e:EntityRef,target:EntityRef)->bool{
  if !eligible(host,target,e){return false;}let(Some(p),Some(tp),Some(m))=(e.position(host),target.position(host),host.mob(e))else{return false;};
  let Some(dir)=get_dir(p,tp)else{return false;};let previous_pause=m.ai_paused(host).unwrap_or(false);
  if previous_pause{e.add_tag(host,PAUSED_TAG);}e.add_tag(host,ACTIVE_TAG);e.add_tag(host,THROW_TAG);
  let _=m.stop(host);let _=m.set_ai_paused(host,true);let _=target.stop_riding(host);let _=motion(host,target,[dir[0]*0.8,1.6,dir[1]*0.8]);
  let phase=ThrowPhase{tick:0,hit:None,finish:None};self.active.lock().unwrap().insert(e.id(),Throw{e,target,phase,previous_pause});animation_sync::broadcast_throw(host,e,Some(phase));true
 }
 pub fn tracking(&self,host:&mut dyn ServerHost,event:&PlayerStartTrackingEvent<'_>){let phase=self.active.lock().unwrap().get(&event.entity).map(|a|a.phase);if let Some(p)=host.player(event.player){animation_sync::send_throw_player(host,p,event.entity,phase);}}
 pub fn leave(&self,id:u32){self.active.lock().unwrap().remove(&id);}
 fn finish(host:&mut dyn ServerHost,a:Throw){let e=a.e;let tags=e.tags(host).unwrap_or_default();if !tags.iter().any(|s|s==DOWN){if let Some(m)=host.mob(e){let _=m.set_ai_paused(host,a.previous_pause);}}e.remove_tag(host,THROW_TAG);e.remove_tag(host,ACTIVE_TAG);e.remove_tag(host,PAUSED_TAG);animation_sync::broadcast_throw(host,e,None);}
 pub fn tick(&self,host:&mut dyn ServerHost){
  let attacks=std::mem::take(&mut *self.active.lock().unwrap());
  for(id,mut a)in attacks{
   let e=a.e;let target=a.target;
   if !matches!(host.entity_residency(e),EntityResidency::InPlace){continue;}
   let tags=e.tags(host).unwrap_or_default();if tags.iter().any(|s|s==DOWN)||e.is_alive(host)!=Some(true)||target.is_alive(host)!=Some(true)||!eligible(host,target,e)||e.level(host)!=target.level(host){Self::finish(host,a);continue;}
   let(Some(pos),Some(tp))=(e.position(host),target.position(host))else{Self::finish(host,a);continue;};
   if let Some(dir)=get_dir(pos,tp){let _=e.set_rotation(host,(-dir[0]).atan2(dir[1]).to_degrees() as f32,0.);}
   let t=a.phase.tick;
   if t==throw_attack::LEAP_TICK{if let Some(v)=throw_attack::leap_velocity(pos,tp){let _=e.set_velocity(host,v);}}
   let mut sync=t%10==0;
   if t>throw_attack::LEAP_TICK{
    let dx=tp[0]-pos[0];let dy=tp[1]-pos[1];let dz=tp[2]-pos[2];let w=e.dimensions(host).unwrap_or([1.8,3.2])[0]*2.;
    if a.phase.hit.is_none()&&dx*dx+dy*dy+dz*dz<w*w{
     a.phase.hit=Some(t);sync=true;
     let damage=host.living(e).and_then(|l|l.attribute_value(host,"minecraft:attack_damage")).unwrap_or(12.) as f32;
     let _=target.hurt(host,DAMAGE,damage,Some(e),Some(e));
     if let Some(dir)=get_dir(pos,tp){let _=motion(host,target,[dir[0]*0.6,-1.2,dir[1]*0.6]);}
     let _=target.set_invulnerable_time(host,10);let _=e.play_sound(host,"mutantmonsters:entity.mutant_zombie.grunt",0.3,1.);
    }
    if a.phase.finish.is_none()&&(e.on_ground(host)==Some(true)||e.is_in_water(host)==Some(true)||e.is_in_lava(host)==Some(true)){a.phase.finish=Some(t);sync=true;}
   }
   if t>=throw_attack::MAX_TICKS||a.phase.finish.map(|f|t-f>=throw_attack::FINISH_TICKS).unwrap_or(false){Self::finish(host,a);continue;}
   if sync{animation_sync::broadcast_throw(host,e,Some(a.phase));}a.phase.tick+=1;self.active.lock().unwrap().insert(id,a);
  }
 }
}


