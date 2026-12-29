//! Scoped minion fuse animation. No idle packets, no global render hooks.
use mod_api::*;use std::{collections::HashMap,sync::{Arc,Mutex,OnceLock}};
const CHANNEL:&str="mutantmonsters:minion_fuse";
#[derive(Clone,Copy)]struct State{prev:u8,now:u8,age:u8}
fn map()->&'static Mutex<HashMap<u32,State>>{static S:OnceLock<Mutex<HashMap<u32,State>>>=OnceLock::new();S.get_or_init(Default::default)}
struct Handler;impl IPayloadHandler for Handler{fn handle(&self,p:PayloadBytes,_:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{if p.0.len()!=5||p.0[4]>26{return Err(PayloadHandleError::Failed("invalid minion fuse".into()));}let id=u32::from_be_bytes(p.0[..4].try_into().unwrap());let now=p.0[4];let mut m=map().lock().unwrap();if now==0{m.remove(&id);}else{let prev=m.get(&id).map(|s|s.now).unwrap_or(now.saturating_sub(1));m.insert(id,State{prev,now,age:0});}Ok(())}}
pub fn register(r:&mut dyn Registrar){r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(CHANNEL.into()),Some(Arc::new(Handler)));}
pub fn send(h:&mut dyn ServerHost,p:PlayerRef,id:u32,fuse:u8){let mut b=id.to_be_bytes().to_vec();b.push(fuse.min(26));let _=p.send_payload(h,&PayloadId(CHANNEL.into()),PayloadBytes(b));}
pub fn broadcast(h:&mut dyn ServerHost,e:EntityRef,fuse:u8){if let Some(ps)=e.trackers(h){for p in ps{send(h,p,e.id(),fuse);}}}
pub fn clear(){map().lock().unwrap().clear();}
pub fn tick(h:&dyn ClientHost){if !h.is_paused(){map().lock().unwrap().retain(|_,s|{s.age=s.age.saturating_add(1);s.age<=5});}}
pub fn read(id:u32,partial:f32)->f32{map().lock().unwrap().get(&id).map(|s|(s.prev as f32+(s.now as f32-s.prev as f32)*partial.clamp(0.,1.))/24.).unwrap_or(0.)}
pub fn scales(swelling:f32)->[f32;3]{let f1=1.+(swelling*100.).sin()*swelling*0.01;let v=swelling.clamp(0.,1.).powi(4);let x=(1.+v*0.4)*f1;[x,(1.+v*0.1)/f1,x]}
#[cfg(test)]mod tests{use super::*;#[test]fn original_scale_finite(){assert_eq!(scales(0.),[1.;3]);for n in 0..=26{let s=scales(n as f32/24.);assert!(s.iter().all(|v|v.is_finite()&&*v>0.));assert_eq!(s[0],s[2]);}assert!(scales(1.)[0]>1.3);}}
