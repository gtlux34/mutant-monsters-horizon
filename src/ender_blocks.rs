//! Four original hands, block frenzy, server-authoritative swept projectile carrier.
use mod_api::*;use std::{collections::HashMap,sync::Mutex};
const BOSS:&str=crate::enderman_bridge::KIND;pub const PROJ:&str="mutantmonsters:throwable_block";const PICK:&str="mm_horizon_test_ender_pickup";const THROW:&str="mm_horizon_test_ender_throw";const SLOT:&str="mm_ender_held_";const BLOCK:&str="mm_ender_projectile_block_";
#[derive(Clone)]struct Boss{e:EntityRef,held:[Option<String>;4],frenzy:u16,throw:Option<(u8,u8)>,rng:u64,init:bool}
#[derive(Clone)]struct Shot{e:EntityRef,owner:Option<u128>,name:String,v:[f64;3],age:u16,rng:u64,held:bool,golem_owned:bool}
#[derive(Default)]pub struct Blocks{bosses:Mutex<HashMap<u32,Boss>>,shots:Mutex<HashMap<u32,Shot>>}
fn random(r:&mut u64)->f64{crate::combat::attack_rand(r,1000)as f64/999.}
fn eligible(h:&dyn ServerHost,l:LevelRef,p:[i32;3])->Option<String>{let state=l.block_state(h,p)?;let meta=h.block_states();let speed=meta.destroy_speed(state)?;if speed<0.||speed>=50.||meta.has_block_entity(state)!=Some(false)||h.block_in_tag(state.block(),"minecraft:wither_immune")==Some(true){return None;}if (0..6).any(|i|l.block_face_sturdy(h,p,[BlockFace::Up,BlockFace::Down,BlockFace::North,BlockFace::South,BlockFace::East,BlockFace::West][i],SupportType::Full)!=Some(true)){return None;}h.block_state_string(state)}
fn grief(h:&dyn ServerHost,l:LevelRef)->bool{!matches!(l.game_rule(h,"minecraft:mob_griefing").ok().flatten(),Some(GameRuleValue::Bool(false)))}
fn choose(r:&mut u64,slots:&[Option<String>;4],empty:bool)->Option<u8>{let (first,second)=if empty{([0u8,1],[2u8,3])}else{([2u8,3],[0u8,1])};for arms in [first,second]{let a:Vec<_>=arms.into_iter().filter(|i|slots[*i as usize].is_none()==empty).collect();if !a.is_empty(){return Some(a[crate::combat::attack_rand(r,a.len()as u32)as usize]);}}None}
fn slot_tag(i:u8,n:&str)->String{format!("{SLOT}{i}_{n}")}
fn setup(h:&mut dyn ServerHost,e:EntityRef){if let Some(m)=h.mob(e){let _=m.set_ai_paused(h,true);let _=m.stop(h);let _=m.set_persistence_required(h);}let _=e.set_silent(h,true);let _=e.set_invulnerable(h,true);let _=e.set_no_gravity(h,true);let _=e.set_no_physics(h,true);}
pub(crate) fn segment(p:[f64;3],v:[f64;3],min:[f64;3],max:[f64;3])->Option<f64>{let(mut enter,mut exit)=(0f64,1f64);for i in 0..3{if v[i].abs()<1e-8{if p[i]<min[i]||p[i]>max[i]{return None;}}else{let a=(min[i]-p[i])/v[i];let b=(max[i]-p[i])/v[i];enter=enter.max(a.min(b));exit=exit.min(a.max(b));if enter>exit{return None;}}}Some(enter)}
// Golem ice and enderman/player blocks have deliberately different targets.
// Native Enderman has a blanket projectile-dodge implementation which the
// original mutant boss and clones do not. Keep the exact normal damage types
// elsewhere; use scoped aliases without the vanilla projectile tag for these
// two custom targets so the SDK reaches their own invulnerability/damage hooks.
fn shot_damage_type(golem_owned:bool,target_kind:Option<&str>,direct:bool)->&'static str{
 let custom=golem_owned&&matches!(target_kind,Some(BOSS|crate::ender_clones::KIND));
 match(custom,direct){
  (true,true)=>"mutantmonsters:snow_golem_ice_direct",
  (true,false)=>"mutantmonsters:snow_golem_ice_splash",
  (false,true)=>"minecraft:thrown",
  (false,false)=>"minecraft:mob_projectile",
 }
}
fn shot_target(h:&mut dyn ServerHost,t:EntityRef,projectile:EntityRef,owner:Option<EntityRef>,golem_owned:bool)->bool{
 if t==projectile||Some(t)==owner||matches!(t.kind(h).map(|k|k.id(h)).as_deref(),Some(PROJ|crate::ender_fragments::KIND)){return false;}
 if golem_owned{
  // Never silently fall back to the broader Enderman target filter if the
  // golem was unloaded or removed in the middle of a shot.
  owner.is_some_and(|g|h.living(t).is_some()&&crate::snow_golem::hostile(h,t,g))
 }else{crate::enderman_special::valid_target(h,t)}
}
impl Blocks{
 pub fn busy(&self,id:u32)->bool{self.bosses.lock().unwrap().get(&id).is_some_and(|b|b.throw.is_some())}
 pub fn hands_free(&self,id:u32)->bool{self.bosses.lock().unwrap().get(&id).is_none_or(|b|b.held.iter().all(Option::is_none))}
 pub fn available_arm(&self,id:u32,expanded:bool,r:&mut u64)->Option<u8>{let b=self.bosses.lock().unwrap();let n=if expanded{4}else{2};let a:Vec<_>=(0..n).filter(|i|b.get(&id).is_none_or(|b|b.held[*i as usize].is_none())).collect();if a.is_empty(){None}else{Some(a[crate::combat::attack_rand(r,a.len()as u32)as usize])}}
 pub fn join(&self,h:&mut dyn ServerHost,ev:&EntityJoinLevelEvent){if ev.kind==BOSS{if let Some(e)=h.entity(ev.entity){self.bosses.lock().unwrap().insert(e.id(),Boss{e,held:Default::default(),frenzy:0,throw:None,rng:e.id()as u64+17,init:false});}}else if ev.kind==PROJ{if let Some(e)=h.entity(ev.entity){setup(h,e);}}}
 pub fn leave(&self,ev:&EntityLeaveLevelEvent){if ev.kind==BOSS{self.bosses.lock().unwrap().remove(&ev.entity);}if ev.kind==PROJ{self.shots.lock().unwrap().remove(&ev.entity);}}
 pub fn tracking(&self,h:&mut dyn ServerHost,ev:&PlayerStartTrackingEvent){if let Some(p)=h.player(ev.player){if ev.kind==BOSS{if let Some(b)=self.bosses.lock().unwrap().get(&ev.entity).cloned(){for i in 0..4{if let Some(n)=b.held[i].as_ref(){crate::ender_block_visual::send(h,p,ev.entity,i as u8,n);}}if let Some((arm,t))=b.throw{crate::ender_block_visual::send_throw(h,p,ev.entity,arm,t);}}}else if ev.kind==PROJ{if let Some(s)=self.shots.lock().unwrap().get(&ev.entity).cloned(){crate::ender_block_visual::send(h,p,ev.entity,4,&s.name);}}}}
 pub fn stop_tracking(&self,h:&mut dyn ServerHost,ev:&PlayerStopTrackingEvent){if let Some(p)=h.player(ev.player){if ev.kind==BOSS{for i in 0..4{crate::ender_block_visual::send(h,p,ev.entity,i,"");}crate::ender_block_visual::send_throw(h,p,ev.entity,4,0);}else if ev.kind==PROJ{crate::ender_block_visual::send(h,p,ev.entity,4,"");}}}
 fn pickup(&self,h:&mut dyn ServerHost,b:&mut Boss,l:LevelRef,p:[i32;3])->bool{let Some(arm)=choose(&mut b.rng,&b.held,true)else{return false;};let Some(name)=eligible(h,l,p)else{return false;};if grief(h,l)&&!l.remove_block(h,p,false){return false;}b.e.add_tag(h,&slot_tag(arm,&name));b.held[arm as usize]=Some(name.clone());crate::ender_block_visual::broadcast(h,b.e,arm,&name);true}
 pub fn throw_block(&self,h:&mut dyn ServerHost,e:EntityRef,name:String,arm:u8,target:EntityRef,r:&mut u64)->bool{let(Some(l),Some(p),Some(q))=(e.level(h),e.position(h),target.position(h))else{return false;};let yaw=e.rotation(h).unwrap_or([0.,0.])[0].to_radians()as f64;let side=if arm%2==0{1.}else{-1.};let f=if arm<2{2.7}else{1.4};let s=if arm<2{2.2}else{2.};let p=[p[0]-yaw.sin()*f+side*yaw.cos()*s,p[1]+if arm<2{2.7}else{1.0},p[2]+yaw.cos()*f+side*yaw.sin()*s];let dx=q[0]-p[0];let dz=q[2]-p[2];let dy=q[1]+target.dimensions(h).unwrap_or([0.6,1.8])[1]*0.33-p[1]+dx.hypot(dz)*0.1;let d=dx.hypot(dy).hypot(dz).max(1e-5);let v=[dx/d*1.4,dy/d*1.4,dz/d*1.4];self.launch(h,l,e,name,p,v,r)}
 pub fn launch(&self,h:&mut dyn ServerHost,l:LevelRef,e:EntityRef,name:String,p:[f64;3],v:[f64;3],r:&mut u64)->bool{if !p.iter().chain(v.iter()).all(|x|x.is_finite())||h.block_state_id(&name).is_none(){return false;}let Some(projectile)=l.spawn_mob(h,PROJ,p,SpawnReason::MobSummoned)else{return false;};setup(h,projectile);projectile.add_tag(h,&format!("{BLOCK}{name}"));let shot=Shot{e:projectile,owner:e.known_uuid(h),name:name.clone(),v,age:0,rng:*r,held:false,golem_owned:e.kind(h).map(|k|k.id(h)).as_deref()==Some(crate::snow_golem::KIND)};self.shots.lock().unwrap().insert(projectile.id(),shot);crate::ender_block_visual::broadcast(h,projectile,4,&name);true}
 pub fn player_hold(&self,h:&mut dyn ServerHost,actor:EntityRef,p:PlayerRef,pos:[i32;3])->bool{let Some(l)=actor.level(h)else{return false;};if p.may_interact(h,pos)!=Some(true){return false;}let Some(name)=eligible(h,l,pos)else{return false;};let q=[pos[0]as f64+0.5,pos[1]as f64+0.5,pos[2]as f64+0.5];let Some(e)=l.spawn_mob(h,PROJ,q,SpawnReason::MobSummoned)else{return false;};setup(h,e);if !l.remove_block(h,pos,false){let _=e.discard(h);return false;}e.add_tag(h,&format!("{BLOCK}{name}"));self.shots.lock().unwrap().insert(e.id(),Shot{e,owner:Some(p.uuid()),name:name.clone(),v:[0.;3],age:0,rng:e.id()as u64+17,held:true,golem_owned:false});crate::ender_block_visual::broadcast(h,e,4,&name);true}
 pub fn player_interact(&self,side:HostSide,ev:&EntityInteractEvent)->Option<InteractionResult>{if ev.kind!=PROJ{return None;}let h=match side{HostSide::Client(_)=>return Some(InteractionResult::Success),HostSide::Server(h)=>h};let p=h.acting_player()?;let e=h.entity(ev.entity as u32)?;let l=e.level(h)?;let actor=l.entity_by_uuid(h,EntityUuid(p.uuid()))?;if actor.is_shift_key_down(h)==Some(true)||!crate::ender_hand::protected(h,actor){return None;}let mut shot=self.shots.lock().unwrap().get(&e.id()).cloned()?;if shot.golem_owned{return None;}if shot.held{if shot.owner!=Some(p.uuid()){return None;}let v=actor.view_vector(h)?;shot.v=[v[0]*1.4,v[1]*1.4,v[2]*1.4];shot.held=false;shot.age=0;if p.is_creative(h)!=Some(true){if let Some(l)=h.living(actor){let slot=if ev.hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand};let _=l.hurt_and_break(h,slot,1);}}}else{shot.owner=Some(p.uuid());shot.held=true;shot.age=0;shot.v=[0.;3];}self.shots.lock().unwrap().insert(e.id(),shot);Some(InteractionResult::SuccessServer)}
 fn impact(&self,h:&mut dyn ServerHost,s:&mut Shot,l:LevelRef,p:[f64;3],direct:Option<EntityRef>){
  let owner=s.owner.and_then(|u|l.entity_by_uuid(h,EntityUuid(u)));
  let ts=l.entities_in(h,[p[0]-2.5,p[1]-2.,p[2]-2.5],[p[0]+2.5,p[1]+2.,p[2]+2.5]).unwrap_or_default();
  for t in ts{
   if h.mob(t).is_none()||!shot_target(h,t,s.e,owner,s.golem_owned){continue;}
   if let Some(q)=t.position(h){if (p[0]-q[0]).powi(2)+(p[1]-q[1]).powi(2)+(p[2]-q[2]).powi(2)<=6.25{
    let dmg=4.+crate::combat::attack_rand(&mut s.rng,3)as f32;
    let kind=t.kind(h).map(|k|k.id(h));
    let ty=shot_damage_type(s.golem_owned,kind.as_deref(),false);
    let _=t.hurt(h,ty,dmg,Some(s.e),owner);
   }}
  }
  if let Some(t)=direct.filter(|t|!s.golem_owned||owner.is_some_and(|g|h.living(*t).is_some()&&crate::snow_golem::hostile(h,*t,g))){
   let kind=t.kind(h).map(|k|k.id(h));
   let ty=shot_damage_type(s.golem_owned,kind.as_deref(),true);
   let _=t.hurt(h,ty,4.,Some(s.e),owner);
  }
  if let(Some(state),Some(k))=(h.block_state_id(&s.name),crate::animation_sync::block_particle()){let _=l.send_particles(h,&ParticleOptions::simple(k),Some(state),p,[0.5,0.5,0.5],0.08,40);}
  let _=s.e.play_sound(h,"minecraft:block.stone.break",1.,1.);let _=s.e.discard(h);
 }
 pub fn tick(&self,h:&mut dyn ServerHost,ev:&ServerTickEvent,special:&crate::enderman_special::Specials,melee:&crate::enderman_melee::Melee,clones:&crate::ender_clones::Clones){if !matches!(ev.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}let bs:Vec<_>=self.bosses.lock().unwrap().values().cloned().collect();for mut b in bs{let e=b.e;if !matches!(h.entity_residency(e),EntityResidency::InPlace)||e.is_alive(h)!=Some(true){continue;}let(Some(l),Some(p),Some(m))=(e.level(h),e.position(h),h.mob(e))else{continue;};let tags=e.tags(h).unwrap_or_default();if !b.init{for i in 0..4{let prefix=format!("{SLOT}{i}_");if let Some(n)=tags.iter().find_map(|t|t.strip_prefix(&prefix)){if h.block_state_id(n).is_some(){b.held[i]=Some(n.to_owned());crate::ender_block_visual::broadcast(h,e,i as u8,n);}}}b.init=true;}
 if tags.iter().any(|t|t==crate::ender_death::DYING){for i in 0..4{if let Some(n)=b.held[i].take(){if let Some(state)=h.block_state_id(&n){if let Some(k)=h.block_item(state.block()){if let Some(s)=ItemStack::new(k,1){let _=l.spawn_item(h,p[0],p[1]+1.,p[2],s,10);}}}e.remove_tag(h,&slot_tag(i as u8,&n));crate::ender_block_visual::broadcast(h,e,i as u8,"");}}b.throw=None;self.bosses.lock().unwrap().insert(e.id(),b);continue;}
 if let Some((arm,t))=b.throw{if t>=13{b.throw=None;crate::ender_block_visual::broadcast_throw(h,e,4,0);}else{b.throw=Some((arm,t+1));}self.bosses.lock().unwrap().insert(e.id(),b);continue;}
 if special.busy(e.id())||melee.busy(e.id())||clones.busy(e.id()){self.bosses.lock().unwrap().insert(e.id(),b);continue;}let forced_pick=tags.iter().any(|s|s==PICK);let forced_throw=tags.iter().any(|s|s==THROW);let target=m.target(h).map(|t|t.entity()).or_else(||if forced_throw{l.entities_in(h,[p[0]-24.,p[1]-5.,p[2]-24.],[p[0]+24.,p[1]+8.,p[2]+24.]).unwrap_or_default().into_iter().find(|t|t.tags(h).unwrap_or_default().iter().any(|s|s=="endo_throw_target"))}else{None});
 if forced_pick{e.remove_tag(h,PICK);for dx in -2..=2{let mut ok=false;for dz in -2..=2{if self.pickup(h,&mut b,l,[p[0].floor()as i32+dx,p[1].floor()as i32,p[2].floor()as i32+dz]){ok=true;break;}}if ok{break;}}}else if m.ai_paused(h)!=Some(true)&&target.is_some(){b.frenzy=b.frenzy.saturating_sub(1);if b.frenzy==0&&crate::combat::attack_rand(&mut b.rng,600)==0{b.frenzy=200+crate::combat::attack_rand(&mut b.rng,80)as u16;}if b.frenzy>0&&crate::combat::attack_rand(&mut b.rng,8)==0{let q=[(p[0]+random(&mut b.rng)*5.-2.5).floor()as i32,(p[1]+random(&mut b.rng)*3.-0.5).floor()as i32,(p[2]+random(&mut b.rng)*5.-2.5).floor()as i32];self.pickup(h,&mut b,l,q);}}
 if forced_throw{e.remove_tag(h,THROW);}if let Some(t)=target{if forced_throw||m.ai_paused(h)!=Some(true)&&crate::combat::attack_rand(&mut b.rng,28)==0&&h.living(e).and_then(|a|a.has_line_of_sight(h,t))==Some(true){if let Some(arm)=choose(&mut b.rng,&b.held,false){if let Some(n)=b.held[arm as usize].clone(){if self.throw_block(h,e,n.clone(),arm,t,&mut b.rng){b.held[arm as usize]=None;e.remove_tag(h,&slot_tag(arm,&n));crate::ender_block_visual::broadcast(h,e,arm,"");b.throw=Some((arm,0));crate::ender_block_visual::broadcast_throw(h,e,arm,0);}}}}}
 self.bosses.lock().unwrap().insert(e.id(),b);}
 let shots:Vec<_>=self.shots.lock().unwrap().values().cloned().collect();for mut s in shots{let e=s.e;if !matches!(h.entity_residency(e),EntityResidency::InPlace){self.shots.lock().unwrap().remove(&e.id());continue;}let(Some(l),Some(p))=(e.level(h),e.position(h))else{continue;};if s.held{if let Some(a)=s.owner.and_then(|u|l.entity_by_uuid(h,EntityUuid(u))){if crate::ender_hand::protected(h,a)&&a.is_alive(h)==Some(true){if let(Some(q),Some(v))=(a.eye_position(h),a.view_vector(h)){let aim=[q[0]+v[0]*1.6,q[1]+v[1]*1.6-0.3,q[2]+v[2]*1.6];let next=[p[0]+(aim[0]-p[0])*0.45,p[1]+(aim[1]-p[1])*0.45,p[2]+(aim[2]-p[2])*0.45];let _=e.teleport_to(h,next,None);self.shots.lock().unwrap().insert(e.id(),s);continue;}}}s.held=false;s.age=0;s.v=[0.;3];}let next=[p[0]+s.v[0],p[1]+s.v[1],p[2]+s.v[2]];let block=l.clip(h,p,next,ClipBlock::Collider,ClipFluid::None).filter(|hit|!hit.miss);let mut hit=block.map(|b|((b.location[0]-p[0]).hypot(b.location[1]-p[1]).hypot(b.location[2]-p[2])/s.v[0].hypot(s.v[1]).hypot(s.v[2]).max(1e-6),None));let owner=s.owner.and_then(|u|l.entity_by_uuid(h,EntityUuid(u)));let ts=l.entities_in(h,[p[0].min(next[0])-1.,p[1].min(next[1])-1.,p[2].min(next[2])-1.],[p[0].max(next[0])+1.,p[1].max(next[1])+1.,p[2].max(next[2])+1.]).unwrap_or_default();for t in ts{if !shot_target(h,t,e,owner,s.golem_owned){continue;}let Some(q)=t.position(h)else{continue;};let d=t.dimensions(h).unwrap_or([0.6,1.8]);let r=d[0]/2.+0.25;if let Some(x)=segment(p,s.v,[q[0]-r,q[1]-0.25,q[2]-r],[q[0]+r,q[1]+d[1]+0.25,q[2]+r]){if hit.is_none_or(|(y,_)|x<y){hit=Some((x,Some(t)));}}}if let Some((t,direct))=hit{let q=[p[0]+s.v[0]*t,p[1]+s.v[1]*t,p[2]+s.v[2]*t];self.shots.lock().unwrap().remove(&e.id());self.impact(h,&mut s,l,q,direct);continue;}if s.age>=100||!l.is_loaded(h,[next[0].floor()as i32,next[1].floor()as i32,next[2].floor()as i32]){self.shots.lock().unwrap().remove(&e.id());let _=e.discard(h);continue;}let _=e.teleport_to(h,next,None);s.v[0]*=0.99;s.v[1]=s.v[1]*0.99-if s.golem_owned{0.06}else{0.04};s.v[2]*=0.99;s.age+=1;self.shots.lock().unwrap().insert(e.id(),s);}
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn swept_collision(){assert_eq!(segment([0.,0.,0.],[2.,0.,0.],[1.,-1.,-1.],[2.,1.,1.]),Some(0.5));assert!(segment([0.,3.,0.],[2.,0.,0.],[1.,-1.,-1.],[2.,1.,1.]).is_none());}}





#[cfg(test)]mod ice_damage_tests{use super::*;
 #[test]fn aliases_only_for_golem_owned_shots_against_custom_enderman_carriers(){
  for kind in [None,Some("minecraft:enderman"),Some("minecraft:zombie"),Some("minecraft:player"),Some(BOSS),Some(crate::ender_clones::KIND)]{
   assert_eq!(shot_damage_type(false,kind,true),"minecraft:thrown");
   assert_eq!(shot_damage_type(false,kind,false),"minecraft:mob_projectile");
   let custom=matches!(kind,Some(BOSS|crate::ender_clones::KIND));
   assert_eq!(shot_damage_type(true,kind,true),if custom{"mutantmonsters:snow_golem_ice_direct"}else{"minecraft:thrown"});
   assert_eq!(shot_damage_type(true,kind,false),if custom{"mutantmonsters:snow_golem_ice_splash"}else{"minecraft:mob_projectile"});
  }
 }
}
