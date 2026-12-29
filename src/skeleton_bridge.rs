//! Skeleton melee/constrict timing and original target knockback. Ranged attacks follow.
use mod_api::*;
use std::{collections::{HashMap,HashSet},sync::Mutex};
pub const KIND:&str="mutantmonsters:mutant_skeleton";
const FORCE:[&str;4]=["mm_horizon_test_skeleton_melee","mm_horizon_test_skeleton_constrict","mm_horizon_test_skeleton_shoot","mm_horizon_test_skeleton_multi"];const ACTIVE:&str="mm_horizon_skeleton_active";const PAUSED:&str="mm_horizon_skeleton_pause";
#[derive(Clone,Copy)]struct Attack{e:EntityRef,target:u32,kind:u8,tick:u8,old:bool,started:bool,rng:u64}
#[derive(Default)]pub struct SkeletonBridge{known:Mutex<HashMap<u32,EntityRef>>,active:Mutex<HashMap<u32,Attack>>,applying:Mutex<HashSet<u32>>,initialized:Mutex<HashSet<u32>>}
fn duration(k:u8)->u8{match k{1=>14,2=>20,3=>32,_=>30}}
impl SkeletonBridge{
 pub fn join(&self,h:&mut dyn ServerHost,ev:&EntityJoinLevelEvent<'_>){if ev.kind!=KIND{return;}if let Some(e)=h.entity(ev.entity){self.known.lock().unwrap().insert(e.id(),e);let tags=e.tags(h).unwrap_or_default();if tags.iter().any(|t|t==ACTIVE){if let Some(m)=h.mob(e){let _=m.set_ai_paused(h,tags.iter().any(|t|t==PAUSED));}e.remove_tag(h,ACTIVE);e.remove_tag(h,PAUSED);}}}
 pub fn leave(&self,ev:&EntityLeaveLevelEvent<'_>){if ev.kind==KIND{self.known.lock().unwrap().remove(&ev.entity);self.active.lock().unwrap().remove(&ev.entity);self.initialized.lock().unwrap().remove(&ev.entity);}}
 pub fn tracking(&self,h:&mut dyn ServerHost,ev:&PlayerStartTrackingEvent<'_>){if ev.kind==KIND{if let Some(a)=self.active.lock().unwrap().get(&ev.entity).copied(){if let Some(p)=h.player(ev.player){crate::skeleton_visual::send(h,p,ev.entity,a.kind,a.tick);}}}}
 pub fn incoming(&self,ev:&LivingIncomingDamageEvent<'_>)->Flow{if ev.source.causing<=0{return Flow::Continue;}let id=ev.source.causing as u32;let Some(e)=self.known.lock().unwrap().get(&id).copied()else{return Flow::Continue;};if ev.kind==KIND{return Flow::Cancel;}if self.applying.lock().unwrap().contains(&id)||ev.source.damage_type!="minecraft:mob_attack"{return Flow::Continue;}let mut rng=((id as u64)<<32)^ev.entity as u64;let k=if crate::combat::attack_rand(&mut rng,4)==0{2}else{1};self.active.lock().unwrap().entry(id).or_insert(Attack{e,target:ev.entity as u32,kind:k,tick:0,old:false,started:false,rng});Flow::Cancel}
 fn finish(h:&mut dyn ServerHost,a:Attack){if let Some(m)=h.mob(a.e){let _=m.set_ai_paused(h,a.old);}a.e.remove_tag(h,ACTIVE);a.e.remove_tag(h,PAUSED);crate::skeleton_visual::broadcast(h,a.e,0,0);}
 pub fn death(&self,h:&mut dyn ServerHost,ev:&LivingDeathEvent<'_>)->Flow{if ev.kind!=KIND{return Flow::Continue;}let Some(e)=h.entity(ev.entity)else{return Flow::Continue;};let(Some(p),Some(l))=(e.position(h),e.level(h))else{return Flow::Continue;};self.active.lock().unwrap().remove(&e.id());let dims=e.dimensions(h).unwrap_or([1.2,3.6]);let r=dims[0]/2.+3.;let entities=l.entities_in(h,[p[0]-r,p[1]-2.,p[2]-r],[p[0]+r,p[1]+dims[1]+2.,p[2]+r]).unwrap_or_default();for t in entities{if t==e||t.kind(h).map(|k|k.id(h)).as_deref()==Some(KIND)||h.living(t).is_none(){continue;}let _=t.hurt(h,"mutantmonsters:mutant_skeleton_shatter",7.,Some(e),Some(e));}crate::skeleton_parts::scatter(h,l,e,p);Flow::Continue}
 pub fn tick(&self,h:&mut dyn ServerHost,ev:&ServerTickEvent<'_>){if !matches!(ev.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}
  let entries:Vec<_>=self.known.lock().unwrap().values().copied().collect();for e in entries{if !matches!(h.entity_residency(e),EntityResidency::InPlace)||e.is_alive(h)!=Some(true){continue;}let(Some(m),Some(level),Some(p))=(h.mob(e),e.level(h),e.position(h))else{continue;};let tags=e.tags(h).unwrap_or_default();
    let time=level.game_time(h).unwrap_or(0);let day=level.day_time(h).unwrap_or(0).rem_euclid(24000);if time%100==0&&(13000..23000).contains(&day){let _=m.living().heal(h,2.);}
    if self.initialized.lock().unwrap().insert(e.id()){if let Some(goals)=m.goals(h){for g in goals{if g.id.to_ascii_lowercase().contains("bow")||g.id.to_ascii_lowercase().contains("ranged")||g.id=="melee_attack"{let _=m.remove_goal(h,g.id);}}}let _=m.add_goal(h,2,&GoalSpec::MeleeAttack{speed:1.1,follow_unseen:true});}
    if !self.active.lock().unwrap().contains_key(&e.id()){
     let forced=FORCE.iter().position(|tag|tags.iter().any(|s|s==tag)).map(|i|i as u8+1);
     let target=m.target(h).map(|t|t.entity());let target=target.or_else(||if forced.is_some(){level.entities_in(h,[p[0]-24.,p[1]-5.,p[2]-24.],[p[0]+24.,p[1]+6.,p[2]+24.]).unwrap_or_default().into_iter().find(|t|t.kind(h).map(|k|k.id(h)).as_deref()==Some("minecraft:villager"))}else{None});
     if let Some(t)=target{let tick=level.game_time(h).unwrap_or(0);let mut rng=(tick as u64).wrapping_mul(0x9e3779b97f4a7c15)^e.id()as u64;
      let k=forced.or_else(||{if m.ai_paused(h)==Some(true)||m.living().has_line_of_sight(h,t)!=Some(true){return None;}let q=t.position(h)?;let d=(p[0]-q[0]).powi(2)+(p[1]-q[1]).powi(2)+(p[2]-q[2]).powi(2);if e.on_ground(h)==Some(true)&&tick%3==0&&crate::combat::attack_rand(&mut rng,26)==0{Some(4)}else if d>4.&&crate::combat::attack_rand(&mut rng,12)==0{Some(3)}else{None}});
      if let Some(k)=k{if forced.is_some(){e.remove_tag(h,FORCE[k as usize-1]);}self.active.lock().unwrap().entry(e.id()).or_insert(Attack{e,target:t.id(),kind:k,tick:0,old:false,started:false,rng});}
     }
    }
  }
  let active=std::mem::take(&mut*self.active.lock().unwrap());
  for(id,mut a)in active{let e=a.e;if !matches!(h.entity_residency(e),EntityResidency::InPlace){continue;}if e.is_alive(h)!=Some(true){continue;}let(Some(m),Some(level),Some(p))=(h.mob(e),e.level(h),e.position(h))else{continue;};let target=h.entity(a.target);
   if !a.started{a.old=m.ai_paused(h).unwrap_or(false);let _=m.stop(h);let _=m.set_ai_paused(h,true);e.add_tag(h,ACTIVE);if a.old{e.add_tag(h,PAUSED);}a.started=true;crate::skeleton_visual::broadcast(h,e,a.kind,0);}
   if a.tick<6||a.kind>=3{if let Some(t)=target.and_then(|t|t.position(h)){let _=m.look_at(h,t);}}
   if a.kind==1&&a.tick==3{let yaw=e.rotation(h).unwrap_or([0.,0.])[0].to_radians()as f64;let dir=[-yaw.sin(),yaw.cos()];let targets=level.entities_in(h,[p[0]-4.,p[1]-4.,p[2]-4.],[p[0]+4.,p[1]+7.,p[2]+4.]).unwrap_or_default();self.applying.lock().unwrap().insert(id);
    for t in targets{if t==e||h.living(t).is_none()||t.kind(h).map(|k|k.id(h)).as_deref()==Some(KIND){continue;}let Some(q)=t.position(h)else{continue;};let x=q[0]-p[0];let z=q[2]-p[2];let d=(x*x+z*z+(q[1]-p[1]).powi(2)).sqrt();let horiz=x.hypot(z);if d<=3.&&horiz>1e-6&&(dir[0]*x+dir[1]*z)/horiz>0.5{let damage=3.+crate::combat::attack_rand(&mut a.rng,2)as f32;let _=t.hurt(h,"minecraft:mob_attack",damage,Some(e),Some(e));let power=1.8+crate::combat::attack_rand(&mut a.rng,5)as f64*0.15;let _=crate::slam_bridge::motion(h,t,[x/d*power,0.28,z/d*power]);}}
    self.applying.lock().unwrap().remove(&id);let _=e.play_sound(h,"minecraft:entity.player.attack.knockback",1.,1.);
   }
   if a.kind==2&&a.tick==6{if let Some(t)=target{self.applying.lock().unwrap().insert(id);let _=t.hurt(h,"minecraft:mob_attack",9.,Some(e),Some(e));self.applying.lock().unwrap().remove(&id);let mut next=||crate::combat::attack_rand(&mut a.rng,1000)as f64/999.;let x=(1.+next()*0.4)*if next()>0.5{1.}else{-1.};let y=0.4+next()*0.8;let z=(1.+next()*0.4)*if next()>0.5{1.}else{-1.};let _=crate::slam_bridge::motion(h,t,[x,y,z]);let _=e.play_sound(h,"minecraft:entity.generic.explode",0.5,1.);}}
   if a.kind>=3{
    if a.kind==3&&a.tick==5{let _=e.play_sound(h,"minecraft:item.crossbow.quick_charge_2",1.,1.);}
    if a.kind==4&&a.tick==10{let _=m.set_ai_paused(h,false);if let Some(q)=target.and_then(|t|t.position(h)){let x=q[0]-p[0];let z=q[2]-p[2];let d=x*x+z*z;let scale=0.06+crate::combat::attack_rand(&mut a.rng,1000)as f64/999.*0.03;let scale=if d<16.{-5.*scale}else{scale};let ok=e.set_velocity(h,[x*scale,1.1,z*scale]);if e.tags(h).unwrap_or_default().iter().any(|t|t=="skeleton_test"){e.add_tag(h,if ok{"mm_horizon_skeleton_jump_velocity_ok"}else{"mm_horizon_skeleton_jump_velocity_refused"});}}}
    if a.kind==4&&a.tick==15{let _=e.play_sound(h,"minecraft:item.crossbow.quick_charge_3",1.,1.);}
    if a.tick==20{let _=e.play_sound(h,"minecraft:item.crossbow.loading_end",1.,1.);}
    if let Some(t)=target{let count=if a.kind==3&&a.tick==26{1}else if a.kind==4&&(25..=27).contains(&a.tick){6}else{0};for _ in 0..count{let speed=if a.kind==3{2.4}else{2.-crate::combat::attack_rand(&mut a.rng,1000)as f64/999.*0.1};let spread=if a.kind==3{0.}else{3.};if crate::skeleton_arrow::shoot(h,e,t,speed,spread,a.kind==3,&mut a.rng)&&e.tags(h).unwrap_or_default().iter().any(|s|s=="skeleton_test"){e.add_tag(h,"mm_horizon_arrow_spawn_ok");}}if count>0{let _=e.play_sound(h,"minecraft:item.crossbow.shoot",1.,1.);}}
   }
   a.tick+=1;if a.tick>=duration(a.kind){Self::finish(h,a);}else{if a.tick%5==0{crate::skeleton_visual::broadcast(h,e,a.kind,a.tick);}self.active.lock().unwrap().insert(id,a);}
  }
 }
}








