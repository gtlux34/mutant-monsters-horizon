//! Persistent original minion egg entity. Carrying, explosion acceleration and taming on hatch follow.
use mod_api::*;use std::{collections::HashMap,sync::{Mutex,OnceLock}};
pub const KIND:&str="mutantmonsters:creeper_minion_egg";const CHARGED:&str="mm_horizon_egg_charged";const OWNER:&str="mm_horizon_egg_owner_";const AGE:&str="mm_horizon_egg_age_";
// General entity spawning is not working on this pinned SDK. A paused neutral carrier is an interim compatibility fallback.
pub fn spawn(host:&mut dyn ServerHost,level:LevelRef,pos:[f64;3],owner:u128,charged:bool)->Option<EntityRef>{
 let e=level.spawn_mob(host,KIND,pos,SpawnReason::MobSummoned)?;if let Some(m)=host.mob(e){let _=m.stop(host);let _=m.set_ai_paused(host,true);}e.add_tag(host,&format!("{OWNER}{owner:032x}"));if charged{e.add_tag(host,CHARGED);}let mut rng=owner as u64^(e.id()as u64);let age=(60+crate::combat::attack_rand(&mut rng,40))*1200;e.add_tag(host,&format!("{AGE}{age}"));Some(e)
}
#[derive(Default)]pub struct EggBridge{known:Mutex<HashMap<u32,EntityRef>>,accelerate:Mutex<HashMap<u32,u32>>,hurt:Mutex<HashMap<u32,u64>>}
impl EggBridge{
 pub fn join(&self,host:&mut dyn ServerHost,event:&EntityJoinLevelEvent<'_>){if event.kind!=KIND{return;}if let Some(e)=host.entity(event.entity){self.known.lock().unwrap().insert(event.entity,e);if let Some(m)=host.mob(e){let _=m.stop(host);let _=m.set_ai_paused(host,true);}}}
 pub fn leave(&self,event:&EntityLeaveLevelEvent<'_>){if event.kind==KIND{self.known.lock().unwrap().remove(&event.entity);self.hurt.lock().unwrap().remove(&event.entity);self.accelerate.lock().unwrap().remove(&event.entity);}}
 pub fn tracking(&self,host:&mut dyn ServerHost,event:&PlayerStartTrackingEvent<'_>){if event.kind==KIND{if let Some(p)=host.player(event.player){let charged=host.entity(event.entity).and_then(|e|e.tags(host)).unwrap_or_default().iter().any(|t|t==CHARGED);crate::creeper_visual::send(host,p,event.entity,charged,0,0);}}}
 pub fn incoming(&self,event:&LivingIncomingDamageEvent)->Option<Flow>{if event.kind!=KIND{return None;}if matches!(event.source.damage_type,"minecraft:explosion"|"minecraft:player_explosion"|"mutantmonsters:mutant_creeper_blast"|"mutantmonsters:creeper_minion_blast") {let amount=(event.container.new_damage().max(0.)*80.)as u32;let mut a=self.accelerate.lock().unwrap();let x=a.entry(event.entity as u32).or_default();*x=x.saturating_add(amount);return Some(Flow::Cancel);}None}
 pub fn damaged(&self,event:&LivingDamagePostEvent){if event.kind==KIND&&event.container.health_damage()>0.{self.hurt.lock().unwrap().insert(event.entity as u32,u64::MAX);}}
 pub fn death(&self,h:&mut dyn ServerHost,event:&LivingDeathEvent)->Flow{if event.kind!=KIND||event.source.damage_type=="minecraft:out_of_world"{return Flow::Continue;}let Some(e)=h.entity(event.entity)else{return Flow::Continue;};let(Some(l),Some(q))=(e.level(h),e.position(h))else{return Flow::Continue;};if self.known.lock().unwrap().remove(&e.id()).is_none(){return Flow::Continue;}let charged=e.tags(h).unwrap_or_default().iter().any(|s|s==CHARGED);let mut rng=e.id()as u64^l.game_time(h).unwrap_or(0) as u64;if charged{let _=l.explode(h,Some(e),q,2.,false,ExplosionInteraction::Tnt,ExplosionSettings::default());}let drops=l.game_rule(h,"minecraft:entity_drops").ok().flatten().or_else(||l.game_rule(h,"minecraft:mob_drops").ok().flatten());if !matches!(drops,Some(GameRuleValue::Bool(false))){let (id,count)=egg_drop(charged,&mut rng);if let Some(k)=h.item_key(&Identifier::parse(id).unwrap()){if let Some(st)=ItemStack::new(k,count){let _=l.spawn_item(h,q[0],q[1],q[2],st,0);}}}self.known.lock().unwrap().remove(&e.id());self.hurt.lock().unwrap().remove(&e.id());self.accelerate.lock().unwrap().remove(&e.id());let _=e.discard(h);Flow::Cancel}
 pub fn tick(&self,host:&mut dyn ServerHost,event:&ServerTickEvent<'_>){if !matches!(event.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}let eggs:Vec<_>=self.known.lock().unwrap().values().copied().collect();for e in eggs{if !matches!(host.entity_residency(e),EntityResidency::InPlace){continue;}if let Some(m)=host.mob(e){if m.ai_paused(host)!=Some(true){let _=m.stop(host);let _=m.set_ai_paused(host,true);}}let Some(level)=e.level(host)else{continue;};let now=level.game_time(host).unwrap_or(0)as u64;let accel=self.accelerate.lock().unwrap().remove(&e.id()).unwrap_or(0);let mut hurt=self.hurt.lock().unwrap();if hurt.get(&e.id())==Some(&u64::MAX){hurt.insert(e.id(),now);}let last=hurt.get(&e.id()).copied().unwrap_or(0);drop(hurt);if now%20==0&&now.saturating_sub(last)>80{if let Some(a)=host.living(e){if a.health(host).unwrap_or(8.)<8.{let _=a.heal(host,1.);}}}if now%20!=0&&accel==0{continue;}
  let tags=e.tags(host).unwrap_or_default();if let Some(age)=tags.iter().find_map(|s|s.strip_prefix(AGE)?.parse::<u32>().ok()){
   let forced=tags.iter().any(|t|t=="mm_horizon_test_hatch");
   let elapsed=if now%20==0{20u32}else{0};let step=elapsed.saturating_add(accel);if age>step&&!forced{let next=format!("{AGE}{}",age-step);if e.add_tag(host,&next){e.remove_tag(host,&format!("{AGE}{age}"));}}
   else{
     let owner=tags.iter().find_map(|t|u128::from_str_radix(t.strip_prefix(OWNER)?,16).ok());
     let charged=tags.iter().any(|t|t==CHARGED);
     if let (Some(owner),Some(pos))=(owner,e.position(host)){
       let close=level.entity_by_uuid(host,EntityUuid(owner)).and_then(|o|o.position(host)).map(|q|(q[0]-pos[0]).powi(2)+(q[1]-pos[1]).powi(2)+(q[2]-pos[2]).powi(2)<=4096.).unwrap_or(false)&&host.player(owner).is_some();
       if close{if let Some(pet)=crate::minion_bridge::spawn_pet(host,level,pos,owner,charged){let _=pet;let _=e.play_sound(host,"mutantmonsters:entity.creeper_minion_egg.hatch",1.,1.);let _=e.discard(host);continue;}}
     }
     if e.add_tag(host,&format!("{AGE}1200")){if age!=1200{e.remove_tag(host,&format!("{AGE}{age}"));}}e.remove_tag(host,"mm_horizon_test_hatch");
   }
  }
  crate::creeper_visual::broadcast(host,e,tags.iter().any(|t|t==CHARGED),0,0);
 }}
}
fn egg_drop(charged:bool,rng:&mut u64)->(&'static str,u32){if charged||crate::combat::attack_rand(rng,3)==0{(crate::creeper_shard::ITEM,1)}else{("minecraft:gunpowder",5+crate::combat::attack_rand(rng,6))}}
#[cfg(test)]mod tests{use super::*;#[test]fn charged_always_shard_and_normal_valid(){for i in 0..100{let mut r=i;assert_eq!(egg_drop(true,&mut r),(crate::creeper_shard::ITEM,1));let (id,n)=egg_drop(false,&mut r);assert!(if id==crate::creeper_shard::ITEM{n==1}else{id=="minecraft:gunpowder"&&(5..=10).contains(&n)});}}}
pub struct EggRenderer;static MODEL:OnceLock<ModelPart>=OnceLock::new();
fn model()->ModelPart{let mut m=MeshDefinition::new();let r=m.root();let cubes=CubeListBuilder::create().tex_offs(0,0).add_box([-2.,1.,-2.],[4.,1.,4.]).add_box([-3.,-3.,-3.],[6.,4.,6.]).add_box([-1.,-6.,-1.],[2.,1.,2.]).add_box([-2.,-5.,-2.],[4.,2.,4.]);m.add_or_replace_child(r,"egg",cubes,PartPose::offset(0.,22.,0.));LayerDefinition::create(m,64,32).bake_root()}
impl EntityRenderer for EggRenderer{fn submit(&self,e:&EntityRenderState,draw:&mut dyn BlockEntityDrawContext)->Result<(),String>{draw.rotate_about([0.,1.,0.],-e.yaw,[0.;3]);draw.scale([1.5,-1.5,-1.5]);draw.translate([0.,-1.5,0.]);if !draw.model_part(MODEL.get_or_init(model),"mutantmonsters:entity/creeper_minion_egg",0xFFFFFF){return Err("Missing original egg sprite".into());}Ok(())}}


