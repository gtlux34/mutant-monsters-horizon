//! Model and locomotion port of upstream AGPL MutantSnowGolemModel.
use mod_api::*;
use std::{f32::consts::PI,sync::OnceLock};
pub struct SnowGolemRenderer;
pub const KIND:&str="mutantmonsters:mutant_snow_golem";
static BODY:OnceLock<ModelPart>=OnceLock::new();
static PUMPKIN:OnceLock<ModelPart>=OnceLock::new();
fn build(head_only:bool)->ModelPart{
 let mut m=MeshDefinition::new();let r=m.root();
 let p=m.add_or_replace_child(r,"pelvis",CubeListBuilder::create(),PartPose::offset(0.,13.5,5.));
 let a=m.add_or_replace_child(p,"abdomen",CubeListBuilder::create().tex_offs(0,32).add_box([-5.,-8.,-4.],[10.,8.,8.]),PartPose::offset_and_rotation(0.,0.,0.,PI/24.,0.,0.));
 let c=m.add_or_replace_child(a,"chest",CubeListBuilder::create().tex_offs(24,36).add_box([-8.,-12.,-6.],[16.,12.,12.]),PartPose::offset_and_rotation(0.,-6.,0.,PI/24.,0.,0.));
 let h=m.add_or_replace_child(c,"head",CubeListBuilder::create(),PartPose::offset_and_rotation(0.,-12.,-2.,-PI/12.,0.,0.));
 let inner=m.add_or_replace_child(h,"inner_head",CubeListBuilder::create().tex_offs(0,0).add_box_with([-4.,-8.,-4.],[8.,8.,8.],CubeDeformation::new(0.5)),PartPose::offset(0.,0.,0.));
 m.add_or_replace_child(inner,"head_core",CubeListBuilder::create().tex_offs(64,0).add_box([-4.,-8.,-4.],[8.,8.,8.]).tex_offs(80,46).add_box_with([-4.,-8.,-4.],[8.,8.,8.],CubeDeformation::new(-0.5)),PartPose::offset(0.,0.,0.));
 for(side,s)in [("right",-1.),("left",1.)]{
 let arm=m.add_or_replace_child(c,&format!("{side}_arm"),CubeListBuilder::create(),PartPose::offset_and_rotation(s*9.,-11.,0.,-PI/10.,0.,0.));
 let i=m.add_or_replace_child(arm,"inner",CubeListBuilder::create().tex_offs(68,16).add_box([-2.5,0.,-2.5],[5.,10.,5.]),PartPose::offset_and_rotation(0.,0.,0.,0.,-s*PI/6.,-s*PI/6.));
 let lo=m.add_or_replace_child(i,"lower",CubeListBuilder::create(),PartPose::offset_and_rotation(0.,10.,0.,0.,s*PI/6.,s*PI/12.));
 m.add_or_replace_child(lo,"inner",CubeListBuilder::create().tex_offs(96,0).add_box([-3.,0.,-3.],[6.,12.,6.]),PartPose::offset_and_rotation(0.,0.,0.,-PI/6.,0.,0.));
 let leg=m.add_or_replace_child(p,&format!("{side}_leg"),CubeListBuilder::create(),PartPose::offset_and_rotation(s*4.,-1.,-3.,-PI/5.,0.,0.));
 let i=m.add_or_replace_child(leg,"inner",CubeListBuilder::create().tex_offs(88,18).add_box([-3.,0.,-3.],[6.,8.,6.]),PartPose::offset_and_rotation(0.,0.,0.,0.,0.,-s*PI/6.));
 let lo=m.add_or_replace_child(i,"lower",CubeListBuilder::create(),PartPose::offset_and_rotation(s,6.,0.,0.,0.,s*PI/6.));
 m.add_or_replace_child(lo,"inner",CubeListBuilder::create().tex_offs(88,32).add_box([-3.,0.,-3.],[6.,8.,6.]),PartPose::offset_and_rotation(0.,0.,0.,2.*PI/9.,0.,0.));
 }
 let(mut w,mut h)=(128,64);if head_only{w=64;h=32;}
 LayerDefinition::create(m,w,h).bake_root()
}
fn pose(m:&mut ModelPart,e:&EntityRenderState){
 let Some(l)=e.living.as_ref()else{return;};let (_,t)=crate::snow_golem::read(e.id);let t=if t==0{0.}else{t as f32+e.partial};let w=(l.walk_animation_pos*0.45).sin()*l.walk_animation_speed*if t>0.{1.-(t/4.).clamp(0.,1.)}else{1.};let b=(e.age*0.11).sin();
 let Some(p)=m.get_child_mut("pelvis")else{return;};p.y+=w.abs()*1.5;
 for(side,s,phase)in [("right",-1.,0.),("left",1.,2.*PI)]{if let Some(leg)=p.get_child_mut(&format!("{side}_leg")){leg.x_rot+=(((l.walk_animation_pos-0.5+phase)*0.45).cos()+0.5)*l.walk_animation_speed*1.1;if let Some(i)=leg.get_child_mut("inner").and_then(|i|i.get_child_mut("lower")).and_then(|i|i.get_child_mut("inner")){i.x_rot-=s*w*0.2;}}}
 let Some(a)=p.get_child_mut("abdomen")else{return;};a.x_rot+=l.walk_animation_speed*0.2;
 let (abd,chest,swing,spread)=if t<=0.{(0.,0.,0.,0.)}else if t<7.{let x=(t/7.*PI/2.).sin();(-x*0.2,-x*0.4,-x*1.6,x*0.8)}else if t<10.{let x=((t-7.)/3.*PI/2.).cos();(-x*0.4+0.2,-x*0.6+0.2,-x*0.8-0.8,0.8)}else if t<14.{(0.2,0.2,-0.8,0.8)}else{let x=((t-14.)/6.*PI/2.).cos().max(0.);(x*0.2,x*0.2,-x*0.8,x*0.8)};a.x_rot+=abd;let Some(c)=a.get_child_mut("chest")else{return;};c.x_rot-=b*0.01;c.y_rot-=w*0.1;c.x_rot+=chest;
 for(side,s)in [("right",-1.),("left",1.)]{if let Some(arm)=c.get_child_mut(&format!("{side}_arm")){arm.z_rot-=s*b*0.03;arm.x_rot+=s*w*0.6+swing;arm.z_rot-=s*spread;if let Some(i)=arm.get_child_mut("inner").and_then(|i|i.get_child_mut("lower")).and_then(|i|i.get_child_mut("inner")){i.x_rot+=s*w*0.2;}}}
 if let Some(h)=c.get_child_mut("head"){h.x_rot-=l.walk_animation_speed*0.2;if let Some(i)=h.get_child_mut("inner_head"){i.x_rot+=l.x_rot.to_radians()-b*0.01;i.y_rot+=l.y_rot.to_radians();}}
}
fn draw_faces(d:&mut dyn BlockEntityDrawContext,faces:&[ModelPolygon],tex:&str,tint:u32)->Result<(),String>{for b in faces.chunks(36){let part=ModelPart::new(b.to_vec(),Vec::new(),PartPose::offset(0.,0.,0.));if !d.model_part(&part,tex,tint){return Err(format!("Missing texture {tex}"));}}Ok(())}
// Exact upstream MutantSnowGolemHeldBlockLayer transforms, applied to animated right hand.
// Scale grows from 0 to .8 by launch tick 7, instead of a fixed floating cube.
fn transform(d:&mut dyn BlockEntityDrawContext,p:PartPose){d.translate([p.x/16.,p.y/16.,p.z/16.]);d.rotate_about([0.,0.,1.],p.z_rot.to_degrees(),[0.;3]);d.rotate_about([0.,1.,0.],p.y_rot.to_degrees(),[0.;3]);d.rotate_about([1.,0.,0.],p.x_rot.to_degrees(),[0.;3]);d.scale([p.x_scale,p.y_scale,p.z_scale]);}
fn held_ice(d:&mut dyn BlockEntityDrawContext,m:&ModelPart,time:f32){if !(0.0..7.).contains(&time)||time==0.{return;}let Some(k)=crate::snow_golem::ice()else{return;};d.push();d.translate([0.4,0.,0.]);let mut p=m;transform(d,p.store_pose());for name in ["pelvis","abdomen","chest","right_arm","inner","lower","inner"]{let Some(q)=p.get_child(name)else{d.pop();return;};p=q;transform(d,p.store_pose());}let scale=(time/7.).min(0.8);d.translate([0.,0.9,0.]);d.scale([-scale,-scale,scale]);d.translate([-0.5,-0.5,0.5]);d.rotate_about([0.,1.,0.],90.,[0.;3]);let _=d.block(k,&[]);d.pop();}
impl EntityRenderer for SnowGolemRenderer{fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
 let Some(l)=e.living.as_ref()else{return Err("Missing living state".into());};let mut m=BODY.get_or_init(||build(false)).clone();pose(&mut m,e);d.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);d.scale([l.scale,-l.scale,-l.scale]);d.translate([0.,-1.501,0.]);
 let mut faces=Vec::new();crate::skeleton_renderer::faces(&m,&mut Vec::new(),&mut faces);draw_faces(d,&faces,"mutantmonsters:entity/mutant_snow_golem/mutant_snow_golem",0xFFFFFF)?;
 let (head,t)=crate::snow_golem::read(e.id);if t>0{held_ice(d,&m,t as f32+e.partial);}if !head{return Ok(());}let mut pm=PUMPKIN.get_or_init(||build(true)).clone();pose(&mut pm,e);let mut path=Vec::new();let mut p=&pm;for n in ["pelvis","abdomen","chest","head","inner_head"]{path.push(p.store_pose());let Some(next)=p.get_child(n)else{return Ok(());};p=next;}
 let mut outer=p.clone();if let Some(core)=outer.get_child_mut("head_core"){core.visible=false;}let mut pf=Vec::new();crate::skeleton_renderer::faces(&outer,&mut path,&mut pf);draw_faces(d,&pf,"mutantmonsters:entity/mutant_snow_golem/jack_o_lantern",0xFFFFFF)?;
 let green=((0.8+0.05*(e.age*0.15).cos()).max(0.)*255.)as u32;let blue=((0.15+0.2*(e.age*0.1).cos()).max(0.)*255.)as u32;d.unlit(true);let _=draw_faces(d,&faces,"mutantmonsters:entity/mutant_snow_golem/glow",0xFF0000|(green<<8)|blue);d.unlit(false);Ok(())
}}
#[cfg(test)]mod tests{use super::*;#[test]fn head_and_four_limbs(){let m=build(false);let p=m.get_child("pelvis").unwrap();assert!(p.get_child("right_leg").is_some()&&p.get_child("left_leg").is_some());let c=p.get_child("abdomen").unwrap().get_child("chest").unwrap();assert!(c.get_child("right_arm").is_some()&&c.get_child("left_arm").is_some());assert!(c.get_child("head").unwrap().get_child("inner_head").unwrap().get_child("head_core").is_some());}}



