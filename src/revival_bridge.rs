//! Experimental in-game bridge. The pure state machine is independent.
//! Do not enable natural spawning until damage, fire, unload and death parity pass.
use mod_api::*;
use std::{collections::HashMap,sync::Mutex};

const KIND:&str="mutantmonsters:mutant_zombie";
const DOWN:&str="mm_horizon_downed";
const LIVES_PREFIX:&str="mm_horizon_lives_";
const TIMER_PREFIX:&str="mm_horizon_timer_";
const WAS_PAUSED:&str="mm_horizon_previously_paused";
const FINAL:&str="mm_horizon_final_death";
const FINALIZING:&str="mm_horizon_finalizing";
const FINAL_TIMER:&str="mm_horizon_final_timer_";
const FINAL_START:&str="mm_horizon_final_pose_";
#[derive(Clone)]struct FinalDeath{left:u16,start:u16,cause:String,direct:Option<EntityRef>,causing:Option<EntityRef>,needs_pose:bool}
fn final_timer(t:u16)->String{format!("{FINAL_TIMER}{t}")}
fn final_start(t:u16)->String{format!("{FINAL_START}{t}")}
fn read_final(tags:&[String])->FinalDeath{
 let left=tags.iter().filter_map(|t|t.strip_prefix(FINAL_TIMER)?.parse::<u16>().ok()).filter(|t|*t>0&&*t<=crate::zombie::FINAL_DEATH_TICKS).min().unwrap_or(crate::zombie::FINAL_DEATH_TICKS);
 let start=tags.iter().filter_map(|t|t.strip_prefix(FINAL_START)?.parse::<u16>().ok()).filter(|t|*t<=crate::zombie::REVIVE_TICKS).min().unwrap_or(0);
 FinalDeath{left,start,cause:"minecraft:generic".into(),direct:None,causing:None,needs_pose:true}
}
fn final_pose(start:u16,elapsed:u16)->u16{if start>100{start.saturating_sub(elapsed).max(100)}else{start.saturating_add(elapsed).min(100)}}

fn timer_tag(t:u16)->String{format!("{TIMER_PREFIX}{t}")}
fn saved_timer(tags:&[String])->u16{
    tags.iter().filter_map(|tag|tag.strip_prefix(TIMER_PREFIX)?.parse::<u16>().ok())
        .filter(|t|*t>0 && *t<=crate::zombie::REVIVE_TICKS)
        .min().unwrap_or(crate::zombie::REVIVE_TICKS)
}
fn clear_down(host:&mut dyn ServerHost,e:EntityRef,t:u16)->bool{
    let restore=e.tags(host).unwrap_or_default().iter().any(|tag|tag==WAS_PAUSED);
    e.remove_tag(host,DOWN);
    e.remove_tag(host,&timer_tag(t));
    e.remove_tag(host,WAS_PAUSED);
    restore
}

#[derive(Default)]
pub struct RevivalBridge{active:Mutex<HashMap<EntityRef,(u16,bool)>>,finals:Mutex<HashMap<EntityRef,FinalDeath>>}

fn lives(host:&dyn ServerHost,e:EntityRef)->u8{
    e.tags(host).unwrap_or_default().iter()
        .find_map(|tag|tag.strip_prefix(LIVES_PREFIX)?.parse::<u8>().ok())
        .unwrap_or(crate::zombie::INITIAL_LIVES).min(crate::zombie::INITIAL_LIVES)
}

fn set_lives(host:&mut dyn ServerHost,e:EntityRef,n:u8){
    for i in 0..=crate::zombie::INITIAL_LIVES {e.remove_tag(host,&format!("{LIVES_PREFIX}{i}"));}
    e.add_tag(host,&format!("{LIVES_PREFIX}{n}"));
}

impl RevivalBridge {
    pub fn on_tracking(&self,host:&mut dyn ServerHost,event:&PlayerStartTrackingEvent<'_>){
        if event.kind!=KIND{return;}
        let Some(e)=host.entity(event.entity)else{return;};
        let Some(p)=host.player(event.player)else{return;};
        let remaining=self.finals.lock().unwrap().get(&e).map(|a|140-final_pose(a.start,100-a.left)).or_else(||self.active.lock().unwrap().get(&e).map(|v|v.0)).unwrap_or(0);
        crate::animation_sync::send_player(host,p,event.entity,remaining);
    }
    pub fn on_death(&self,host:&mut dyn ServerHost,event:&mut LivingDeathEvent<'_>)->Flow {
        if event.kind!=KIND{return Flow::Continue}
        let Some(entity)=host.entity(event.entity) else {return Flow::Continue};
        let Some(mob)=host.mob(entity) else{return Flow::Continue};
        let tags=entity.tags(host).unwrap_or_default();
        if tags.iter().any(|t|t==FINALIZING)||event.source.damage_type=="minecraft:out_of_world"{
            self.active.lock().unwrap().remove(&entity);self.finals.lock().unwrap().remove(&entity);return Flow::Continue;
        }
        if tags.iter().any(|t|t==FINAL){let _=mob.living().set_health(host,1.);return Flow::Cancel;}
        let _=crate::rewards::credit(host,entity,event.source.causing);let fire=entity.is_on_fire(host).unwrap_or(false);
        let bypass=matches!(event.source.damage_type,"minecraft:generic_kill"|"minecraft:in_fire"|"minecraft:on_fire"|"minecraft:lava");
        if fire||bypass||lives(host,entity)==0{
            let direct=(event.source.direct>0).then(||host.entity(event.source.direct as u32)).flatten();
            let causing=(event.source.causing>0).then(||host.entity(event.source.causing as u32)).flatten();
            if self.begin_final(host,entity,event.source.damage_type,direct,causing){return Flow::Cancel;}else{return Flow::Continue;}
        }
        if !mob.living().set_health(host,1.){return Flow::Continue}
        // Queued once, not every tick of every mob.
        let tags=entity.tags(host).unwrap_or_default();
        if !tags.iter().any(|tag|tag==DOWN){
            crate::rewards::extend(host,entity,i64::from(crate::zombie::REVIVE_TICKS));
            if mob.ai_paused(host)==Some(true) && (!tags.iter().any(|t|t==crate::slam_bridge::ACTIVE_TAG)||tags.iter().any(|t|t==crate::slam_bridge::PAUSED_TAG)){entity.add_tag(host,WAS_PAUSED);}
            entity.add_tag(host,&timer_tag(crate::zombie::REVIVE_TICKS));
            entity.add_tag(host,DOWN);
        }
        let t=saved_timer(&entity.tags(host).unwrap_or_default());
        self.active.lock().unwrap().entry(entity).or_insert((t,true));
        // Some engine paths hold the mob out here; retry on the next server tick.
        let _=mob.set_ai_paused(host,true);
        let _=entity.set_pose(host,Pose::Dying,false);
        Flow::Cancel
    }
    fn begin_final(&self,host:&mut dyn ServerHost,e:EntityRef,cause:&str,direct:Option<EntityRef>,causing:Option<EntityRef>)->bool{
        let Some(mob)=host.mob(e)else{return false;};if !mob.living().set_health(host,1.){return false;}
        let tags=e.tags(host).unwrap_or_default();
        let _=crate::rewards::credit(host,e,0);crate::rewards::extend(host,e,100);
        let old=self.active.lock().unwrap().remove(&e);let start=old.map(|(t,_)|140-t).unwrap_or(0);
        if let Some((t,_))=old{e.remove_tag(host,&timer_tag(t));}
        if !tags.iter().any(|t|t==DOWN)&&mob.ai_paused(host)==Some(true)&&(!tags.iter().any(|t|t==crate::slam_bridge::ACTIVE_TAG)||tags.iter().any(|t|t==crate::slam_bridge::PAUSED_TAG)){e.add_tag(host,WAS_PAUSED);}
        set_lives(host,e,0);e.add_tag(host,DOWN);e.add_tag(host,FINAL);e.add_tag(host,&final_timer(100));e.add_tag(host,&final_start(start));
        let _=mob.set_ai_paused(host,true);let _=e.set_pose(host,Pose::Dying,false);
        self.finals.lock().unwrap().entry(e).or_insert(FinalDeath{left:100,start,cause:cause.into(),direct,causing,needs_pose:true});true
    }
    fn tick_finals(&self,host:&mut dyn ServerHost){
        let entries:Vec<_>=self.finals.lock().unwrap().iter().map(|(e,a)|(*e,a.clone())).collect();
        for(e,mut a)in entries{
            match host.entity_residency(e){EntityResidency::Gone=>{self.finals.lock().unwrap().remove(&e);continue;}EntityResidency::InPlace=>{},_=>continue}
            let Some(mob)=host.mob(e)else{continue;};if a.needs_pose{let _=mob.set_ai_paused(host,true);let _=e.set_pose(host,Pose::Dying,false);}
            if a.needs_pose||a.left%10==0{crate::animation_sync::broadcast(host,e,140-final_pose(a.start,100-a.left));}
            if a.left>1{
                let next=final_timer(a.left-1);
                if e.add_tag(host,&next)||e.tags(host).unwrap_or_default().contains(&next){e.remove_tag(host,&final_timer(a.left));a.left-=1;a.needs_pose=false;self.finals.lock().unwrap().insert(e,a);}
                continue;
            }
            // Let the engine handle its ordinary death/loot/XP path once, preserving known attacker handles.
            // Horizon may keep the vanilla corpse for 20 additional ticks; no public deathTime setter.
            self.finals.lock().unwrap().remove(&e);e.add_tag(host,FINALIZING);e.remove_tag(host,FINAL);e.remove_tag(host,&final_timer(1));e.remove_tag(host,&final_start(a.start));e.remove_tag(host,DOWN);e.remove_tag(host,WAS_PAUSED);
            crate::animation_sync::broadcast(host,e,0);let _=e.set_damage_cooldown_time(host,0);
            let causing=a.causing.or_else(||crate::rewards::credit(host,e,0).and_then(|u|host.player(u)).map(|p|p.entity()));let result=e.hurt(host,&a.cause,1000.,a.direct,causing);
            if result!=Some(true){let _=e.set_damage_cooldown_time(host,0);let _=e.hurt(host,"minecraft:generic_kill",1000.,None,None);}
            // If the engine refused both hurt paths, retry normal death next tick instead of freezing forever.
            if e.is_alive(host)==Some(true){e.remove_tag(host,FINALIZING);e.add_tag(host,DOWN);e.add_tag(host,FINAL);e.add_tag(host,&final_timer(1));e.add_tag(host,&final_start(a.start));a.left=1;self.finals.lock().unwrap().insert(e,a);}
        }
    }
    pub fn on_join(&self,host:&mut dyn ServerHost,event:&mut EntityJoinLevelEvent<'_>)->Flow{
        if event.kind==KIND{
            if let Some(e)=host.entity(event.entity){
                let tags=e.tags(host).unwrap_or_default();
                if tags.iter().any(|tag|tag==FINAL){self.finals.lock().unwrap().entry(e).or_insert_with(||read_final(&tags));}
                else if tags.iter().any(|tag|tag==DOWN){
                    let t=saved_timer(&tags);
                    self.active.lock().unwrap().entry(e).or_insert((t,true));
                }
            }
        }
        Flow::Continue
    }
    pub fn tick(&self,host:&mut dyn ServerHost,event:&mut ServerTickEvent<'_>){
        if !matches!(event.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}
        self.tick_finals(host);
        let entries:Vec<_>=self.active.lock().unwrap().iter().map(|(e,t)|(*e,*t)).collect();
        for (e,(t,needs_pose)) in entries{
            match host.entity_residency(e){
                EntityResidency::Gone=>{self.active.lock().unwrap().remove(&e);continue;}
                EntityResidency::InPlace=>{}
                _=>continue,
            }
            let Some(mob)=host.mob(e) else {continue};
            if e.is_on_fire(host).unwrap_or(false){
                // Keep the original death phase and postpone loot until the final countdown completes.
                let _=self.begin_final(host,e,"minecraft:on_fire",None,None);
                continue;
            }
            if needs_pose {
                let _=mob.set_ai_paused(host,true);
                let _=e.set_pose(host,Pose::Dying,false);
            }
            if needs_pose||t%20==0{crate::animation_sync::broadcast(host,e,t);}
            if t>1{
                // Persist the countdown, not a wall-clock deadline: unloaded mobs do not tick.
                // Add first so a failed write never discards the last persisted timer.
                let next=timer_tag(t-1);
                if e.add_tag(host,&next) || e.tags(host).unwrap_or_default().contains(&next){
                    e.remove_tag(host,&timer_tag(t));
                    if let Some(state)=self.active.lock().unwrap().get_mut(&e){*state=(t-1,false);}
                }
                continue;
            }
            let hp=mob.living().max_health(host).unwrap_or(150.)*crate::zombie::REVIVAL_HEALTH_FRACTION;
            if mob.living().set_health(host,hp){
                let n=lives(host,e).saturating_sub(1);
                set_lives(host,e,n);
                let restore=clear_down(host,e,t);
                crate::animation_sync::broadcast(host,e,0);
                let _=mob.set_ai_paused(host,restore);
                let _=e.set_pose(host,Pose::Standing,false);
                self.active.lock().unwrap().remove(&e);
            }
        }
    }
}


#[cfg(test)]
mod persistence_tests{
    use super::*;
    #[test]fn final_pose_ticks(){assert_eq!(final_pose(0,20),20);assert_eq!(final_pose(125,5),120);assert_eq!(final_pose(125,100),100);assert_eq!(read_final(&["mm_horizon_final_timer_45".into(),"mm_horizon_final_pose_12".into()]).left,45);}
    #[test]fn restores_remaining_ticks_and_rejects_invalid_tags(){
        assert_eq!(saved_timer(&["mm_horizon_timer_37".into()]),37);
        assert_eq!(saved_timer(&["mm_horizon_timer_0".into(),"mm_horizon_timer_999".into()]),crate::zombie::REVIVE_TICKS);
        assert_eq!(saved_timer(&["mm_horizon_timer_40".into(),"mm_horizon_timer_39".into()]),39);
    }
}


