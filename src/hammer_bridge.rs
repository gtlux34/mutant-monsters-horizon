//! Hulk Hammer top-face use: original 25 tick cooldown, durability and player seismic damage.
//! Terrain changes and extra elevated random cells still need upstream parity.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
use crate::{combat::{attack_rand,wave_cells_from},animation_sync,slam_bridge::ground};
const ITEM:&str="mutantmonsters:hulk_hammer";const DAMAGE:&str="mutantmonsters:player_seismic_wave";
struct Wave{source:EntityRef,level:LevelRef,cells:VecDeque<[i32;3]>,rng:u64}
#[derive(Default)]pub struct HammerBridge{waves:Mutex<HashMap<u32,Wave>>}
impl HammerBridge{
 pub fn use_on(&self,side:HostSide,event:&mut UseItemOnBlockEvent<'_>)->Flow{
  if event.phase!=UsePhase::ItemAfterBlock||event.click.hit.face!=[0,1,0]{return Flow::Continue;}
  let HostSide::Server(host)=side else{return Flow::Continue;};
  let Some(stack)=event.click.stack else{return Flow::Continue;};if stack.item().id(host)!=ITEM{return Flow::Continue;}
  let(Some(p),Some(source))=(host.player(event.click.player),host.entity(event.click.player_entity_id as u32))else{return Flow::Continue;};
  if p.has_item_cooldown(host,ITEM)==Some(true){*event.cancellation_result=InteractionResult::Fail;return Flow::Cancel;}
  let(Some(level),Some(pos),Some([yaw,_]))=(source.level(host),source.position(host),source.rotation(host))else{return Flow::Continue;};
  let angle=yaw.to_radians() as f64;let dir=[-angle.sin(),angle.cos()];
  let cells:VecDeque<_>=wave_cells_from([pos[0],pos[2]],dir,1.5).into_iter().filter_map(|[x,z]|ground(host,level,x,pos[1].floor() as i32,z).map(|y|[x,y,z])).collect();
  let rng=(source.id() as u64)^level.game_time(host).unwrap_or(0) as u64;
  if !cells.is_empty(){let mut waves=self.waves.lock().unwrap();let wave=waves.entry(source.id()).or_insert(Wave{source,level,cells:VecDeque::new(),rng});if wave.level!=level{wave.cells.clear();wave.level=level;}wave.cells.extend(cells);while wave.cells.len()>64{wave.cells.pop_front();}}
  let _=p.set_item_cooldown(host,ITEM,25);let _=p.award_stat(host,StatType::Used,ITEM,1);
  if let Some(l)=host.living(source){if p.is_creative(host)!=Some(true){let slot=if event.click.hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand};let _=l.hurt_and_break(host,slot,1);}let _=l.swing(host,event.click.hand,true);}
  let mut rng=rng;let pitch=0.8+attack_rand(&mut rng,1000) as f32/999.*0.4;let _=source.play_sound(host,"minecraft:entity.generic.explode",0.8,pitch);
  *event.cancellation_result=InteractionResult::SuccessServer;Flow::Cancel
 }
 pub fn tick(&self,host:&mut dyn ServerHost,event:&ServerTickEvent<'_>){
  if !matches!(event.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}
  let waves=std::mem::take(&mut *self.waves.lock().unwrap());
  for(id,mut w)in waves{
   if !matches!(host.entity_residency(w.source),EntityResidency::InPlace)||w.source.level(host)!=Some(w.level){continue;}
   let Some([x,y,z])=w.cells.pop_front()else{continue;};let level=w.level;
   if let (Some(state),Some(key))=(level.block_state(host,[x,y,z]),animation_sync::block_particle()){
    let _=level.send_particles(host,&ParticleOptions::simple(key),Some(state),[x as f64+0.5,y as f64+1.1,z as f64+0.5],[0.35,0.15,0.35],0.10,20);
   }
   for target in level.entities_in(host,[x as f64,y as f64+1.,z as f64],[x as f64+1.,y as f64+2.,z as f64+1.]).unwrap_or_default(){
    if target==w.source||w.source.vehicle(host)==Some(target)||host.living(target).is_none(){continue;}
    let damage=6.+attack_rand(&mut w.rng,3) as f32;let _=target.hurt(host,DAMAGE,damage,Some(w.source),Some(w.source));
   }
   if !w.cells.is_empty(){self.waves.lock().unwrap().insert(id,w);}
  }
 }
}

