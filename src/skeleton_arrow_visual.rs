//! The original Mutant Arrow mesh, applied only to our marked native projectiles.
//! Other mods' and vanilla arrows use the unchanged renderer.
use mod_api::*;
use std::{collections::HashMap,sync::{Arc,Mutex,OnceLock},f32::consts::PI};
const CHANNEL:&str="mutantmonsters:mutant_arrow_visual";
static STATE:OnceLock<Mutex<HashMap<u32,(f32,f32,u16)>>>=OnceLock::new();
static MODEL:OnceLock<ModelPart>=OnceLock::new();
fn states()->&'static Mutex<HashMap<u32,(f32,f32,u16)>>{STATE.get_or_init(||Mutex::new(HashMap::new()))}
struct Handler;
impl IPayloadHandler for Handler{fn handle(&self,p:PayloadBytes,_:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{
 if p.0.len()!=13||p.0[4]>1{return Err(PayloadHandleError::Failed("Invalid mutant arrow state".into()));}
 let id=u32::from_be_bytes(p.0[0..4].try_into().unwrap());let yaw=f32::from_be_bytes(p.0[5..9].try_into().unwrap());let pitch=f32::from_be_bytes(p.0[9..13].try_into().unwrap());if !yaw.is_finite()||!pitch.is_finite(){return Err(PayloadHandleError::Failed("Invalid mutant arrow angles".into()));}
 let mut s=states().lock().unwrap();if p.0[4]==1{s.insert(id,(yaw,pitch,220));}else{s.remove(&id);}Ok(())
}}
pub fn register(r:&mut dyn Registrar){r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(CHANNEL.into()),Some(Arc::new(Handler)));}
pub fn send(h:&mut dyn ServerHost,p:PlayerRef,id:u32,angle:Option<(f32,f32)>){let mut b=id.to_be_bytes().to_vec();b.push(angle.is_some()as u8);let(y,x)=angle.unwrap_or((0.,0.));b.extend(y.to_be_bytes());b.extend(x.to_be_bytes());let _=p.send_payload(h,&PayloadId(CHANNEL.into()),PayloadBytes(b));}
pub fn angle(h:&dyn ServerHost,e:EntityRef)->Option<(f32,f32)>{let v=e.velocity(h)?;if v.iter().any(|x|!x.is_finite())||v[0].hypot(v[1]).hypot(v[2])<1e-6{return None;}Some(((180.+v[0].atan2(v[2]).to_degrees())as f32,(v[1].atan2(v[0].hypot(v[2])).to_degrees())as f32))}
pub fn report(h:&mut dyn ServerHost,e:EntityRef){let a=angle(h,e);if let Some(ps)=e.trackers(h){for p in ps{send(h,p,e.id(),a);}}}
pub fn tick(h:&dyn ClientHost){if h.is_paused(){return;}states().lock().unwrap().retain(|_,(_,_,left)|{*left=left.saturating_sub(1);*left>0});}
pub fn clear(){states().lock().unwrap().clear();}
fn model()->ModelPart{
 let mut m=MeshDefinition::new();let r=m.root();let s=m.add_or_replace_child(r,"stick",CubeListBuilder::create().tex_offs(0,0).add_box([-0.5,-0.5,-13.],[1.,1.,26.]),PartPose::offset(0.,24.,0.));
 m.add_or_replace_child(s,"point1",CubeListBuilder::create().tex_offs(0,0).add_box_with([-3.,-0.5,0.],[3.,1.,1.],CubeDeformation::new(0.25)),PartPose::offset_and_rotation(0.,0.,-12.,0.,PI/4.,0.));
 m.add_or_replace_child(s,"point2",CubeListBuilder::create().tex_offs(0,0).add_box_with([0.,-0.5,0.],[3.,1.,1.],CubeDeformation::new(0.251)),PartPose::offset_and_rotation(0.,0.,-12.,0.,-PI/4.,0.));
 m.add_or_replace_child(s,"point3",CubeListBuilder::create().tex_offs(0,2).add_box_with([-0.5,-3.,0.],[1.,3.,1.],CubeDeformation::new(0.25)),PartPose::offset_and_rotation(0.,0.,-13.,-PI/4.,0.,0.));
 m.add_or_replace_child(s,"point4",CubeListBuilder::create().tex_offs(0,2).add_box_with([-0.5,0.,0.],[1.,3.,1.],CubeDeformation::new(0.251)),PartPose::offset_and_rotation(0.,0.,-13.,PI/4.,0.,0.));
 LayerDefinition::create(m,64,32).bake_root()
}
pub fn render(event:&mut RenderNonLivingPreEvent<'_>)->Flow{if event.kind!="minecraft:arrow"{return Flow::Continue;}let Some((yaw,pitch,_))=states().lock().unwrap().get(&event.entity.id).copied()else{return Flow::Continue;};
 // Match original renderer's model space using its centered shaft. Use exact
 // velocity-derived angles instead of vanilla arrow interpolation convention.
 event.draw.translate([0.,-2.35,0.5]);event.draw.rotate_about([0.,1.,0.],yaw,[0.;3]);event.draw.rotate_about([1.,0.,0.],pitch,[0.;3]);event.draw.scale([1.2,1.2,1.2]);
 if event.draw.model_part(MODEL.get_or_init(model),"mutantmonsters:entity/mutant_arrow",0xFFFFFF){Flow::Cancel}else{Flow::Continue}
}
