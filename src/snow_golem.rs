//! Mutant snow golem original 20-tick throw, owner, pumpkin and snowball healing.
//! Neutral engine carrier; specific AI and visuals are independent of the carrier type.
use mod_api::*;use std::{collections::HashMap,sync::{Arc,Mutex,OnceLock}};
pub const KIND:&str=crate::snow_golem_renderer::KIND;const OWNER:&str="mm_snow_owner_";const SHEARED:&str="mm_snow_sheared";const CH:&str="mutantmonsters:snow_golem";const FORCE:&str="mm_horizon_test_snow_throw";
static VIS:OnceLock<Mutex<HashMap<u32,(bool,u8)>>>=OnceLock::new();static HEART:OnceLock<ParticleKey>=OnceLock::new();static ICE:OnceLock<BlockKey>=OnceLock::new();
fn vis()->&'static Mutex<HashMap<u32,(bool,u8)>>{VIS.get_or_init(Default::default)}
struct Handler;impl IPayloadHandler for Handler{fn handle(&self,p:PayloadBytes,_:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{if p.0.len()!=6||p.0[4]>1||p.0[5]>20{return Err(PayloadHandleError::Failed("invalid golem state".into()));}let id=u32::from_be_bytes(p.0[..4].try_into().unwrap());vis().lock().unwrap().insert(id,(p.0[4]==1,p.0[5]));Ok(())}}
pub fn register(r:&mut dyn Registrar){r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(CH.into()),Some(Arc::new(Handler)));let _=HEART.set(r.particle_key("minecraft:heart"));}
pub fn read(id:u32)->(bool,u8){vis().lock().unwrap().get(&id).copied().unwrap_or((true,0))}
pub fn client_tick(h:&dyn ClientHost){if ICE.get().is_none(){if let Some(s)=h.block_state_id("minecraft:ice"){let _=ICE.set(s.block());}}if !h.is_paused(){for(_,t)in vis().lock().unwrap().values_mut(){if *t>0{*t=if *t>=20{0}else{*t+1};}}}}
pub fn clear(){vis().lock().unwrap().clear();}
pub fn ice()->Option<BlockKey>{ICE.get().copied()}
fn send(h:&mut dyn ServerHost,p:PlayerRef,id:u32,head:bool,t:u8){let mut b=id.to_be_bytes().to_vec();b.extend([head as u8,t]);let _=p.send_payload(h,&PayloadId(CH.into()),PayloadBytes(b));}
fn broadcast(h:&mut dyn ServerHost,e:EntityRef,head:bool,t:u8){if let Some(ps)=e.trackers(h){for p in ps{send(h,p,e.id(),head,t);}}}
fn owner(tags:&[String])->Option<u128>{tags.iter().find_map(|v|u128::from_str_radix(v.strip_prefix(OWNER)?,16).ok())}
fn d2(p:[f64;3],q:[f64;3])->f64{(p[0]-q[0]).powi(2)+(p[1]-q[1]).powi(2)+(p[2]-q[2]).powi(2)}
pub fn hostile(h:&mut dyn ServerHost,t:EntityRef,golem:EntityRef)->bool{
 if t==golem||t.is_alive(h)!=Some(true){return false;}let id=t.kind(h).map(|k|k.id(h)).unwrap_or_default();if matches!(id.as_str(),"minecraft:creeper"|"mutantmonsters:mutant_creeper"){return h.mob(t).and_then(|m|m.target(h)).map(|x|x.entity())==Some(golem);}
 if id==crate::minion_bridge::KIND{return !t.tags(h).unwrap_or_default().iter().any(|s|s==crate::minion_bridge::TAMED);}
 if matches!(id.as_str(),"mutantmonsters:mutant_zombie"|"mutantmonsters:mutant_skeleton"|"mutantmonsters:mutant_enderman"|"mutantmonsters:endersoul_clone"){return true;}
 matches!(id.as_str(),"minecraft:zombie"|"minecraft:husk"|"minecraft:drowned"|"minecraft:zombie_villager"|"minecraft:skeleton"|"minecraft:stray"|"minecraft:bogged"|"minecraft:parched"|"minecraft:spider"|"minecraft:cave_spider"|"minecraft:enderman"|"minecraft:endermite"|"minecraft:witch"|"minecraft:slime"|"minecraft:magma_cube"|"minecraft:silverfish"|"minecraft:phantom"|"minecraft:pillager"|"minecraft:vindicator"|"minecraft:evoker"|"minecraft:ravager"|"minecraft:vex"|"minecraft:blaze"|"minecraft:ghast"|"minecraft:guardian"|"minecraft:elder_guardian"|"minecraft:wither_skeleton"|"minecraft:hoglin"|"minecraft:zoglin"|"minecraft:shulker"|"minecraft:warden"|"minecraft:wither"|"minecraft:breeze"|"minecraft:creaking")
 ||h.mob(t).and_then(|m|m.target(h)).map(|x|x.entity())==Some(golem)
}
#[derive(Clone,Copy)]struct Golem{e:EntityRef,head:bool,owner:Option<u128>,t:u8,cooldown:u8,target:Option<u32>,rng:u64,init:bool}
#[derive(Default)]pub struct Golems{known:Mutex<HashMap<u32,Golem>>,snowballs:Mutex<HashMap<u32,EntityRef>>}
impl Golems{
 pub fn join(&self,h:&mut dyn ServerHost,ev:&EntityJoinLevelEvent){if ev.kind=="minecraft:snowball"{if let Some(e)=h.entity(ev.entity){self.snowballs.lock().unwrap().insert(ev.entity,e);}return;}if ev.kind!=KIND{return;}if let Some(e)=h.entity(ev.entity){let tags=e.tags(h).unwrap_or_default();self.known.lock().unwrap().insert(e.id(),Golem{e,head:!tags.iter().any(|t|t==SHEARED),owner:owner(&tags),t:0,cooldown:0,target:None,rng:e.id()as u64+971,init:false});}}
 pub fn leave(&self,ev:&EntityLeaveLevelEvent){if ev.kind==KIND{self.known.lock().unwrap().remove(&ev.entity);}else if ev.kind=="minecraft:snowball"{self.snowballs.lock().unwrap().remove(&ev.entity);}}
 pub fn tracking(&self,h:&mut dyn ServerHost,ev:&PlayerStartTrackingEvent){if ev.kind==KIND{if let(Some(p),Some(g))=(h.player(ev.player),self.known.lock().unwrap().get(&ev.entity).copied()){send(h,p,ev.entity,g.head,g.t);}}}
 pub fn stop_tracking(&self,h:&mut dyn ServerHost,ev:&PlayerStopTrackingEvent){if ev.kind==KIND{if let Some(p)=h.player(ev.player){send(h,p,ev.entity,true,0);}}}
 pub fn interact(&self,side:HostSide,ev:&EntityInteractEvent)->Option<InteractionResult>{if ev.kind!=KIND||ev.hand!=Hand::Main{return None;}let h=match side{HostSide::Client(h)=>{let k=ev.stack.map(|s|s.item().id(h)).unwrap_or_default();return if k.is_empty()||k=="minecraft:air"||k=="minecraft:shears"{Some(InteractionResult::Success)}else{None};},HostSide::Server(h)=>h};let e=h.entity(ev.entity as u32)?;let p=h.acting_player()?;let mut g=self.known.lock().unwrap().get(&e.id()).copied()?;let k=ev.stack.map(|s|s.item().id(h)).unwrap_or_default();
 if k=="minecraft:shears"&&g.head{let l=e.level(h)?;let q=e.position(h)?;let item=h.item_key(&Identifier::parse("minecraft:jack_o_lantern").ok()?)?;let stack=ItemStack::new(item,1)?;let slot=p.selected_slot(h)?as u32;let held=p.inventory_slots(h)?.into_iter().find(|(i,_)|*i==slot)?.1;let mut next=held.clone();next.set_damage(next.damage()+1);if p.is_creative(h)!=Some(true)&&p.set_inventory_slot(h,slot,if next.damage()>=238{None}else{Some(next)}).is_err(){return None;}if !matches!(l.spawn_item(h,q[0],q[1]+1.7,q[2],stack,0),Ok(Some(_))){if p.is_creative(h)!=Some(true){let _=p.set_inventory_slot(h,slot,Some(held));}return None;}g.head=false;e.add_tag(h,SHEARED);let _=e.play_sound(h,"minecraft:entity.snow_golem.shear",1.,1.);broadcast(h,e,false,g.t);self.known.lock().unwrap().insert(e.id(),g);return Some(InteractionResult::SuccessServer);}
 if (k.is_empty()||k=="minecraft:air")&&g.owner.is_none(){let u=p.uuid();g.owner=Some(u);e.add_tag(h,&format!("{OWNER}{u:032x}"));if let Some(m)=h.mob(e){let _=m.set_persistence_required(h);}if let(Some(l),Some(q),Some(k))=(e.level(h),e.position(h),HEART.get()){let _=l.send_particles(h,&ParticleOptions::simple(*k),None,[q[0],q[1]+1.8,q[2]],[0.5,0.4,0.5],0.04,7);}self.known.lock().unwrap().insert(e.id(),g);return Some(InteractionResult::SuccessServer);}None
 }
 pub fn impact(&self,h:&mut dyn ServerHost,ev:&ProjectileImpactEvent)->Flow{if ev.kind!="minecraft:snowball"{return Flow::Continue;}if let Some(e)=ev.entity.and_then(|id|h.entity(id)).filter(|e|self.known.lock().unwrap().contains_key(&e.id())){self.snowballs.lock().unwrap().remove(&ev.projectile);if let Some(l)=h.living(e){let _=l.heal(h,1.);}if let(Some(level),Some(q),Some(k))=(e.level(h),e.position(h),HEART.get()){let _=level.send_particles(h,&ParticleOptions::simple(*k),None,[q[0],q[1]+1.1,q[2]],[0.5,0.5,0.5],0.04,1);}if let Some(s)=h.entity(ev.projectile){let _=s.discard(h);}return Flow::Cancel;}Flow::Continue}
 fn sweep_snowballs(&self,h:&mut dyn ServerHost){let shots:Vec<_>=self.snowballs.lock().unwrap().values().copied().collect();let gs:Vec<_>=self.known.lock().unwrap().values().map(|g|g.e).collect();for ball in shots{
 if !matches!(h.entity_residency(ball),EntityResidency::InPlace){self.snowballs.lock().unwrap().remove(&ball.id());continue;}if gs.is_empty(){continue;}let(Some(l),Some(p),Some(v))=(ball.level(h),ball.position(h),ball.velocity(h))else{continue;};let end=[p[0]+v[0],p[1]+v[1],p[2]+v[2]];let mut best=(1.0,None);
 for g in gs.iter().copied(){if g.level(h)!=Some(l)||g.is_alive(h)!=Some(true){continue;}let Some(q)=g.position(h)else{continue;};let Some(d)=g.dimensions(h)else{continue;};let r=d[0]/2.+0.125;if let Some(t)=crate::ender_blocks::segment(p,v,[q[0]-r,q[1]-0.125,q[2]-r],[q[0]+r,q[1]+d[1]+0.125,q[2]+r]){if t<=best.0{best=(t,Some(g));}}}
 if let Some(g)=best.1{
 // The original wall ray only constrains golem intersections; a ball
 // whose segment meets no golem needs no extra wall ray at all.
 let wall=l.clip(h,p,end,ClipBlock::Collider,ClipFluid::None).filter(|b|!b.miss).map(|b|(b.location[0]-p[0]).hypot(b.location[1]-p[1]).hypot(b.location[2]-p[2])/v[0].hypot(v[1]).hypot(v[2]).max(1e-6)).unwrap_or(1.0);
 if !(best.0<=wall){continue;}
 let ts=l.entities_in(h,[p[0].min(end[0])-0.5,p[1].min(end[1])-0.5,p[2].min(end[2])-0.5],[p[0].max(end[0])+0.5,p[1].max(end[1])+0.5,p[2].max(end[2])+0.5]).unwrap_or_default();let mut blocked=false;for t in ts{if t==g||t==ball||h.living(t).is_none(){continue;}let(Some(q),Some(d))=(t.position(h),t.dimensions(h))else{continue;};let r=d[0]/2.+0.125;if crate::ender_blocks::segment(p,v,[q[0]-r,q[1]-0.125,q[2]-r],[q[0]+r,q[1]+d[1]+0.125,q[2]+r]).is_some_and(|t|t<best.0){blocked=true;break;}}if blocked{continue;}self.snowballs.lock().unwrap().remove(&ball.id());if let Some(a)=h.living(g){let _=a.heal(h,1.);}if let(Some(q),Some(k))=(g.position(h),HEART.get()){let _=l.send_particles(h,&ParticleOptions::simple(*k),None,[q[0],q[1]+1.1,q[2]],[0.5,0.5,0.5],0.04,1);}let _=ball.discard(h);}
 }}
 pub fn tick(&self,h:&mut dyn ServerHost,ev:&ServerTickEvent,blocks:&crate::ender_blocks::Blocks){if !matches!(ev.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}self.sweep_snowballs(h);let entries:Vec<_>=self.known.lock().unwrap().values().copied().collect();
 for mut g in entries{let e=g.e;if !matches!(h.entity_residency(e),EntityResidency::InPlace)||e.is_alive(h)!=Some(true){continue;}let(Some(m),Some(l),Some(p))=(h.mob(e),e.level(h),e.position(h))else{continue;};let tags=e.tags(h).unwrap_or_default();let force=tags.iter().any(|t|t==FORCE);if !g.init{g.init=true;broadcast(h,e,g.head,0);if m.ai_paused(h)!=Some(true){if let Some(goals)=m.target_goals(h){for x in goals{let _=m.remove_target_goal(h,x.id);}}}}
 if m.ai_paused(h)!=Some(true){crate::snow_golem_environment::tick(h,e,l,p,&mut g.rng);}g.cooldown=g.cooldown.saturating_sub(1);if force{e.remove_tag(h,FORCE);}
 if g.t>0{let _=m.stop(h);if let Some(t)=g.target.and_then(|id|h.entity(id)){if let Some(q)=t.position(h){let _=m.look_at(h,[q[0],q[1]+1.,q[2]]);if g.t==7&&hostile(h,t,e){broadcast(h,e,g.head,7);let start=[p[0],p[1]+2.855,p[2]];let dx=q[0]-start[0];let dz=q[2]-start[2];let dy=q[1]-start[1];let length=dx.hypot(dy).hypot(dz);let dy=dy+length*0.5;let length=dx.hypot(dy).hypot(dz).max(1e-6);let v=[dx/length*0.9,dy/length*0.9,dz/length*0.9];let _=blocks.launch(h,l,e,"minecraft:ice".into(),start,v,&mut g.rng);}}}g.t+=1;if g.t==10{broadcast(h,e,g.head,10);}if g.t>=20{g.t=0;g.cooldown=10;broadcast(h,e,g.head,0);}self.known.lock().unwrap().insert(e.id(),g);continue;}
 if force||m.ai_paused(h)!=Some(true)&&l.game_time(h).unwrap_or(0)%10==0{
 let ts=l.entities_in(h,[p[0]-12.,p[1]-6.,p[2]-12.],[p[0]+12.,p[1]+6.,p[2]+12.]).unwrap_or_default();let target=ts.into_iter().filter_map(|t|if hostile(h,t,e){t.position(h).map(|q|(t,d2(p,q),q))}else{None}).filter(|(_,d,_)|*d<=144.).min_by(|a,b|a.1.total_cmp(&b.1));
 if let Some((t,_,q))=target{if g.cooldown==0&&m.living().has_line_of_sight(h,t)==Some(true){g.target=Some(t.id());g.t=1;let _=m.stop(h);let _=m.look_at(h,[q[0],q[1]+1.,q[2]]);broadcast(h,e,g.head,1);}else if !force{let _=m.move_to(h,q,1.1);}}else if !force{if let Some(o)=g.owner.and_then(|u|l.entity_by_uuid(h,EntityUuid(u))).and_then(|o|o.position(h)){if d2(p,o)>64.{let _=m.move_to(h,o,1.1);}else if d2(p,o)<36.{let _=m.stop(h);}}}
 }self.known.lock().unwrap().insert(e.id(),g);
 }}
}





