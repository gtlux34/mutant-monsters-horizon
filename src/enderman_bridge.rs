//! Server authoritative lower-arm emergence; original armScale transitions over 10 ticks.
use mod_api::*;use std::{collections::HashMap,sync::{Arc,Mutex,OnceLock}};
pub const KIND:&str="mutantmonsters:mutant_enderman";const CHANNEL:&str="mutantmonsters:mutant_enderman_arms";
static ARMS:OnceLock<Mutex<HashMap<u32,u8>>>=OnceLock::new();fn map()->&'static Mutex<HashMap<u32,u8>>{ARMS.get_or_init(||Mutex::new(HashMap::new()))}
struct Handler;
impl IPayloadHandler for Handler{fn handle(&self,p:PayloadBytes,_:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{if p.0.len()!=5||p.0[4]>10{return Err(PayloadHandleError::Failed("Invalid enderman arm phase".into()));}let id=u32::from_be_bytes(p.0[0..4].try_into().unwrap());let mut m=map().lock().unwrap();if p.0[4]==0{m.remove(&id);}else{m.insert(id,p.0[4]);}Ok(())}}
pub fn register(r:&mut dyn Registrar){r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(CHANNEL.into()),Some(Arc::new(Handler)));}
pub fn read(id:u32)->f32{map().lock().unwrap().get(&id).copied().unwrap_or(0)as f32/10.}
pub fn clear(){map().lock().unwrap().clear();}
pub fn send(h:&mut dyn ServerHost,p:PlayerRef,id:u32,n:u8){let mut b=id.to_be_bytes().to_vec();b.push(n);let _=p.send_payload(h,&PayloadId(CHANNEL.into()),PayloadBytes(b));}
fn broadcast(h:&mut dyn ServerHost,e:EntityRef,n:u8){if let Some(ps)=e.trackers(h){for p in ps{send(h,p,e.id(),n);}}}
#[derive(Clone,Copy)]struct State{e:EntityRef,n:u8,hold:u8}
#[derive(Default)]pub struct EndermanBridge{known:Mutex<HashMap<u32,State>>}
impl EndermanBridge{pub fn expanded(&self,id:u32)->bool{self.known.lock().unwrap().get(&id).is_some_and(|s|s.n>=10)}
 pub fn join(&self,h:&mut dyn ServerHost,ev:&EntityJoinLevelEvent<'_>){if ev.kind==KIND{if let Some(e)=h.entity(ev.entity){self.known.lock().unwrap().insert(e.id(),State{e,n:0,hold:0});}}}
 pub fn leave(&self,ev:&EntityLeaveLevelEvent<'_>){if ev.kind==KIND{self.known.lock().unwrap().remove(&ev.entity);}}
 pub fn tracking(&self,h:&mut dyn ServerHost,ev:&PlayerStartTrackingEvent<'_>){if ev.kind==KIND{if let Some(s)=self.known.lock().unwrap().get(&ev.entity).copied(){if let Some(p)=h.player(ev.player){send(h,p,ev.entity,s.n);}}}}
 pub fn tick(&self,h:&mut dyn ServerHost,ev:&ServerTickEvent<'_>){if !matches!(ev.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}let values:Vec<_>=self.known.lock().unwrap().values().copied().collect();for mut s in values{let e=s.e;if !matches!(h.entity_residency(e),EntityResidency::InPlace){continue;}let Some(m)=h.mob(e)else{continue;};let tagged=e.tags(h).unwrap_or_default().iter().any(|t|t=="mm_horizon_test_enderman_arms");let aggressive=tagged||m.target(h).is_some();if aggressive{s.hold=20;}else{s.hold=s.hold.saturating_sub(1);}let old=s.n;s.n=if s.hold>0{(s.n+1).min(10)}else{s.n.saturating_sub(1)};if s.n!=old{broadcast(h,e,s.n);}self.known.lock().unwrap().insert(e.id(),s);}}
}

