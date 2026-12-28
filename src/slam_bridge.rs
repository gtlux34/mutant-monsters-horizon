//! Experimental first combat bridge: replace the template melee hit with the
//! original 25-tick ground-slam timing. Terrain mutation, throw/roar and native goal parity follow.
use mod_api::*;
use std::{collections::HashMap,sync::Mutex};
use crate::{combat,animation_sync};
pub const ACTIVE_TAG:&str="mm_horizon_slam_active";
pub const PAUSED_TAG:&str="mm_horizon_slam_previous_pause";
const KIND:&str="mutantmonsters:mutant_zombie";
const DOWN:&str="mm_horizon_downed";
const DAMAGE:&str="mutantmonsters:mutant_zombie_seismic_wave";

struct Attack {
    attacker:EntityRef,target:u32,tick:u16,dir:Option<[f64;2]>,
    origin:[f64;3],previous_pause:bool,rng:u64,waves:Vec<[i32;3]>,candidates:Vec<EntityRef>,
}
impl Attack{
    fn new(attacker:EntityRef,target:u32)->Self{
        Self{attacker,target,tick:0,dir:None,origin:[0.;3],previous_pause:false,rng:(attacker.id() as u64)<<32|target as u64,waves:Vec::new(),candidates:Vec::new()}
    }
}
#[derive(Default)]
pub struct SlamBridge{
    known:Mutex<HashMap<u32,EntityRef>>,
    active:Mutex<HashMap<u32,Attack>>,
    roar:crate::roar_bridge::RoarBridge,
    throwing:crate::throw_bridge::ThrowBridge,
}
fn target_pos(host:&dyn ServerHost,id:u32)->Option<[f64;3]>{host.entity(id)?.position(host)}
pub(crate) fn get_dir(origin:[f64;3],target:[f64;3])->Option<[f64;2]>{
    let dx=target[0]-origin[0];let dz=target[2]-origin[2];let d=dx.hypot(dz);
    if d>1e-6 && d.is_finite(){Some([dx/d,dz/d])}else{None}
}
pub(crate) fn ground(host:&dyn ServerHost,level:LevelRef,x:i32,y:i32,z:i32)->Option<i32>{
    for dy in [0,-1,1,-2,2,-3,3]{
        let by=y+dy;
        if level.block_face_sturdy(host,[x,by,z],BlockFace::Up,SupportType::Full)==Some(true)
            && level.block_state(host,[x,by+1,z]).is_some(){
            if level.block_face_sturdy(host,[x,by+1,z],BlockFace::Up,SupportType::Full)==Some(false){return Some(by);}
        }
    }
    None
}
/// Horizon's generic entity setter refuses players; use the player motion packet API.
pub(crate) fn motion(host:&mut dyn ServerHost,e:EntityRef,v:[f64;3])->bool{
 if let Some(uuid)=e.known_uuid(host){if let Some(p)=host.player(uuid){return p.set_velocity(host,v);}}
 e.set_velocity(host,v)
}
pub(crate) fn eligible(host:&mut dyn ServerHost,e:EntityRef,own:EntityRef)->bool{
    if e==own||host.living(e).is_none(){return false;}
    let kind=e.kind(host).map(|k|k.id(host)).unwrap_or_default();
    if kind==KIND||matches!(kind.as_str(),"minecraft:zombie"|"minecraft:husk"|"minecraft:drowned"|"minecraft:zombie_villager"|"minecraft:zombified_piglin"){return false;}
    if kind=="minecraft:player"{
        if let Some(uuid)=e.known_uuid(host){if let Some(p)=host.player(uuid){
            if p.is_creative(host)==Some(true)||p.is_spectator(host)==Some(true){return false;}
        }}
    }
    true
}
fn in_box(p:[f64;3],dims:[f64;2],min:[f64;3],max:[f64;3])->bool{
    let radius=dims[0]*0.5;
    p[0]+radius>min[0]&&p[0]-radius<max[0]&&p[1]+dims[1]>min[1]&&p[1]<max[1]&&p[2]+radius>min[2]&&p[2]-radius<max[2]
}
impl SlamBridge {
    pub fn join(&self,host:&mut dyn ServerHost,ev:&EntityJoinLevelEvent<'_>){
        if ev.kind!=KIND{return;}
        if let Some(e)=host.entity(ev.entity){
            self.known.lock().unwrap().insert(ev.entity,e);
            let tags=e.tags(host).unwrap_or_default();
            if tags.iter().any(|s|s==ACTIVE_TAG){
                // Do not leave a saved mob frozen when an interrupted slam is loaded.
                if let Some(mob)=host.mob(e){
                    if !tags.iter().any(|s|s==DOWN){let _=mob.set_ai_paused(host,tags.iter().any(|s|s==PAUSED_TAG));}
                }
                e.remove_tag(host,ACTIVE_TAG);e.remove_tag(host,PAUSED_TAG);e.remove_tag(host,"mm_horizon_roar_active");e.remove_tag(host,"mm_horizon_throw_active");
            }
        }
    }
    pub fn leave(&self,ev:&EntityLeaveLevelEvent<'_>){
        if ev.kind==KIND{
            self.known.lock().unwrap().remove(&ev.entity);
            self.active.lock().unwrap().remove(&ev.entity);self.roar.leave(ev.entity);self.throwing.leave(ev.entity);
        }
    }
    pub fn incoming(&self,ev:&LivingIncomingDamageEvent<'_>)->Flow{
        if ev.source.causing>0&&self.throwing.immune_to(ev.entity as u32,ev.source.causing as u32){return Flow::Cancel;}
        if ev.source.damage_type!="minecraft:mob_attack"||ev.source.causing<=0{return Flow::Continue;}
        let id=ev.source.causing as u32;
        let Some(attacker)=self.known.lock().unwrap().get(&id).copied()else{return Flow::Continue;};
        if self.roar.is_active(id)||self.throwing.active(id){return Flow::Cancel;}
        self.active.lock().unwrap().entry(id).or_insert_with(||Attack::new(attacker,ev.entity as u32));
        Flow::Cancel
    }
    pub fn tracking(&self,host:&mut dyn ServerHost,ev:&PlayerStartTrackingEvent<'_>){
        if ev.kind!=KIND{return;}
        self.roar.tracking(host,ev);self.throwing.tracking(host,ev);
        let t=self.active.lock().unwrap().get(&ev.entity).map(|a|combat::SLAM_TICKS.saturating_sub(a.tick)).unwrap_or(0);
        if let Some(p)=host.player(ev.player){animation_sync::send_slam_player(host,p,ev.entity,t);}
    }
    fn finish(&self,host:&mut dyn ServerHost,a:&Attack){
        let e=a.attacker;
        let tags=e.tags(host).unwrap_or_default();
        if !tags.iter().any(|s|s==DOWN){if let Some(mob)=host.mob(e){let _=mob.set_ai_paused(host,a.previous_pause);}}
        e.remove_tag(host,ACTIVE_TAG);e.remove_tag(host,PAUSED_TAG);e.remove_tag(host,"mm_horizon_roar_active");e.remove_tag(host,"mm_horizon_throw_active");
        animation_sync::broadcast_slam(host,e,0);
    }
    pub fn tick(&self,host:&mut dyn ServerHost,ev:&ServerTickEvent<'_>){
        if !matches!(ev.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}
        let known:Vec<_>=self.known.lock().unwrap().values().copied().collect();
        let slamming:Vec<_>=self.active.lock().unwrap().keys().copied().collect();
        self.roar.tick(host,&known,&slamming);
        self.throwing.tick(host);
        let entries=std::mem::take(&mut *self.active.lock().unwrap());
        for(id,mut a)in entries{
            let e=a.attacker;
            match host.entity_residency(e){
                EntityResidency::Gone=>continue,
                EntityResidency::InPlace=>{},
                _=>{self.active.lock().unwrap().entry(id).or_insert(a);continue;}
            }
            let Some(mob)=host.mob(e)else{continue};
            let tags=e.tags(host).unwrap_or_default();
            if tags.iter().any(|s|s==DOWN){self.finish(host,&a);continue;}
            let Some(pos)=e.position(host)else{self.finish(host,&a);continue};
            if a.tick==0{
                if let Some(target)=host.entity(a.target){
                    let force_throw=tags.iter().any(|t|t=="mm_horizon_test_throw");
                    let force_slam=tags.iter().any(|t|t=="mm_horizon_test_slam");
                    let want_throw=force_throw||(!force_slam&&(target.vehicle(host)==Some(e)||combat::attack_rand(&mut a.rng,5)==0));
                    if want_throw&&self.throwing.start(host,e,target){e.remove_tag(host,"mm_horizon_test_throw");continue;}
                }
                a.origin=pos;a.previous_pause=mob.ai_paused(host).unwrap_or(false);
                if let Some(level)=e.level(host){a.rng^=level.game_time(host).unwrap_or(0) as u64;}
                let pitch=0.8+combat::attack_rand(&mut a.rng,1000) as f32/999.*0.4;
                let _=e.play_sound(host,"mutantmonsters:entity.mutant_zombie.attack",0.3,pitch);
                if a.previous_pause{e.add_tag(host,PAUSED_TAG);}
                e.add_tag(host,ACTIVE_TAG);
                let _=mob.stop(host);let _=mob.set_ai_paused(host,true);
                animation_sync::broadcast_slam(host,e,combat::SLAM_TICKS);
            }
            if a.tick<=combat::AIM_LOCK_TICK {
                if let Some(target)=target_pos(host,a.target){
                    if let Some(dir)=get_dir(pos,target){
                        let yaw=(-dir[0]).atan2(dir[1]).to_degrees() as f32;
                        let _=e.set_rotation(host,yaw,0.);
                        a.dir=Some(dir);
                    }
                }
            }
            if a.tick==combat::IMPACT_TICK{
                if let (Some(dir),Some(level))=(a.dir,e.level(host)){
                    a.origin=pos;
                    for [x,z] in combat::wave_cells([pos[0],pos[2]],dir){
                        if let Some(y)=ground(host,level,x,pos[1].floor() as i32,z){a.waves.push([x,y,z]);}
                    }
                    // Single bounded query; per step recheck positions, rather than scanning whole level.
                    if !a.waves.is_empty(){
                        let min=[a.waves.iter().map(|w|w[0]).min().unwrap() as f64-1.,pos[1]-4.,a.waves.iter().map(|w|w[2]).min().unwrap() as f64-1.];
                        let max=[a.waves.iter().map(|w|w[0]).max().unwrap() as f64+2.,pos[1]+5.,a.waves.iter().map(|w|w[2]).max().unwrap() as f64+2.];
                        a.candidates=level.entities_in(host,min,max).unwrap_or_default();
                        let pitch=0.8+combat::attack_rand(&mut a.rng,1000) as f32/999.*0.4; let _=e.play_sound(host,"minecraft:entity.generic.explode",0.5,pitch);
                    }
                }
            }
            if a.tick>=combat::IMPACT_TICK{
                let index=(a.tick-combat::IMPACT_TICK) as usize;
                if let (Some(&[x,y,z]),Some(level))=(a.waves.get(index),e.level(host)){
                    let inflate=if index==0{0.25+combat::attack_rand(&mut a.rng,1000) as f64/999.*0.75}else{0.};
                    let min=[x as f64-inflate,y as f64+1.-inflate*0.5,z as f64-inflate];
                    let max=[x as f64+1.+inflate,y as f64+2.+inflate*0.5,z as f64+1.+inflate];
                    // Block particles, sourced from actual ground state. No terrain destruction in this preview.
                    if let Some(state)=level.block_state(host,[x,y,z]){
                        if let Some(key)=crate::animation_sync::block_particle(){
                            let _=level.send_particles(host,&ParticleOptions::simple(key),Some(state),[x as f64+0.5,y as f64+1.1,z as f64+0.5],[0.35,0.15,0.35],0.10,20);
                        }
                    }
                    for &target in &a.candidates{
                        if !eligible(host,target,e){continue;}
                        let (Some(p),Some(dims))=(target.position(host),target.dimensions(host))else{continue};
                        if !in_box(p,dims,min,max){continue;}
                        let damage=if index==0{9.+combat::attack_rand(&mut a.rng,4) as f32}else{6.+combat::attack_rand(&mut a.rng,3) as f32};
                        // Explicit damage type cannot trigger another melee slam.
                        let damage_taken=target.hurt(host,DAMAGE,damage,Some(e),Some(e))==Some(true);
                        if damage_taken&&combat::attack_rand(&mut a.rng,5)==0{
                            if let (Some(living),Some(effect))=(host.living(target),host.effect_key("minecraft:hunger")){
                                let _=living.add_effect(host,&ActiveEffect::new(effect,160,1,false,true,true));
                            }
                        }
                        if let Some(dir)=get_dir(a.origin,p){let _=motion(host,target,[dir[0]*0.3,0.04,dir[1]*0.3]);}
                    }
                }
            }
            if a.tick+1>=combat::SLAM_TICKS{
                self.finish(host,&a);
            }else{
                a.tick+=1;
                if a.tick==12{animation_sync::broadcast_slam(host,e,combat::SLAM_TICKS-a.tick);}
                self.active.lock().unwrap().entry(id).or_insert(a);
            }
        }
    }
}




