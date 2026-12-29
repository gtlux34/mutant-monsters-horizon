//! Skeleton body parts: temporary neutral carriers until general entity spawning is supported.
//! The distinct type IDs keep rendering stateless and ensure no vanilla entity is modified.
use mod_api::*;
use std::{sync::{Arc,Mutex,OnceLock},collections::HashMap,f32::consts::PI};
const AGE:&str="mm_bone_age_";
const SETTLED:&str="mm_bone_settled";
#[derive(Clone,Copy)]pub struct Part{kind:&'static str,item:&'static str,shape:u8,mirror:bool,count:u8}
pub const PARTS:[Part;12]=[
 Part{kind:"mutantmonsters:body_part_pelvis",item:"mutantmonsters:mutant_skeleton_pelvis",shape:0,mirror:false,count:1},
 Part{kind:"mutantmonsters:body_part_rib_left",item:"mutantmonsters:mutant_skeleton_rib",shape:1,mirror:false,count:3},
 Part{kind:"mutantmonsters:body_part_rib_right",item:"mutantmonsters:mutant_skeleton_rib",shape:1,mirror:true,count:3},
 Part{kind:"mutantmonsters:body_part_head",item:"mutantmonsters:mutant_skeleton_skull",shape:2,mirror:false,count:1},
 Part{kind:"mutantmonsters:body_part_limb_left",item:"mutantmonsters:mutant_skeleton_limb",shape:3,mirror:true,count:2},
 Part{kind:"mutantmonsters:body_part_limb_right",item:"mutantmonsters:mutant_skeleton_limb",shape:3,mirror:false,count:2},
 Part{kind:"mutantmonsters:body_part_forearm_left",item:"mutantmonsters:mutant_skeleton_limb",shape:4,mirror:true,count:1},
 Part{kind:"mutantmonsters:body_part_forearm_right",item:"mutantmonsters:mutant_skeleton_limb",shape:4,mirror:false,count:1},
 Part{kind:"mutantmonsters:body_part_foreleg_left",item:"mutantmonsters:mutant_skeleton_limb",shape:5,mirror:true,count:1},
 Part{kind:"mutantmonsters:body_part_foreleg_right",item:"mutantmonsters:mutant_skeleton_limb",shape:5,mirror:false,count:1},
 Part{kind:"mutantmonsters:body_part_shoulder_left",item:"mutantmonsters:mutant_skeleton_shoulder_pad",shape:6,mirror:true,count:1},
 Part{kind:"mutantmonsters:body_part_shoulder_right",item:"mutantmonsters:mutant_skeleton_shoulder_pad",shape:6,mirror:false,count:1},
];
fn find(k:&str)->Option<Part>{PARTS.iter().find(|p|p.kind==k).copied()}
pub fn is_bone(k:&str)->bool{find(k).is_some()}
#[derive(Default)]pub struct BodyParts{known:Mutex<HashMap<u32,EntityRef>>}
fn silent(h:&mut dyn ServerHost,e:EntityRef){if let Some(m)=h.mob(e){let _=m.stop(h);let _=m.set_ai_paused(h,true);let _=m.set_persistence_required(h);}let _=e.set_silent(h,true);let _=e.set_invulnerable(h,true);}
pub fn scatter(h:&mut dyn ServerHost,level:LevelRef,e:EntityRef,p:[f64;3]){let mut rng=(e.id()as u64)^level.game_time(h).unwrap_or(0)as u64;let n=|r:&mut u64|crate::combat::attack_rand(r,10001)as f64/10000.;for info in PARTS{for _ in 0..info.count{let pos=[p[0],p[1]+3.2*(0.25+n(&mut rng)*0.5),p[2]];
 if let Some(b)=level.spawn_mob(h,info.kind,pos,SpawnReason::MobSummoned){silent(h,b);b.add_tag(h,&format!("{AGE}6000"));if let Some(u)=e.known_uuid(h){b.add_tag(h,&format!("mm_bone_owner_{u:032x}"));}if let Some(f)=e.fire_ticks(h){let _=b.set_remaining_fire_ticks(h,f);}if n(&mut rng)<0.5{b.add_tag(h,"mm_bone_left_spin");}if n(&mut rng)<0.5{b.add_tag(h,"mm_bone_reverse_spin");}let yaw=(n(&mut rng)*360.)as f32;let pitch=(n(&mut rng)*360.)as f32;let _=b.set_rotation(h,yaw,pitch);let _=b.set_velocity(h,[n(&mut rng)*1.6-0.8,n(&mut rng)*0.25+0.1,n(&mut rng)*1.6-0.8]);}}}}
impl BodyParts{
 pub fn join(&self,h:&mut dyn ServerHost,ev:&EntityJoinLevelEvent<'_>){if is_bone(ev.kind){if let Some(e)=h.entity(ev.entity){self.known.lock().unwrap().insert(e.id(),e);silent(h,e);}}}
 pub fn leave(&self,ev:&EntityLeaveLevelEvent<'_>){if is_bone(ev.kind){self.known.lock().unwrap().remove(&ev.entity);}}
 pub fn interact(&self,side:HostSide,ev:&EntityInteractEvent<'_>)->Option<InteractionResult>{let part=find(ev.kind)?;let h=match side{HostSide::Client(_)=>return Some(InteractionResult::Success),HostSide::Server(h)=>h};if ev.hand!=Hand::Main{return Some(InteractionResult::Consume);}let e=h.entity(ev.entity as u32)?;let l=e.level(h)?;let p=e.position(h)?;
 let drops=l.game_rule(h,"minecraft:entity_drops").ok().flatten().or_else(||l.game_rule(h,"entity_drops").ok().flatten());
 if !matches!(drops,Some(GameRuleValue::Bool(false))){let item=h.item_key(&Identifier::parse(part.item).ok()?)?;let stack=ItemStack::new(item,1)?;if !matches!(l.spawn_item(h,p[0],p[1],p[2],stack,0),Ok(Some(_))){return Some(InteractionResult::Fail);}}
 let _=e.discard(h);Some(InteractionResult::SuccessServer)}
 pub fn tick(&self,h:&mut dyn ServerHost,ev:&ServerTickEvent<'_>){if !matches!(ev.phase,ServerTickPhase::ServerTickEnd{world_running:true}){return;}let entries:Vec<_>=self.known.lock().unwrap().values().copied().collect();for e in entries{if !matches!(h.entity_residency(e),EntityResidency::InPlace){continue;}let Some(l)=e.level(h)else{continue;};let tags=e.tags(h).unwrap_or_default();
 let grounded=e.on_ground(h)==Some(true);if !tags.iter().any(|s|s==SETTLED)&&grounded{e.add_tag(h,SETTLED);}
  else if !grounded{if tags.iter().any(|t|t==SETTLED){e.remove_tag(h,SETTLED);}let a=e.rotation(h).unwrap_or([0.,0.]);let y=if tags.iter().any(|t|t=="mm_bone_left_spin"){-10.}else{10.};let x=if tags.iter().any(|t|t=="mm_bone_reverse_spin"){-15.}else{15.};let _=e.set_rotation(h,(a[0]+y)%360.,(a[1]+x)%360.);
  if let Some(p)=e.position(h){let near=l.entities_in(h,[p[0]-0.35,p[1],p[2]-0.35],[p[0]+0.35,p[1]+0.7,p[2]+0.35]).unwrap_or_default();let owner=tags.iter().find_map(|t|u128::from_str_radix(t.strip_prefix("mm_bone_owner_")?,16).ok()).and_then(|u|l.entity_by_uuid(h,EntityUuid(u))).unwrap_or(e);let mut rng=(e.id()as u64)^l.game_time(h).unwrap_or(0)as u64;
   for target in near{if target==e||target==owner||h.living(target).is_none(){continue;}let kind=target.kind(h).map(|k|k.id(h)).unwrap_or_default();if is_bone(&kind)||kind==crate::skeleton_bridge::KIND{continue;}let damage=4.+crate::combat::attack_rand(&mut rng,4)as f32;if target.hurt(h,"minecraft:thrown",damage,Some(e),Some(owner))==Some(true){if let Some(f)=e.fire_ticks(h){if f>0{let _=target.set_remaining_fire_ticks(h,f);}}}}
  }
 }
 if l.game_time(h).unwrap_or(0)%20==0{if let Some(age)=tags.iter().find_map(|s|s.strip_prefix(AGE)?.parse::<u32>().ok()){if grounded&&age<=20{let _=e.discard(h);}else{let next=if grounded{age-20}else{(age+20).min(6000)};if next!=age&&e.add_tag(h,&format!("{AGE}{next}")){e.remove_tag(h,&format!("{AGE}{age}"));}}}}
 }}
}
struct BoneRenderer{part:Part,mesh:OnceLock<ModelPart>}
fn mesh(part:Part)->ModelPart{let mut m=MeshDefinition::new();let r=m.root();let mir=part.mirror;
 match part.shape{
 0=>{m.add_or_replace_child(r,"pelvis",CubeListBuilder::create().tex_offs(0,16).add_box([-4.,-3.,-3.],[8.,6.,6.]),PartPose::offset(0.,0.,0.));}
 1=>{let s=if mir{1.}else{-1.};let x=if mir{-6.}else{0.};let x2=if mir{0.}else{-6.};let root=m.add_or_replace_child(r,"rib",CubeListBuilder::create().tex_offs(32,12).set_mirror(mir).add_box_with([x,-2.,-2.],[6.,2.,2.],CubeDeformation::new(0.25)),PartPose::offset_and_rotation(0.,0.,0.,0.,s*PI/4.5,0.));let b=m.add_or_replace_child(root,"middle",CubeListBuilder::create().tex_offs(32,12).set_mirror(!mir).add_box_with([x2,-2.,-2.],[6.,2.,2.],CubeDeformation::new(0.2)),PartPose::offset_and_rotation(s*0.5,0.,0.,0.,s*PI/3.,0.));m.add_or_replace_child(b,"tip",CubeListBuilder::create().tex_offs(32,12).set_mirror(mir).add_box_with([x2,-2.,-2.],[6.,2.,2.],CubeDeformation::new(0.15)),PartPose::offset_and_rotation(s*6.4,0.,0.,0.,s*PI/3.5,0.));}
 2=>{let head=m.add_or_replace_child(r,"head",CubeListBuilder::create().tex_offs(0,0).add_box_with([-4.,-4.,-4.],[8.,8.,8.],CubeDeformation::new(0.4)),PartPose::offset(0.,0.,0.));m.add_or_replace_child(head,"jaw",CubeListBuilder::create().tex_offs(72,0).add_box_with([-4.,-3.,-8.],[8.,3.,8.],CubeDeformation::new(0.7)),PartPose::offset_and_rotation(0.,3.8,3.7,PI/32.,0.,0.));}
 3=>{m.add_or_replace_child(r,"limb",CubeListBuilder::create().tex_offs(0,28).set_mirror(mir).add_box([-2.,-6.,-2.],[4.,12.,4.]),PartPose::offset(0.,0.,0.));}
 4=>{m.add_or_replace_child(r,"forearm",CubeListBuilder::create().tex_offs(16,28).set_mirror(mir).add_box_with([-2.,-7.,-2.],[4.,14.,4.],CubeDeformation::new(-0.01)),PartPose::offset(0.,0.,0.));}
 5=>{m.add_or_replace_child(r,"foreleg",CubeListBuilder::create().tex_offs(32,28).set_mirror(mir).add_box([-2.,-6.,-2.],[4.,12.,4.]),PartPose::offset(0.,0.,0.));}
 _=>{m.add_or_replace_child(r,"shoulder",CubeListBuilder::create().tex_offs(28,16).set_mirror(mir).add_box([-4.,-1.5,-3.],[8.,3.,6.]),PartPose::offset(0.,0.,0.));}
 }LayerDefinition::create(m,128,128).bake_root()}
impl EntityRenderer for BoneRenderer{fn submit(&self,e:&EntityRenderState,draw:&mut dyn BlockEntityDrawContext)->Result<(),String>{draw.translate([0.,0.24,0.]);draw.rotate_about([0.,1.,0.],e.yaw,[0.;3]);draw.rotate_about([1.,0.,0.],e.pitch,[0.;3]);draw.scale([1.2,-1.2,-1.2]);if !draw.model_part(self.mesh.get_or_init(||mesh(self.part)),"mutantmonsters:entity/mutant_skeleton",0xFFFFFF){return Err("Missing original bone texture".into());}Ok(())}}
pub fn register_renderers(ev:&mut RegisterEntityRenderersEvent<'_>){for p in PARTS{ev.renderers.register(p.kind.into(),Arc::new(BoneRenderer{part:p,mesh:OnceLock::new()}));}}
#[cfg(test)]mod tests{use super::*;#[test]fn eighteen_original_parts(){assert_eq!(PARTS.iter().map(|p|p.count as usize).sum::<usize>(),18);}}


