use mod_api::*;
use std::{collections::HashMap,sync::{OnceLock,Mutex,Arc}};
const CHANNEL:&str="mutantmonsters:skeleton_phase";
static STATES:OnceLock<Mutex<HashMap<u32,(u8,u8)>>>=OnceLock::new();
fn states()->&'static Mutex<HashMap<u32,(u8,u8)>>{STATES.get_or_init(||Mutex::new(HashMap::new()))}
struct Handler;
impl IPayloadHandler for Handler{fn handle(&self,p:PayloadBytes,_:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{if p.0.len()!=6||p.0[4]>4||p.0[5]>32{return Err(PayloadHandleError::Failed("Bad skeleton phase".into()));}let id=u32::from_be_bytes(p.0[0..4].try_into().unwrap());let mut s=states().lock().unwrap();if p.0[4]==0{s.remove(&id);}else{s.insert(id,(p.0[4],p.0[5]));}Ok(())}}
pub fn register(r:&mut dyn Registrar){r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(CHANNEL.into()),Some(Arc::new(Handler)));}
pub fn send(h:&mut dyn ServerHost,p:PlayerRef,id:u32,k:u8,t:u8){let mut b=id.to_be_bytes().to_vec();b.extend([k,t]);let _=p.send_payload(h,&PayloadId(CHANNEL.into()),PayloadBytes(b));}
pub fn broadcast(h:&mut dyn ServerHost,e:EntityRef,k:u8,t:u8){if let Some(ps)=e.trackers(h){for p in ps{send(h,p,e.id(),k,t);}}}
pub fn read(id:u32,partial:f32)->(u8,f32){states().lock().unwrap().get(&id).map(|(k,t)|(*k,*t as f32+partial)).unwrap_or((0,0.))}
pub fn tick(h:&dyn ClientHost){if h.is_paused(){return;}states().lock().unwrap().retain(|_,(k,t)|{*t+=1;*t<match *k{1=>14,2=>20,3=>32,_=>30}});}
pub fn clear(){states().lock().unwrap().clear();}
