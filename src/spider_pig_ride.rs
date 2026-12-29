//! Rider input is read without modifying Minecraft's movement-input hooks.
use mod_api::*;
use std::{collections::HashMap,sync::{Arc,Mutex,OnceLock}};
const INPUT:&str="mutantmonsters:spider_pig_input";
const JUMP:u8=16;
#[derive(Clone,Copy)]struct Input{owner:u128,flags:u8,at:i64}
static INPUTS:OnceLock<Mutex<HashMap<u32,Input>>>=OnceLock::new();
fn inputs()->&'static Mutex<HashMap<u32,Input>>{INPUTS.get_or_init(Default::default)}
struct Handler;
impl IPayloadHandler for Handler{
 fn handle(&self,p:PayloadBytes,c:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{
  if p.0.len()!=1||p.0[0]&!31!=0{return Err(PayloadHandleError::Failed("invalid spider pig input".into()));}
  let Ok(player)=c.player()else{return Ok(())};let Ok(h)=c.server_host()else{return Ok(())};
  let Some(vehicle)=player.entity().vehicle(h)else{return Ok(())};
  if vehicle.kind(h).map(|k|k.id(h)).as_deref()!=Some(crate::spider_pig::KIND){return Ok(());}
  let tags=vehicle.tags(h).unwrap_or_default();
  if !tags.iter().any(|s|s=="mm_pig_saddled")||!tags.iter().any(|s|s==&format!("mm_pig_owner_{:032x}",player.uuid())){return Ok(());}
  if let Some(at)=vehicle.level(h).and_then(|l|l.game_time(h)){inputs().lock().unwrap().insert(vehicle.id(),Input{owner:player.uuid(),flags:p.0[0],at});}Ok(())
 }
}
pub fn register(r:&mut dyn Registrar){r.payload_handlers().registrar("1").optional().play_to_server(PayloadId(INPUT.into()),Arc::new(Handler));}
pub fn client_tick(h:&dyn ClientHost){
 let Some(p)=h.local_player()else{return;};let Some(v)=p.entity().vehicle(h)else{return;};
 if v.kind(h).map(|k|k.id(h)).as_deref()!=Some(crate::spider_pig::KIND){return;}
 let mut flags=0u8;if h.playing(){for(i,key)in ["key.forward","key.back","key.left","key.right","key.jump"].into_iter().enumerate(){if h.mapping(key).ok().flatten().is_some_and(|m|m.down){flags|=1<<i;}}}
 let _=h.queue_payload_to_server(&PayloadId(INPUT.into()),PayloadBytes(vec![flags]));
}
pub fn clear(id:u32){inputs().lock().unwrap().remove(&id);}
#[derive(Clone,Default)]pub struct Ride{hold:u8,exhaust:u16,exhausted:bool,charging:u8,pub mounted:bool,hit:Vec<u32>}
fn steering(yaw:f32,flags:u8)->[f64;2]{let y=(yaw as f64).to_radians();let f=(f64::from(flags&1!=0)-f64::from(flags&2!=0))*0.6;let s=(f64::from(flags&4!=0)-f64::from(flags&8!=0))*0.8;[-y.sin()*f+y.cos()*s,y.cos()*f+y.sin()*s]}
impl Ride{
 pub fn cool(&mut self){if self.exhaust>=120{self.exhausted=true;}if self.exhaust==0{self.exhausted=false;}self.exhaust=self.exhaust.saturating_sub(1);}
 pub fn reset(&mut self){self.hold=0;self.charging=0;self.hit.clear();self.mounted=false;}
 pub fn move_rider(&mut self,h:&mut dyn ServerHost,e:EntityRef,r:EntityRef,owner:u128,at:i64)->Vec<EntityRef>{
  self.mounted=true;
  let input=inputs().lock().unwrap().get(&e.id()).copied().filter(|i|i.owner==owner&&at>=i.at&&at-i.at<=5);
  let flags=input.map(|i|i.flags).unwrap_or(0);let Some([yaw,pitch])=r.rotation(h)else{return vec![];};
  let _=e.set_rotation(h,yaw,pitch*0.5);let mut v=e.velocity(h).unwrap_or([0.;3]);let d=steering(yaw,flags);
  let wall=e.horizontal_collision(h)==Some(true);let ground=e.on_ground(h)==Some(true)||e.is_in_water(h)==Some(true);
  if input.is_none(){self.hold=0;}else if flags&JUMP!=0&&!self.exhausted&&!wall{self.hold=(self.hold+1).min(10);}else if self.hold>0{
   let power=f64::from(self.hold)/10.;self.hold=0;
   if !self.exhausted&&!wall&&ground{self.exhaust+=((power*50.) as u16).max(1);self.charging=((power*8.) as u8).max(1);self.hit.clear();let y=(yaw as f64).to_radians();v=[-y.sin()*1.6*power,0.3,y.cos()*1.6*power];}
  }
  if self.charging==0{v[0]=d[0]*0.25;v[2]=d[1]*0.25;}
  if wall&&d!=[0.,0.]{v[1]=0.2;}
  let _=e.set_velocity(h,v);
  let mut hits=vec![];
  if self.charging>0{self.charging-=1;if let(Some(l),Some([min,max]))=(e.level(h),e.bounding_box(h)){for t in l.entities_in(h,min,max).unwrap_or_default(){if t==e||t==r||self.hit.contains(&t.id())||t.is_alive(h)!=Some(true)||h.living(t).is_none()||t.vehicle(h)==Some(e){continue;}if t.known_uuid(h).and_then(|u|h.player(u)).is_some_and(|p|p.is_creative(h)==Some(true)||p.is_spectator(h)==Some(true)){continue;}self.hit.push(t.id());hits.push(t);}}}
  hits
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn direction_and_opposed_keys(){assert_eq!(steering(0.,1),[0.,0.6]);assert_eq!(steering(0.,3),[0.,0.]);assert_eq!(steering(0.,4),[0.8,0.]);assert!((steering(90.,1)[0]+0.6).abs()<1e-9);}#[test]fn exhaustion_recovers_only_at_zero(){let mut r=Ride{exhaust:120,..Default::default()};r.cool();assert!(r.exhausted);for _ in 0..119{r.cool();}assert!(r.exhausted);r.cool();assert!(!r.exhausted);}}
