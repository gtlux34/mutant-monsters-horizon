//! Compact Creeper visual state: only tracking viewers receive charge/melee flags.
use mod_api::*;use std::{collections::HashMap,sync::{Arc,Mutex,OnceLock}};
const CHANNEL:&str="mutantmonsters:creeper_state";
#[derive(Clone,Copy,Default)]struct State{charged:bool,swing:u8,death:u8}
static STATES:OnceLock<Mutex<HashMap<u32,State>>>=OnceLock::new();fn states()->&'static Mutex<HashMap<u32,State>>{STATES.get_or_init(||Mutex::new(HashMap::new()))}
struct Handler;
impl IPayloadHandler for Handler{fn handle(&self,p:PayloadBytes,_:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{
 if p.0.len()!=7||p.0[4]>1||p.0[5]>6||p.0[6]>100{return Err(PayloadHandleError::Failed("Invalid creeper state".into()));}
 let id=u32::from_be_bytes(p.0[0..4].try_into().unwrap());let s=State{charged:p.0[4]==1,swing:p.0[5],death:p.0[6]};let mut map=states().lock().unwrap();if !s.charged&&s.swing==0&&s.death==0{map.remove(&id);}else{map.insert(id,s);}Ok(())
}}
pub fn register(r:&mut dyn Registrar){r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(CHANNEL.into()),Some(Arc::new(Handler)));}
pub fn send(host:&mut dyn ServerHost,p:PlayerRef,id:u32,charged:bool,swing:u8,death:u8){let mut b=id.to_be_bytes().to_vec();b.extend([charged as u8,swing,death]);let _=p.send_payload(host,&PayloadId(CHANNEL.into()),PayloadBytes(b));}
pub fn broadcast(host:&mut dyn ServerHost,e:EntityRef,charged:bool,swing:u8,death:u8){if let Some(players)=e.trackers(host){for p in players{send(host,p,e.id(),charged,swing,death);}}}
pub fn read(id:u32,partial:f32)->(bool,f32,f32){states().lock().unwrap().get(&id).map(|s|(s.charged,if s.swing==0{0.}else{((6.-s.swing as f32+partial)/6.).clamp(0.,1.)},s.death as f32)).unwrap_or((false,0.,0.))}
pub fn tick(host:&dyn ClientHost){if host.is_paused(){return;}states().lock().unwrap().retain(|_,s|{s.swing=s.swing.saturating_sub(1);if s.death>0{s.death=(s.death+1).min(100);}s.charged||s.swing>0||s.death>0});}
pub fn clear(){states().lock().unwrap().clear();}
