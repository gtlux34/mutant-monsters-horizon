//! Port of the original ten-tick melee sweep (AGPL-3.0; see NOTICE).
use mod_api::*;
use std::{collections::{HashMap,HashSet},sync::{Arc,Mutex,OnceLock}};
const KIND:&str=crate::enderman_bridge::KIND;
const CHANNEL:&str="mutantmonsters:enderman_melee_phase";
const FORCE:[&str;2]=["mm_horizon_test_enderman_melee","mm_horizon_test_enderman_lower_melee"];
static VIS:OnceLock<Mutex<HashMap<u32,(u8,u8)>>>=OnceLock::new();
fn vis()->&'static Mutex<HashMap<u32,(u8,u8)>>{VIS.get_or_init(Default::default)}
struct Handler;
impl IPayloadHandler for Handler{fn handle(&self,p:PayloadBytes,_:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{if p.0.len()!=6||p.0[4]>4||p.0[5]>10{return Err(PayloadHandleError::Failed("Bad enderman melee pose".into()));}let id=u32::from_be_bytes(p.0[0..4].try_into().unwrap());let mut v=vis().lock().unwrap();if p.0[4]==0{v.remove(&id);}else{v.insert(id,(p.0[4],p.0[5]));}Ok(())}}
pub fn register(r:&mut dyn Registrar){r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(CHANNEL.into()),Some(Arc::new(Handler)));}
pub fn send(h:&mut dyn ServerHost,p:PlayerRef,id:u32,arm:u8,t:u8){let mut b=id.to_be_bytes().to_vec();b.extend([arm,t]);let _=p.send_payload(h,&PayloadId(CHANNEL.into()),PayloadBytes(b));}
fn broadcast(h:&mut dyn ServerHost,e:EntityRef,arm:u8,t:u8){if let Some(ps)=e.trackers(h){for p in ps{send(h,p,e.id(),arm,t);}}}
pub fn read(id:u32,partial:f32)->Option<(u8,f32)>{vis().lock().unwrap().get(&id).map(|(a,t)|(*a-1,*t as f32+partial))}
pub fn client_tick(h:&dyn ClientHost){if !h.is_paused(){vis().lock().unwrap().retain(|_,(_,t)|{*t+=1;*t<10});}}
pub fn clear(){vis().lock().unwrap().clear();}
#[derive(Clone,Copy)]struct Attack{e:EntityRef,arm:u8,t:u8,rng:u64}
#[derive(Default)]pub struct Melee{known:Mutex<HashMap<u32,EntityRef>>,attacks:Mutex<HashMap<u32,Attack>>,applying:Mutex<HashSet<u32>>}
fn angle_ok(distance:f64,dx:f64,dz:f64,yaw:f64)->bool{let horiz=dx.hypot(dz);if distance>4.||distance<1e-6||horiz<1e-6{return false;}let dot=(-yaw.sin()*dx+yaw.cos()*dz)/horiz;dot.clamp(-1.,1.).acos().to_degrees()<3.+(1.-distance/4.)*40.}
impl Melee{ pub fn busy(&self,id:u32)->bool{self.attacks.lock().unwrap().contains_key(&id)}
 pub fn join(&self,h:&mut dyn ServerHost,ev:&EntityJoinLevelEvent<'_>){if ev.kind==KIND{if let Some(e)=h.entity(ev.entity){self.known.lock().unwrap().insert(e.id(),e);}}}
 pub fn leave(&self,ev:&EntityLeaveLevelEvent<'_>){if ev.kind==KIND{self.known.lock().unwrap().remove(&ev.entity);self.attacks.lock().unwrap().remove(&ev.entity);}}
 pub fn tracking(&self,h:&mut dyn ServerHost,ev:&PlayerStartTrackingEvent<'_>){if let Some(a)=self.attacks.lock().unwrap().get(&ev.entity).copied(){if let Some(p)=h.player(ev.player){send(h,p,ev.entity,a.arm+1,a.t);}}}
 pub fn incoming(&self,ev:&LivingIncomingDamageEvent<'_>,blocks:&crate::ender_blocks::Blocks,arms:&crate::enderman_bridge::EndermanBridge)->Flow{if ev.source.causing<=0{return Flow::Continue;}let id=ev.source.causing as u32;let Some(e)=self.known.lock().unwrap().get(&id).copied()else{return Flow::Continue;};if ev.kind==KIND||ev.kind=="mutantmonsters:endersoul_clone"{return Flow::Cancel;}if self.applying.lock().unwrap().contains(&id)||ev.source.damage_type!="minecraft:mob_attack"{return Flow::Continue;}let mut rng=(id as u64)<<32|ev.entity as u64;let Some(arm)=blocks.available_arm(id,arms.expanded(id),&mut rng)else{return Flow::Cancel;};self.attacks.lock().unwrap().entry(id).or_insert(Attack{e,arm,t:0,rng});Flow::Cancel}
 pub fn tick(&self,h:&mut dyn ServerHost,ev:&ServerTickEvent<'_>){if !matches!(ev.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}let known:Vec<_>=self.known.lock().unwrap().values().copied().collect();for e in known{if !matches!(h.entity_residency(e),EntityResidency::InPlace)||e.is_alive(h)!=Some(true){continue;}let tags=e.tags(h).unwrap_or_default();if tags.iter().any(|t|t==crate::ender_death::DYING){self.attacks.lock().unwrap().remove(&e.id());continue;}for (i,tag) in FORCE.iter().enumerate(){if tags.iter().any(|t|t==tag){e.remove_tag(h,tag);self.attacks.lock().unwrap().entry(e.id()).or_insert(Attack{e,arm:(i*2)as u8,t:0,rng:e.id()as u64+11});}}}
 let attacks:Vec<_>=self.attacks.lock().unwrap().values().copied().collect();for mut a in attacks{let e=a.e;let id=e.id();if !matches!(h.entity_residency(e),EntityResidency::InPlace)||e.is_alive(h)!=Some(true){self.attacks.lock().unwrap().remove(&id);continue;}let(Some(level),Some(p))=(e.level(h),e.position(h))else{continue;};if a.t==0{broadcast(h,e,a.arm+1,0);}if a.t==3{let yaw=e.rotation(h).unwrap_or([0.,0.])[0].to_radians()as f64;let targets=level.entities_in(h,[p[0]-4.,p[1]-4.,p[2]-4.],[p[0]+4.,p[1]+8.,p[2]+4.]).unwrap_or_default();self.applying.lock().unwrap().insert(id);for t in targets{if t==e||h.living(t).is_none(){continue;}let k=t.kind(h).map(|k|k.id(h)).unwrap_or_default();if k==KIND||k=="mutantmonsters:endersoul_clone"{continue;}let Some(q)=t.position(h)else{continue;};let dx=q[0]-p[0];let dz=q[2]-p[2];let dy=q[1]-p[1];let d=(dx*dx+dy*dy+dz*dz).sqrt();if q[1]+(t.dimensions(h).unwrap_or([0.6,1.8])[1]as f64)<p[1]||!angle_ok(d,dx,dz,yaw){continue;}let power=0.4+crate::combat::attack_rand(&mut a.rng,1000)as f64/999.*0.2+if a.arm<2{0.2}else{0.};let _=t.hurt(h,"minecraft:mob_attack",if a.arm<2{10.}else{8.},Some(e),Some(e));let _=crate::slam_bridge::motion(h,t,[dx/d*power,power*0.6,dz/d*power]);}self.applying.lock().unwrap().remove(&id);let _=e.play_sound(h,"minecraft:entity.player.attack.strong",1.,1.);}
 a.t+=1;if a.t>=10{broadcast(h,e,0,0);self.attacks.lock().unwrap().remove(&id);}else{if a.t==5{broadcast(h,e,a.arm+1,a.t);}self.attacks.lock().unwrap().insert(id,a);}}
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn original_sweep_range(){assert!(angle_ok(2.,0.,2.,0.));assert!(!angle_ok(2.,2.,0.,0.));assert!(!angle_ok(4.1,0.,4.1,0.));assert!(!angle_ok(0.,0.,0.,0.));}}




