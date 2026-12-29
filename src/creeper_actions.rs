//! Mutant Creeper jump and charge actions, adapted from upstream AGPL MutantCreeper.java.
//! Active-only ticks, bounded timer and no vanilla self-destruct; natural spawn remains disabled.
use mod_api::*;
use std::{collections::HashMap,sync::Mutex};
use crate::combat::attack_rand;
const BLAST:&str="mutantmonsters:mutant_creeper_blast";
const JUMP:&str="mm_horizon_creeper_jump";const CHARGE:&str="mm_horizon_creeper_charge";const OLD_PAUSE:&str="mm_horizon_creeper_old_pause";
const FORCE_JUMP:&str="mm_horizon_test_creeper_jump";const FORCE_CHARGE:&str="mm_horizon_test_creeper_charge";const FORCE_MINIONS:&str="mm_horizon_test_creeper_minions";const BASIC:&str="mm_horizon_test_basic";
#[derive(Clone,Copy)]enum Kind{Jump,Charge{hits:u8,lightning:bool}}
#[derive(Clone,Copy)]struct Action{entity:EntityRef,target:Option<EntityRef>,kind:Kind,ticks:u16,old_pause:bool,rng:u64}
#[derive(Default)]pub struct CreeperActions{active:Mutex<HashMap<u32,Action>>,thorns:Mutex<Vec<(u32,u32)>>}
fn dist(a:[f64;3],b:[f64;3])->f64{(a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)}
impl CreeperActions{
 pub fn leave(&self,id:u32){self.active.lock().unwrap().remove(&id);}
 pub fn on_join(&self,host:&mut dyn ServerHost,e:EntityRef){let tags=e.tags(host).unwrap_or_default();if tags.iter().any(|t|t==JUMP||t==CHARGE){if let Some(m)=host.mob(e){let _=m.set_ai_paused(host,tags.iter().any(|t|t==OLD_PAUSE));}e.remove_tag(host,JUMP);e.remove_tag(host,CHARGE);e.remove_tag(host,OLD_PAUSE);}}
 pub fn incoming(&self,event:&LivingIncomingDamageEvent<'_>){let id=event.entity as u32;if event.source.direct>0&&event.source.damage_type!="minecraft:thorns"&&matches!(self.active.lock().unwrap().get(&id).map(|a|a.kind),Some(Kind::Charge{..})){self.thorns.lock().unwrap().push((id,event.source.direct as u32));}}
 pub fn damaged(&self,event:&LivingDamagePostEvent<'_>){if event.container.new_damage()>0.{if let Some(a)=self.active.lock().unwrap().get_mut(&(event.entity as u32)){if let Kind::Charge{hits,lightning}=a.kind{a.kind=Kind::Charge{hits:hits.saturating_sub(1),lightning};}}}}
 fn finish(host:&mut dyn ServerHost,a:Action){if let Some(m)=host.mob(a.entity){let _=m.set_ai_paused(host,a.old_pause);}a.entity.remove_tag(host,JUMP);a.entity.remove_tag(host,CHARGE);a.entity.remove_tag(host,OLD_PAUSE);}
 fn start(&self,host:&mut dyn ServerHost,e:EntityRef,target:Option<EntityRef>,kind:Kind,rng:u64)->bool{
  let Some(m)=host.mob(e)else{return false;};let old_pause=m.ai_paused(host).unwrap_or(false);let _=m.stop(host);
  let _=m.set_ai_paused(host,true);if old_pause{e.add_tag(host,OLD_PAUSE);}
  match kind{Kind::Jump=>{let (Some(p),Some(q))=(e.position(host),target.and_then(|t|t.position(host)))else{let _=m.set_ai_paused(host,old_pause);e.remove_tag(host,OLD_PAUSE);return false;};e.add_tag(host,JUMP);let _=e.set_velocity(host,[(q[0]-p[0])*0.2,1.4,(q[2]-p[2])*0.2]);let _=e.play_sound(host,"mutantmonsters:entity.mutant_creeper.primed",2.,1.);},Kind::Charge{..}=>{e.add_tag(host,CHARGE);}}
  self.active.lock().unwrap().insert(e.id(),Action{entity:e,target,kind,ticks:0,old_pause,rng});true
 }
 pub fn tick(&self,host:&mut dyn ServerHost,known:&[EntityRef],charged:&[u32]){
  let thorns=std::mem::take(&mut *self.thorns.lock().unwrap());for(a,t)in thorns{if let(Some(e),Some(v))=(host.entity(a),host.entity(t)){if host.living(v).is_some()&&e!=v{let _=v.hurt(host,"minecraft:thorns",2.,Some(e),Some(e));}}}
  let active=std::mem::take(&mut *self.active.lock().unwrap());
  for(id,mut a)in active{
   let e=a.entity;if !matches!(host.entity_residency(e),EntityResidency::InPlace){continue;}if e.is_alive(host)!=Some(true){Self::finish(host,a);continue;}
   let(Some(p),Some(level))=(e.position(host),e.level(host))else{Self::finish(host,a);continue;};
   match a.kind{
    Kind::Jump=>{
     if a.ticks>=2&&(e.on_ground(host)==Some(true)||e.is_in_water(host)==Some(true)||e.is_in_lava(host)==Some(true)){
      let radius=if charged.contains(&id){6.}else{4.};let settings=ExplosionSettings{damage_type:Some(BLAST.into()),..Default::default()};let blast=level.explode(host,Some(e),p,radius,false,ExplosionInteraction::Mob,settings);if e.tags(host).unwrap_or_default().iter().any(|t|t=="mm_horizon_test_jump_check")&&blast.is_ok(){e.add_tag(host,"mm_horizon_jump_exploded");}Self::finish(host,a);continue;
     }else if a.ticks>=120{Self::finish(host,a);continue;}
    },Kind::Charge{hits,lightning}=>{
     let close=a.target.and_then(|t|t.position(host)).map(|q|dist(p,q)<25.).unwrap_or(false);
     if hits==0||(lightning&&close)||a.ticks>=100{
      if lightning&&close&&level.can_see_sky(host,[p[0].floor() as i32,p[1].floor() as i32,p[2].floor() as i32])==Some(true){let _=level.strike_lightning(host,p,false);}
      else if a.ticks>=100{if let Some(l)=host.living(e){let _=l.heal(host,30.);}let _=e.broadcast_event(host,6);}
      Self::finish(host,a);continue;
     }
     if a.ticks%20==0{let pitch=0.7+attack_rand(&mut a.rng,1000)as f32/999.*0.6;let _=e.play_sound(host,"mutantmonsters:entity.mutant_creeper.charge",0.6,pitch);}
    }
   }
   a.ticks+=1;self.active.lock().unwrap().insert(id,a);
  }
  for &e in known{
   let id=e.id();if self.active.lock().unwrap().contains_key(&id)||!matches!(host.entity_residency(e),EntityResidency::InPlace)||e.is_alive(host)!=Some(true){continue;}
   let tags=e.tags(host).unwrap_or_default();if tags.iter().any(|t|t==crate::creeper_death::DYING){continue;}
   let force_minions=tags.iter().any(|t|t==FORCE_MINIONS);let force_jump=tags.iter().any(|t|t==FORCE_JUMP);let force_charge=tags.iter().any(|t|t==FORCE_CHARGE);if tags.iter().any(|t|t==BASIC)&&!force_jump&&!force_charge&&!force_minions{continue;}
   let (Some(m),Some(p),Some(level))=(host.mob(e),e.position(host),e.level(host))else{continue;};
   let target=m.target(host).map(|t|t.entity());let distance=target.and_then(|t|t.position(host)).map(|q|dist(p,q)).unwrap_or(f64::INFINITY);
   if !force_charge&&!force_jump&&!force_minions&&(m.ai_paused(host)==Some(true)||distance>1024.){continue;}
   let mut rng=(id as u64)<<32^(level.game_time(host).unwrap_or(0) as u64);
   if target.is_some()&&e.on_ground(host)==Some(true)&&distance<=1024.&&(force_jump||(!force_minions&&!force_charge&&attack_rand(&mut rng,10000)<90)){if self.start(host,e,target,Kind::Jump,rng){e.remove_tag(host,FORCE_JUMP);continue;}}
   if target.is_some()&&distance<=1024.&&(force_minions||(!force_charge&&!force_jump&&attack_rand(&mut rng,10000)<60)){
    if let (Some(t),Some(q),Some(l))=(target,target.and_then(|t|t.position(host)),host.living(e)){
     let count=(l.health(host).unwrap_or(120.)/l.max_health(host).unwrap_or(120.)*4.).ceil().clamp(1.,4.) as usize;
     let owner=e.known_uuid(host);for _ in 0..count{
      let mut random=||attack_rand(&mut rng,1000)as f64/999.;let at=[p[0]+random()-random(),p[1]+random()*0.5,p[2]+random()-random()];
      let motion=[(q[0]-p[0])*0.15+random()*0.05,(q[1]-p[1])*0.15+random()*0.05,(q[2]-p[2])*0.15+random()*0.05];
      if let Some(minion)=level.spawn_mob(host,crate::minion_bridge::KIND,at,SpawnReason::MobSummoned){
       if let Some(owner)=owner{minion.add_tag(host,&format!("{}{:032x}",crate::minion_bridge::OWNER,owner));}if charged.contains(&id){minion.add_tag(host,crate::minion_bridge::CHARGED);}if let(Some(mm),Some(target))=(host.mob(minion),host.living(t)){let _=mm.set_target(host,Some(target));}let _=minion.set_velocity(host,motion);
      }
     }
     e.remove_tag(host,FORCE_MINIONS);continue;
    }
   }
   let wounded=host.living(e).map(|l|l.max_health(host).unwrap_or(120.)-l.health(host).unwrap_or(120.)>=20.).unwrap_or(false);
   if force_charge||(wounded&&distance>=25.&&distance<=1024.&&attack_rand(&mut rng,10000)<70){
    let lightning=!force_charge&&!charged.contains(&id)&&attack_rand(&mut rng,if level.is_thundering(host)==Some(true){2}else{6})==0;
    let hits=3+attack_rand(&mut rng,3)as u8;
    if self.start(host,e,target,Kind::Charge{hits,lightning},rng){e.remove_tag(host,FORCE_CHARGE);}
   }
  }
 }
}



