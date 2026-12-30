//! Spider Pig model, adapted from upstream AGPL SpiderPigModel.
//! Six articulated legs, layered pig body and original 1.2 renderer scale.
use mod_api::*;use std::{f32::consts::{PI,TAU},sync::OnceLock};
pub const KIND:&str="mutantmonsters:spider_pig";pub struct SpiderPigRenderer;static BODY:OnceLock<ModelPart>=OnceLock::new();
static CACHE:crate::kept_geometry::Cache=crate::kept_geometry::Cache::new();
pub fn prepare_kept(h:&mut dyn ClientHost){CACHE.initialize(h,"mutantmonsters:kept_spider_pig",BODY.get_or_init(build));}
pub(crate) fn build()->ModelPart{
 let mut m=MeshDefinition::new();let r=m.root();
 let b=m.add_or_replace_child(r,"base",CubeListBuilder::create(),PartPose::offset(0.,14.5,-2.));
 let body=m.add_or_replace_child(b,"body",CubeListBuilder::create().tex_offs(32,0).add_box([-3.,-3.,0.],[6.,6.,10.]).tex_offs(44,16).add_box_with([-5.,-5.,-4.],[10.,8.,12.],CubeDeformation::new(-0.6)),PartPose::offset_and_rotation(0.,0.,0.,-PI/60.,0.,0.));
 let u=m.add_or_replace_child(body,"upper_body",CubeListBuilder::create(),PartPose::offset_and_rotation(0.,-1.,1.5,PI/8.,0.,0.));
 m.add_or_replace_child(u,"inner_body",CubeListBuilder::create().tex_offs(64,0).add_box([-3.5,-3.5,-9.],[7.,7.,9.]),PartPose::offset(0.,0.,0.));
 m.add_or_replace_child(body,"rear_body",CubeListBuilder::create().tex_offs(0,16).add_box([-5.,-4.5,0.],[10.,9.,12.]),PartPose::offset_and_rotation(0.,0.,7.,TAU/11.,0.,0.));
 let head=m.add_or_replace_child(u,"head",CubeListBuilder::create(),PartPose::offset_and_rotation(0.,0.,-8.,-PI/8.,0.,0.));
 let hi=m.add_or_replace_child(head,"inner_head",CubeListBuilder::create().tex_offs(0,0).add_box([-4.,-4.,-8.],[8.,8.,8.]),PartPose::offset(0.,0.,0.));
 m.add_or_replace_child(hi,"nose",CubeListBuilder::create().tex_offs(24,0).add_box([-2.,0.,-9.],[4.,3.,1.]),PartPose::offset(0.,0.,0.));
 for(side,s)in [("right",-1.),("left",1.)]{
 for(name,z,yaw,bend)in [("front",-5.,PI/3.,TAU/3.),("mid",-3.,PI/10.,2.0399954)]{
 let leg=m.add_or_replace_child(u,&format!("{side}_{name}_leg"),CubeListBuilder::create(),PartPose::offset_and_rotation(s*3.5,0.,z,-0.34033922,s*yaw,0.));
 let i=m.add_or_replace_child(leg,"inner",CubeListBuilder::create().tex_offs(0,37).add_box([-1.,0.,-1.],[2.,12.,2.]),PartPose::offset_and_rotation(0.,0.,0.,0.,0.,-s*bend));
 m.add_or_replace_child(i,"lower",CubeListBuilder::create().tex_offs(8,37).add_box([-1.,0.,-1.],[2.,16.,2.]),PartPose::offset_and_rotation(0.,12.,s*0.1,0.,0.,s*1.6534699));
 }
 let leg=m.add_or_replace_child(body,&format!("{side}_hind_leg"),CubeListBuilder::create().tex_offs(if s<0.{16}else{32},37).set_mirror(s>0.).add_box_with([-2.,0.,-2.],[4.,4.,4.],CubeDeformation::new(-0.1)),PartPose::offset_and_rotation(s*2.5,2.,7.,-PI/8.,0.,-s*PI/8.));
 m.add_or_replace_child(leg,"lower",CubeListBuilder::create().tex_offs(16,45).set_mirror(s>0.).add_box_with([-2.,0.,-2.],[4.,4.,4.],CubeDeformation::new(0.1)),PartPose::offset_and_rotation(0.,3.,0.,TAU/11.,0.,s*PI/8.));
 }
 LayerDefinition::create(m,128,64).bake_root()
}
fn pose(m:&mut ModelPart,e:&EntityRenderState,attack:f32){
 let Some(l)=e.living.as_ref()else{return;};let speed=l.walk_animation_speed;let x=l.walk_animation_pos*0.9;let w=x.sin()*speed;let b=(e.age*0.2).sin();let a=(attack.clamp(0.,1.)*PI).sin();
 let Some(body)=m.get_child_mut("base").and_then(|b|b.get_child_mut("body"))else{return;};body.x_rot-=w*PI/20.;
 if let Some(rear)=body.get_child_mut("rear_body"){rear.x_rot-=b*0.015+a;}
 for(side,phase)in [("right",-0.9),("left",0.3)]{if let Some(leg)=body.get_child_mut(&format!("{side}_hind_leg")){leg.x_rot-=((x+phase).sin()*speed)*PI/5.;leg.x_rot+=PI/12.*speed;}}
 let Some(u)=body.get_child_mut("upper_body")else{return;};u.x_rot+=b*0.005-a*PI/2.5;
 if let Some(h)=u.get_child_mut("head"){h.x_rot+=b*0.02+w*PI/20.+a*PI/3.;if let Some(i)=h.get_child_mut("inner_head"){i.x_rot+=l.x_rot.to_radians();i.y_rot+=l.y_rot.to_radians();}}
 for(side,s,front,mid)in [("right",-1.,0.3,-0.3),("left",1.,0.9,-0.9)]{for(name,phase,angle,step)in [("front",front,PI/8.,PI/12.),("mid",mid,TAU/7.,PI/8.)]{if let Some(i)=u.get_child_mut(&format!("{side}_{name}_leg")).and_then(|l|l.get_child_mut("inner")){let swing=(x+phase).sin()*speed;let lift=(x+phase+0.5).sin()*speed;i.z_rot+=s*swing*PI/6.;i.x_rot-=angle*speed;if name=="front"{i.z_rot-=s*a*PI/5.;}else{i.y_rot+=s*a*PI/2.5;}if let Some(low)=i.get_child_mut("lower"){low.z_rot-=s*(lift*PI/6.+step*speed);}}}}
}
fn draw(d:&mut dyn BlockEntityDrawContext,faces:&[ModelPolygon],tex:&str,hurt:bool)->Result<(),String>{for batch in faces.chunks(36){let part=ModelPart::new(batch.to_vec(),Vec::new(),PartPose::offset(0.,0.,0.));if !d.model_part_with_hurt_overlay(&part,tex,0xFFFFFF,hurt){return Err(format!("Missing {tex}"));}}Ok(())}
impl EntityRenderer for SpiderPigRenderer{
 fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
  let Some(l)=e.living.as_ref()else{return Err("Missing spider pig state".into());};
  let base=BODY.get_or_init(build);let mut m=CACHE.pose(base);let(saddle,attack)=crate::spider_pig::read(e.id);pose(&mut m,e,attack);
  d.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);let scale=1.2*l.scale*if l.is_baby{0.5}else{1.};d.scale([scale,-scale,-scale]);d.translate([0.,-1.501,0.]);
  let tex="mutantmonsters:entity/spider_pig";let mut flat=None;
  let make_flat=||{let mut f=Vec::new();crate::skeleton_renderer::faces_from(base,&m,&[],&mut f);f};
  if !CACHE.try_draw(d,&m,tex,0xFFFFFF,l.has_red_overlay){draw(d,flat.get_or_insert_with(make_flat),tex,l.has_red_overlay)?;}
  if saddle{let tex="mutantmonsters:entity/equipment/spider_pig_saddle/saddle";if !CACHE.try_draw(d,&m,tex,0xFFFFFF,l.has_red_overlay){let _=draw(d,flat.get_or_insert_with(make_flat),tex,l.has_red_overlay);}}
  Ok(())
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn six_legs_and_pig_head(){let model=build();let body=model.get_child("base").unwrap().get_child("body").unwrap();let upper=body.get_child("upper_body").unwrap();for side in ["left","right"]{assert!(body.get_child(&format!("{side}_hind_leg")).unwrap().get_child("lower").is_some());for k in ["front","mid"]{assert!(upper.get_child(&format!("{side}_{k}_leg")).unwrap().get_child("inner").unwrap().get_child("lower").is_some());}}assert!(upper.get_child("head").unwrap().get_child("inner_head").unwrap().get_child("nose").is_some());}}

