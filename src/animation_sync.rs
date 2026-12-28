//! Small clientbound animation phase packet. Only active downed mutants are sent,
//! on transition and every 20 ticks; tracking starts resynchronize late viewers.
use mod_api::*;
use std::{collections::HashMap,sync::{Arc,Mutex,OnceLock}};
const CHANNEL:&str="mutantmonsters:revival_phase";
const SLAM_CHANNEL:&str="mutantmonsters:slam_phase";
const ROAR_CHANNEL:&str="mutantmonsters:roar_phase";
static ROAR:OnceLock<Mutex<HashMap<u32,(u16,u8)>>>=OnceLock::new();
fn roars()->&'static Mutex<HashMap<u32,(u16,u8)>>{ROAR.get_or_init(||Mutex::new(HashMap::new()))}
static BLOCK_PARTICLE:OnceLock<ParticleKey>=OnceLock::new();
static SLAM:OnceLock<Mutex<HashMap<u32,(u16,u8)>>>=OnceLock::new();
fn slams()->&'static Mutex<HashMap<u32,(u16,u8)>>{SLAM.get_or_init(||Mutex::new(HashMap::new()))}
pub fn block_particle()->Option<ParticleKey>{BLOCK_PARTICLE.get().copied()}
static CLIENT:OnceLock<Mutex<HashMap<u32,(u16,u8)>>>=OnceLock::new();
fn phases()->&'static Mutex<HashMap<u32,(u16,u8)>>{CLIENT.get_or_init(||Mutex::new(HashMap::new()))}
fn bytes(id:u32,t:u16)->PayloadBytes{
    let mut out=Vec::with_capacity(6);out.extend(id.to_be_bytes());out.extend(t.to_be_bytes());PayloadBytes(out)
}
#[derive(Clone,Copy)]
enum PhaseKind{Revival,Slam,Roar}
struct PhaseHandler{kind:PhaseKind}
impl IPayloadHandler for PhaseHandler{
    fn handle(&self,payload:PayloadBytes,_:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{
        if payload.0.len()!=6{return Err(PayloadHandleError::Failed("Invalid revival phase".into()));}
        let id=u32::from_be_bytes(payload.0[0..4].try_into().unwrap());
        let t=u16::from_be_bytes(payload.0[4..6].try_into().unwrap());
        if t>match self.kind{PhaseKind::Slam=>crate::combat::SLAM_TICKS,PhaseKind::Roar=>crate::roar::ROAR_TICKS,PhaseKind::Revival=>crate::zombie::REVIVE_TICKS}{return Err(PayloadHandleError::Failed("Invalid revival time".into()));}
        let mut p=match self.kind{PhaseKind::Slam=>slams(),PhaseKind::Roar=>roars(),PhaseKind::Revival=>phases()}.lock().unwrap();
        if t==0{p.remove(&id);}else{p.insert(id,(t,20));}
        Ok(())
    }
}
const THROW_CHANNEL:&str="mutantmonsters:throw_phase";
#[derive(Clone,Copy)]pub struct ThrowPhase{pub tick:u16,pub hit:Option<u16>,pub finish:Option<u16>}
static THROWS:OnceLock<Mutex<HashMap<u32,ThrowPhase>>>=OnceLock::new();
fn throws()->&'static Mutex<HashMap<u32,ThrowPhase>>{THROWS.get_or_init(||Mutex::new(HashMap::new()))}
struct ThrowHandler;
impl IPayloadHandler for ThrowHandler{
 fn handle(&self,p:PayloadBytes,_:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{
  if p.0.len()!=10{return Err(PayloadHandleError::Failed("Invalid throw phase".into()));}
  let id=u32::from_be_bytes(p.0[0..4].try_into().unwrap());let tick=u16::from_be_bytes(p.0[4..6].try_into().unwrap());let h=u16::from_be_bytes(p.0[6..8].try_into().unwrap());let f=u16::from_be_bytes(p.0[8..10].try_into().unwrap());
  if tick==u16::MAX{throws().lock().unwrap().remove(&id);}else if tick<=crate::throw_attack::MAX_TICKS && (h==u16::MAX||h<=tick) && (f==u16::MAX||f<=tick){throws().lock().unwrap().insert(id,ThrowPhase{tick,hit:(h!=u16::MAX).then_some(h),finish:(f!=u16::MAX).then_some(f)});}else{return Err(PayloadHandleError::Failed("Invalid throw time".into()));}Ok(())
 }
}
pub fn send_throw_player(host:&mut dyn ServerHost,p:PlayerRef,id:u32,phase:Option<ThrowPhase>){let mut b=Vec::with_capacity(10);b.extend(id.to_be_bytes());b.extend(phase.map(|p|p.tick).unwrap_or(u16::MAX).to_be_bytes());b.extend(phase.and_then(|p|p.hit).unwrap_or(u16::MAX).to_be_bytes());b.extend(phase.and_then(|p|p.finish).unwrap_or(u16::MAX).to_be_bytes());let _=p.send_payload(host,&PayloadId(THROW_CHANNEL.into()),PayloadBytes(b));}
pub fn broadcast_throw(host:&mut dyn ServerHost,e:EntityRef,p:Option<ThrowPhase>){if let Some(trackers)=e.trackers(host){for t in trackers{send_throw_player(host,t,e.id(),p);}}}
pub fn throw_elapsed(id:u32,partial:f32)->Option<(f32,Option<f32>,Option<f32>)>{throws().lock().unwrap().get(&id).map(|p|(p.tick as f32+partial,p.hit.map(|h|p.tick.saturating_sub(h) as f32+partial),p.finish.map(|f|p.tick.saturating_sub(f) as f32+partial)))}
pub fn register(r:&mut dyn Registrar){
    r.payload_handlers().registrar("1").optional()
        .play_to_client(PayloadId(CHANNEL.into()),Some(Arc::new(PhaseHandler{kind:PhaseKind::Revival})));
    r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(SLAM_CHANNEL.into()),Some(Arc::new(PhaseHandler{kind:PhaseKind::Slam})));
    r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(ROAR_CHANNEL.into()),Some(Arc::new(PhaseHandler{kind:PhaseKind::Roar})));
    r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(THROW_CHANNEL.into()),Some(Arc::new(ThrowHandler)));
    let _=BLOCK_PARTICLE.set(r.particle_key("minecraft:block"));
}
pub fn broadcast(host:&mut dyn ServerHost,e:EntityRef,t:u16){
    if let Some(players)=e.trackers(host){
        // Player-targeted sends only; no global entity or player scan.
        for p in players{let _=p.send_payload(host,&PayloadId(CHANNEL.into()),bytes(e.id(),t));}
    }
}
pub fn send_player(host:&mut dyn ServerHost,p:PlayerRef,id:u32,t:u16){
    let _=p.send_payload(host,&PayloadId(CHANNEL.into()),bytes(id,t));
}
pub fn broadcast_slam(host:&mut dyn ServerHost,e:EntityRef,t:u16){
    if let Some(players)=e.trackers(host){for p in players{send_slam_player(host,p,e.id(),t);}}
}
pub fn send_slam_player(host:&mut dyn ServerHost,p:PlayerRef,id:u32,t:u16){
    let _=p.send_payload(host,&PayloadId(SLAM_CHANNEL.into()),bytes(id,t));
}
pub fn slam_elapsed(id:u32,partial:f32)->Option<f32>{
    slams().lock().unwrap().get(&id).map(|(t,_)|(crate::combat::SLAM_TICKS as f32-*t as f32+partial).clamp(0.,25.))
}
pub fn broadcast_roar(host:&mut dyn ServerHost,e:EntityRef,t:u16){if let Some(players)=e.trackers(host){for p in players{send_roar_player(host,p,e.id(),t);}}}
pub fn send_roar_player(host:&mut dyn ServerHost,p:PlayerRef,id:u32,t:u16){let _=p.send_payload(host,&PayloadId(ROAR_CHANNEL.into()),bytes(id,t));}
pub fn roar_elapsed(id:u32,partial:f32)->Option<f32>{roars().lock().unwrap().get(&id).map(|(t,_)|(crate::roar::ROAR_TICKS as f32-*t as f32+partial).clamp(0.,120.))}
pub fn clear(){throws().lock().unwrap().clear();for map in [phases(),slams(),roars()]{map.lock().unwrap().clear();}}
pub fn tick(host:&dyn ClientHost){
    if host.is_paused(){return}
    throws().lock().unwrap().retain(|_,p|{p.tick+=1;p.tick<=crate::throw_attack::MAX_TICKS&&p.finish.map(|f|p.tick-f<=crate::throw_attack::FINISH_TICKS+3).unwrap_or(true)});
    for map in [phases(),slams(),roars()]{map.lock().unwrap().retain(|_,(remaining,ttl)|{
        if *remaining>0{*remaining-=1;}else{*ttl=ttl.saturating_sub(1);}
        *ttl>0
    });}
}
pub fn visual(id:u32,partial:f32)->(f32,f32){
    let remaining=phases().lock().unwrap().get(&id).map(|(t,_)|*t);
    let elapsed=remaining.map(|r|(140.-r as f32+partial).clamp(0.,140.)).unwrap_or(60.);
    pose_at(elapsed)
}
// Original AGPL source: MutantZombieModel.animateDeath and renderer.setupRotations.
pub fn pose_at(elapsed:f32)->(f32,f32){
    let p=elapsed.clamp(0.,140.);
    if p<=20.{
        let progress=((p-1.)/20.).clamp(0.,1.);
        ((progress*std::f32::consts::FRAC_PI_2).sin(),(progress*1.6).sqrt().min(1.)*80.)
    }else if p<=100.{(1.,80.)}
    else{
        let progress=((p-100.)/40.).clamp(0.,1.);
        ((progress*std::f32::consts::FRAC_PI_2).cos().max(0.),((1.-progress)*1.6).sqrt().min(1.)*80.)
    }
}
#[cfg(test)]
mod tests{use super::*;#[test]fn original_phase_curves(){
    assert_eq!(pose_at(0.),(0.,0.));assert_eq!(pose_at(60.),(1.,80.));assert!(pose_at(140.).0.abs()<0.0001);
    assert!(pose_at(8.).0>0.&&pose_at(8.).0<1.);assert!(pose_at(122.).0>0.&&pose_at(122.).0<1.);
}}


