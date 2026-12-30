//! Mutant Skeleton base geometry and locomotion, adapted from upstream AGPL source.
//! Combat animation and crossbow layer are separate pending milestones.
use mod_api::*;
use std::{f32::consts::PI,sync::OnceLock};
pub struct SkeletonRenderer;
static MODEL:OnceLock<ModelPart>=OnceLock::new();static CROSSBOW:OnceLock<ModelPart>=OnceLock::new();
static BODY_POSE:crate::kept_geometry::Cache=crate::kept_geometry::Cache::new();static BOW_POSE:crate::kept_geometry::Cache=crate::kept_geometry::Cache::new();
pub(crate) fn build()->ModelPart{
 let mut m=MeshDefinition::new();let root=m.root();
 let base=m.add_or_replace_child(root,"base",CubeListBuilder::create(),PartPose::offset(0.,3.,0.));
 let pelvis=m.add_or_replace_child(base,"pelvis",CubeListBuilder::create().tex_offs(0,16).add_box([-4.,-6.,-3.],[8.,6.,6.]),PartPose::offset_and_rotation(0.,0.,0.,-PI/10.,0.,0.));
 let mut middle=m.add_or_replace_child(pelvis,"waist",CubeListBuilder::create().tex_offs(32,0).add_box([-2.5,-8.,-2.],[5.,8.,4.]),PartPose::offset_and_rotation(0.,-5.,0.,PI/14.,0.,0.));
 for i in 0..3{let scale=if i==1{0.98}else{1.};middle=m.add_or_replace_child(middle,&format!("middle{}",i+1),CubeListBuilder::create().tex_offs(50,0).add_box_with([-2.5,-4.,-2.],[5.,4.,4.],CubeDeformation::new(0.5)),PartPose::offset_and_rotation(0.,if i==0{-7.}else{-5.},0.,PI/18.,0.,0.));
  for(side,sgn,first_mirror)in [("right",-1.,false),("left",1.,true)]{
   let x=if sgn<0.{-6.}else{0.};
   let rib1=m.add_or_replace_child(middle,&format!("{side}_rib1"),CubeListBuilder::create().tex_offs(32,12).set_mirror(first_mirror).add_box_with([x,-2.,-2.],[6.,2.,2.],CubeDeformation::new(0.25)),PartPose::offset_and_rotation(sgn*3.,-1.,1.75,0.,sgn*PI/4.5*scale,0.));
   let rib2=m.add_or_replace_child(rib1,"rib2",CubeListBuilder::create().tex_offs(32,12).set_mirror(!first_mirror).add_box_with([x,-2.,-2.],[6.,2.,2.],CubeDeformation::new(0.2)),PartPose::offset_and_rotation(sgn*6.5,0.,0.,0.,sgn*PI/3.*scale,0.));
   m.add_or_replace_child(rib2,"rib3",CubeListBuilder::create().tex_offs(32,12).set_mirror(first_mirror).add_box_with([x,-2.,-2.],[6.,2.,2.],CubeDeformation::new(0.15)),PartPose::offset_and_rotation(sgn*6.4,0.,0.,0.,sgn*PI/3.5*scale,0.));
  }
 }
 let neck=m.add_or_replace_child(middle,"neck",CubeListBuilder::create().tex_offs(64,0).add_box([-1.5,-4.,-1.5],[3.,4.,3.]),PartPose::offset_and_rotation(0.,-4.,0.,-PI/24.,0.,0.));
 let head=m.add_or_replace_child(neck,"head",CubeListBuilder::create(),PartPose::offset_and_rotation(0.,-4.,-1.,-PI/24.,0.,0.));
 let inner=m.add_or_replace_child(head,"inner_head",CubeListBuilder::create().tex_offs(0,0).add_box_with([-4.,-8.,-4.],[8.,8.,8.],CubeDeformation::new(0.4)),PartPose::offset(0.,0.,0.));
 m.add_or_replace_child(inner,"jaw",CubeListBuilder::create().tex_offs(72,0).add_box_with([-4.,-3.,-8.],[8.,3.,8.],CubeDeformation::new(0.7)),PartPose::offset_and_rotation(0.,-0.2,3.5,PI/32.,0.,0.));
 for(side,sgn,mir)in [("right",-1.,false),("left",1.,true)]{
  let sh=m.add_or_replace_child(middle,&format!("{side}_shoulder"),CubeListBuilder::create().tex_offs(28,16).set_mirror(mir).add_box([-4.,-3.,-3.],[8.,3.,6.]),PartPose::offset_and_rotation(sgn*7.,-3.,-1.,-PI/4.,0.,0.));
  let arm=m.add_or_replace_child(sh,"arm",CubeListBuilder::create(),PartPose::offset(sgn,-1.,0.));
  let ai=m.add_or_replace_child(arm,"inner",CubeListBuilder::create().tex_offs(0,28).add_box([-2.,0.,-2.],[4.,12.,4.]),PartPose::offset_and_rotation(0.,0.,0.,PI/6.,0.,-sgn*PI/10.));
  let lower=m.add_or_replace_child(ai,"lower",CubeListBuilder::create(),PartPose::offset(0.,11.,0.));
  m.add_or_replace_child(lower,"inner",CubeListBuilder::create().tex_offs(16,28).add_box_with([-2.,0.,-2.],[4.,14.,4.],CubeDeformation::new(-0.01)),PartPose::offset_and_rotation(0.,0.,0.,-PI/6.,0.,0.));
  let leg=m.add_or_replace_child(pelvis,&format!("{side}_leg"),CubeListBuilder::create(),PartPose::offset_and_rotation(sgn*2.5,-2.5,0.,PI/60.,0.,-sgn*PI/16.));
  let li=m.add_or_replace_child(leg,"inner",CubeListBuilder::create().tex_offs(0,28).add_box([-2.,0.,-2.],[4.,12.,4.]),PartPose::offset(0.,0.,0.));
  let ll=m.add_or_replace_child(li,"lower",CubeListBuilder::create(),PartPose::offset_and_rotation(0.,12.,0.,0.,0.,sgn*PI/24.));
  m.add_or_replace_child(ll,"inner",CubeListBuilder::create().tex_offs(32,28).add_box([-2.,0.,-2.],[4.,12.,4.]),PartPose::offset_and_rotation(0.,0.,0.,PI/10.,0.,0.));
 }
 LayerDefinition::create(m,128,128).bake_root()
}
// Original MutantCrossbowModel geometry (AGPL upstream bytecode at the pinned version).
pub(crate) fn crossbow()->ModelPart{
 let mut m=MeshDefinition::new();let r=m.root();
 let arm=m.add_or_replace_child(r,"arm_wear",CubeListBuilder::create().tex_offs(0,64).add_box_with([-2.,-3.,-2.],[4.,6.,4.],CubeDeformation::new(0.3)),PartPose::offset(0.,8.,0.));
 let middle=m.add_or_replace_child(arm,"middle",CubeListBuilder::create().tex_offs(16,64).add_box([-2.,-2.,-3.],[4.,4.,6.]),PartPose::offset(-3.5,0.,0.));
 for(name,sgn)in [("front",-1.),("back",1.)]{
  let z=if sgn<0.{-8.}else{0.};let rot=-sgn*PI/8.;
  let a=m.add_or_replace_child(middle,name,CubeListBuilder::create().tex_offs(36,64).add_box([-1.5,-1.5,-3.],[3.,3.,6.]),PartPose::offset_and_rotation(0.,0.6,sgn*4.,rot,0.,0.));
  let b=m.add_or_replace_child(a,"limb",CubeListBuilder::create().tex_offs(0,74).add_box([-1.,-1.,z],[2.,2.,8.]),PartPose::offset_and_rotation(0.,0.,sgn*2.,sgn*PI/5.,0.,0.));
  let c=m.add_or_replace_child(b,"tip",CubeListBuilder::create().tex_offs(20,74).add_box([-0.5,-0.5,z],[1.,1.,8.]),PartPose::offset_and_rotation(0.,0.,sgn*5.,sgn*PI/4.,0.,0.));
  m.add_or_replace_child(c,"rope",CubeListBuilder::create().tex_offs(0,84).add_box_with([-0.5,-0.5,if sgn<0.{0.}else{-15.}],[1.,1.,15.],CubeDeformation::new(-0.4)),PartPose::offset_and_rotation(0.,0.,sgn*6.,-(rot+sgn*PI/5.+sgn*PI/4.),0.,0.));
 }
 LayerDefinition::create(m,128,128).bake_root()
}
fn pose(m:&mut ModelPart,e:&EntityRenderState){
 let Some(l)=e.living.as_ref()else{return;};let (kind,t)=crate::skeleton_visual::read(e.id,e.partial);let walk=(l.walk_animation_pos*0.5).sin();let lower=(l.walk_animation_pos*0.5-1.1).sin();let speed=l.walk_animation_speed*if kind==0{1.}else{1.-(t/4.).clamp(0.,1.)};let breath=(e.age*0.1).sin();
 let Some(base)=m.get_child_mut("base")else{return;};base.y-=(-0.5+walk.abs())*speed;
 let Some(p)=base.get_child_mut("pelvis")else{return;};
 for(name,sgn)in [("right_leg",1.),("left_leg",-1.)]{if let Some(leg)=p.get_child_mut(name){leg.x_rot+=sgn*(sgn*0.2+walk)*speed;if let Some(inner)=leg.get_child_mut("inner").and_then(|i|i.get_child_mut("lower")).and_then(|lo|lo.get_child_mut("inner")){inner.x_rot+=sgn*(sgn*0.6+lower)*0.6*speed;}}}
 let Some(mut mid)=p.get_child_mut("waist")else{return;};let (turn,arm_y,arm_z,off_z)=if kind==1{if t<3.{let a=(t/3.*PI/2.).sin();(a*PI/16.,a*PI/10.,a*PI/4.,-a*PI/16.)}else if t<5.{let a=((t-3.)/2.*PI/2.).cos();(a*3.*PI/16.-PI/8.,a*2.7307692-2.41661,a*3.*PI/8.-PI/8.,-PI/16.)}else if t<8.{(-PI/8.,-PI/1.3,-PI/8.,-PI/16.)}else{let a=(((t-8.)/6.).clamp(0.,1.)*PI/2.).cos();(-a*PI/8.,-a*PI/1.3,-a*PI/8.,-a*PI/16.)}}else{(0.,0.,0.,0.)};let swell=if kind==2{if t<5.{(t/5.*PI/2.).sin()}else if t<12.{1.}else{(((t-12.)/8.).clamp(0.,1.)*PI/2.).cos()}}else{0.};
 for i in 1..=3 {let Some(next)=mid.get_child_mut(&format!("middle{i}"))else{return;};mid=next;mid.y_rot+=turn;if i==1{mid.y_rot-=walk*0.06*speed;}for(side,sgn)in [("right",1.),("left",-1.)]{if let Some(r)=mid.get_child_mut(&format!("{side}_rib1")){if kind==2{let scale=1.+swell*0.6;r.x_scale*=scale;r.y_scale*=scale;r.z_scale*=scale;r.y_rot+=sgn*swell*if t<6.{PI/10.}else{-PI/14.};}if let Some(r)=r.get_child_mut("rib2"){r.y_rot+=sgn*breath*0.02;}}}}
 for(side,sgn)in [("right",-1.),("left",1.)]{if let Some(a)=mid.get_child_mut(&format!("{side}_shoulder")).and_then(|s|s.get_child_mut("arm")){a.x_rot+=sgn*walk*0.9*speed;a.z_rot-=sgn*breath*0.025;if side=="right"{a.y_rot+=arm_y;a.z_rot+=arm_z;}else{a.z_rot+=off_z;}}}
 if let Some(h)=mid.get_child_mut("neck").and_then(|n|n.get_child_mut("head")){h.x_rot-=breath*0.02;if let Some(i)=h.get_child_mut("inner_head"){i.x_rot+=l.x_rot.to_radians();i.y_rot+=l.y_rot.to_radians();if let Some(j)=i.get_child_mut("jaw"){j.x_rot+=breath*0.04+0.04;}}}
}
// Original ranged attack phase transforms; the multi-shot reuses the draw and
// release keyframes with its own 10-tick leap windup and 14/17/20/24/28 timings.
fn ranged_pose(m:&mut ModelPart,e:&EntityRenderState){
 let(k,t)=crate::skeleton_visual::read(e.id,e.partial);if k<3{return;}let Some(l)=e.living.as_ref()else{return;};
 let mut crouch=0.;let mut spread=0.;
 let phase=if k==3{t}else if t<10.{crouch=(t/10.*PI/2.).sin();0.}else if t<12.{let a=(t-10.)/2.*PI/2.;crouch=a.cos();spread=a.sin();0.}else if t<14.{spread=1.;0.}else if t<17.{spread=((t-14.)/3.*PI/2.).cos();(t-14.)/3.*5.}else if t<20.{5.+(t-17.)/3.*7.}else if t<24.{12.+(t-20.)/4.*14.}else if t<28.{26.+t-24.}else{30.};
 // [outer yaw, outer roll, inner pitch, inner roll, lower pitch]
 let(mut right,mut left,mut turn)=([0.;5],[0.;5],0.);
 if phase<5.{let a=(phase/5.*PI/2.).sin();right=[-a*PI/2.,a*PI/16.,-a*PI/4.,0.,a*PI/7.];left=[a*PI/2.,-a*PI/16.,-a*PI/4.,-a*PI/8.,-a*PI/6.];}
 else if phase<12.{let a=(phase-5.)/7.*PI/2.;let d=a.cos();turn=a.sin();right=[-d*3.*PI/10.-PI/5.,-d*0.850848+PI/3.,d*PI/12.-PI/3.,0.,PI/7.];left=[d*3.*PI/10.+PI/5.,d*0.850848-PI/3.,d*7.*PI/12.-5.*PI/6.,-d*PI/8.,d*PI/30.-PI/5.];}
 else if phase<30.{let a=if phase<26.{1.}else{((phase-26.)/4.*PI/2.).cos()};turn=a;right=[-a*PI/5.,a*PI/3.,-a*PI/3.,0.,a*PI/7.];left=[a*PI/5.,-a*PI/3.,-a*5.*PI/6.,0.,-a*PI/5.];}
 right[1]-=spread*PI/14.;left[1]+=spread*PI/14.;
 let Some(base)=m.get_child_mut("base")else{return;};base.y+=crouch*3.5;let Some(p)=base.get_child_mut("pelvis")else{return;};
 for(side,sgn)in [("right",-1.),("left",1.)]{if let Some(leg)=p.get_child_mut(&format!("{side}_leg")){leg.x_rot-=crouch*PI/8.;leg.z_rot+=sgn*spread*PI/24.;if let Some(lo)=leg.get_child_mut("inner").and_then(|i|i.get_child_mut("lower")){lo.z_rot-=sgn*spread*PI/64.;if let Some(i)=lo.get_child_mut("inner"){i.x_rot+=crouch*PI/4.;}}}}
 let Some(mut mid)=p.get_child_mut("waist")else{return;};for i in 1..=3{let Some(n)=mid.get_child_mut(&format!("middle{i}"))else{return;};mid=n;mid.y_rot+=turn*(-PI/12.+l.y_rot.to_radians()/3.);mid.x_rot+=turn*l.x_rot.to_radians()/3.;if i==1{mid.x_rot+=crouch*PI/6.;}}
 for(side,a,sgn)in [("right",right,1.),("left",left,-1.)]{if let Some(arm)=mid.get_child_mut(&format!("{side}_shoulder")).and_then(|s|s.get_child_mut("arm")){arm.x_rot+=crouch*PI/6.;arm.y_rot+=a[0];arm.z_rot+=a[1]+sgn*crouch*PI/16.;if let Some(i)=arm.get_child_mut("inner"){i.x_rot+=a[2];i.z_rot+=a[3];if let Some(lo)=i.get_child_mut("lower"){lo.x_rot+=a[4];}}}}
 if let Some(head)=mid.get_child_mut("neck").and_then(|n|n.get_child_mut("head")){head.x_rot-=crouch*PI/4.;if let Some(i)=head.get_child_mut("inner_head"){i.y_rot+=turn*PI/4.;}}
}
fn bow_pose(m:&mut ModelPart,e:&EntityRenderState){
 let(k,t)=crate::skeleton_visual::read(e.id,e.partial);
 let (start,pull,fire)=if k==3{(5.,12.,26.)}else if k==4{(17.,20.,24.)}else{return;};
 let a=if t<start||t>=fire{0.}else if t<pull{(((t-start)/(pull-start))*PI/2.*0.4).sin()}else{(((t-(fire-1.)).clamp(0.,1.))*PI/2.).cos()};
 if let Some(mid)=m.get_child_mut("arm_wear").and_then(|x|x.get_child_mut("middle")){for(name,sgn)in [("front",-1.),("back",1.)]{if let Some(n)=mid.get_child_mut(name){n.x_rot+=sgn*a*PI/16.;let rot=n.x_rot;if let Some(limb)=n.get_child_mut("limb"){limb.x_rot+=sgn*a*PI/24.;let rot=rot+limb.x_rot;if let Some(tip)=limb.get_child_mut("tip"){let rot=rot+tip.x_rot;if let Some(rope)=tip.get_child_mut("rope"){rope.x_rot=-rot-sgn*a*PI/6.;}}}}}}
}
// Flatten into bounded face batches: deeply nested ModelPart wire payloads are refused
// by this nightly's native renderer. This keeps every original cuboid/UV and transform.
// Compile trig once per part per flatten, instead of once per vertex/normal/ancestor.
#[derive(Clone, Copy)]
struct FaceTransform { p: PartPose, x:(f32,f32), y:(f32,f32), z:(f32,f32) }
impl FaceTransform {
 fn new(p:PartPose)->Self { Self{x:p.x_rot.sin_cos(),y:p.y_rot.sin_cos(),z:p.z_rot.sin_cos(),p} }
 fn apply(&self,mut v:[f32;3],normal:bool)->[f32;3] {
  let p=&self.p;
  if !normal{v=[v[0]*p.x_scale,v[1]*p.y_scale,v[2]*p.z_scale];}
  let(s,c)=self.x;v=[v[0],v[1]*c-v[2]*s,v[1]*s+v[2]*c];
  let(s,c)=self.y;v=[v[0]*c+v[2]*s,v[1],-v[0]*s+v[2]*c];
  let(s,c)=self.z;v=[v[0]*c-v[1]*s,v[0]*s+v[1]*c,v[2]];
  if !normal{v=[v[0]+p.x,v[1]+p.y,v[2]+p.z];}v
 }
}
#[cfg(test)]
fn transform(mut v:[f32;3],p:&PartPose,normal:bool)->[f32;3]{
 if !normal{v=[v[0]*p.x_scale,v[1]*p.y_scale,v[2]*p.z_scale];}
 let(s,c)=p.x_rot.sin_cos();v=[v[0],v[1]*c-v[2]*s,v[1]*s+v[2]*c];
 let(s,c)=p.y_rot.sin_cos();v=[v[0]*c+v[2]*s,v[1],-v[0]*s+v[2]*c];
 let(s,c)=p.z_rot.sin_cos();v=[v[0]*c-v[1]*s,v[0]*s+v[1]*c,v[2]];
 if !normal{v=[v[0]+p.x,v[1]+p.y,v[2]+p.z];}v
}
pub(crate) fn hand_path(m:&ModelPart)->Option<Vec<PartPose>>{let mut p=m;let mut out=vec![p.store_pose()];for n in ["base","pelvis","waist","middle1","middle2","middle3","right_shoulder","arm","inner","lower","inner"]{p=p.get_child(n)?;out.push(p.store_pose());}Some(out)}
pub(crate) fn faces(part:&ModelPart,path:&mut Vec<PartPose>,out:&mut Vec<ModelPolygon>){
 faces_from(part,part,path,out);
}
// Geometry comes from an immutable base. Animation changes poses/visibility only.
pub(crate) fn faces_from(base:&ModelPart,posed:&ModelPart,path:&[PartPose],out:&mut Vec<ModelPolygon>){
 let mut compiled:Vec<_>=path.iter().copied().map(FaceTransform::new).collect();
 compiled_faces(base,posed,&mut compiled,out);
}
fn compiled_faces(base:&ModelPart,posed:&ModelPart,path:&mut Vec<FaceTransform>,out:&mut Vec<ModelPolygon>){
 if !posed.visible{return;}path.push(FaceTransform::new(posed.store_pose()));
 if !posed.skip_draw{for poly in &base.polygons{let mut q=*poly;for p in path.iter().rev(){for v in &mut q.vertices{v.pos=p.apply(v.pos,false);}q.normal=p.apply(q.normal,true);}out.push(q);}}
 let mut left=base.children();let mut right=posed.children();
 loop{match(left.next(),right.next()){(Some((n,g)),Some((n2,x)))=>{assert_eq!(n,n2,"static pose tree mismatch");compiled_faces(g,x,path,out);},(None,None)=>break,_=>panic!("static pose tree length mismatch")}}
 path.pop();
}
#[cfg(test)]
pub(crate) fn old_faces(part:&ModelPart,path:&mut Vec<PartPose>,out:&mut Vec<ModelPolygon>){
 if !part.visible{return;}path.push(part.store_pose());
 if !part.skip_draw{for poly in &part.polygons{let mut q=poly.clone();for p in path.iter().rev(){for v in &mut q.vertices{v.pos=transform(v.pos,p,false);}q.normal=transform(q.normal,p,true);}out.push(q);}}
 for(_,c)in part.children(){old_faces(c,path,out);}path.pop();
}
impl EntityRenderer for SkeletonRenderer{
 fn submit(&self,e:&EntityRenderState,draw:&mut dyn BlockEntityDrawContext)->Result<(),String>{let Some(l)=e.living.as_ref()else{return Err("Missing living state".into());};
 // The original shatters immediately and sets deathTime=19, leaving its
 // eighteen detached pieces rather than an intact corpse. The native host
 // exposes the render death timer but no write-side setter: hide the corpse
 // while its ordinary server-side death/loot cleanup finishes.
 if l.death_time>0.{return Ok(());}
 let base=MODEL.get_or_init(build);let mut m=BODY_POSE.pose(base);pose(&mut m,e);ranged_pose(&mut m,e);draw.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);draw.scale([l.scale,-l.scale,-l.scale]);draw.translate([0.,-1.501,0.]);if !BODY_POSE.try_draw(draw,&m,"mutantmonsters:entity/mutant_skeleton",0xFFFFFF,l.has_red_overlay){let mut polys=Vec::with_capacity(216);faces_from(base,&m,&[],&mut polys);for batch in polys.chunks(36){let part=ModelPart::new(batch.to_vec(),Vec::new(),PartPose::offset(0.,0.,0.));if !draw.model_part_with_hurt_overlay(&part,"mutantmonsters:entity/mutant_skeleton",0xFFFFFF,l.has_red_overlay){return Err("Original skeleton sprite missing".into());}}}if let Some(path)=hand_path(&m){let mut bow=Vec::with_capacity(54);let cb_base=CROSSBOW.get_or_init(crossbow);let mut cb=BOW_POSE.pose(cb_base);bow_pose(&mut cb,e);if !FLAT_BOW.try_draw(draw,cb_base,&cb,&path,"mutantmonsters:entity/mutant_crossbow"){faces_from(cb_base,&cb,&path,&mut bow);for batch in bow.chunks(36){let part=ModelPart::new(batch.to_vec(),Vec::new(),PartPose::offset(0.,0.,0.));if !draw.model_part(&part,"mutantmonsters:entity/mutant_crossbow",0xFFFFFF){return Err("Original crossbow sprite missing".into());}}}}Ok(())}
}
#[cfg(test)]mod tests{use super::*;#[test]fn full_skeleton_ribcage(){let root=build();let p=root.get_child("base").unwrap().get_child("pelvis").unwrap();let mut m=p.get_child("waist").unwrap();for i in 1..=3{m=m.get_child(&format!("middle{i}")).unwrap();for side in ["left","right"]{assert!(m.get_child(&format!("{side}_rib1")).unwrap().get_child("rib2").unwrap().get_child("rib3").is_some());}}assert!(m.get_child("neck").is_some());}}






#[cfg(test)]mod flatten_experiment{
 use super::*;
 use mod_api::wire::{Writer,Reader};
 use std::{hint::black_box,time::Instant};
 fn vary(p:&mut ModelPart,variant:usize,n:&mut usize){
  *n+=1;let i=*n;
  let a=(i as f32*0.3+variant as f32*0.7).sin();
  p.x+=a*2.;p.y-=a*3.;p.z+=a*0.7;p.x_rot+=a*0.5;p.y_rot-=a*0.9;p.z_rot+=a*0.4;
  p.x_scale*=0.8+a*0.15;p.y_scale*=1.1+a*0.11;p.z_scale*=1.2+a*0.12;
  if variant%3==1&&i%7==0{p.visible=false;}
  if variant%3==2&&i%4==0{p.skip_draw=true;}
  for(_,child)in p.children_mut(){vary(child,variant,n);}
 }
 fn flatten(m:&ModelPart,path:&[PartPose],old:bool)->Vec<ModelPolygon>{let mut out=Vec::new();let mut path=path.to_vec();if old{old_faces(m,&mut path,&mut out);}else{faces(m,&mut path,&mut out);}out}
 fn bits(p:&ModelPolygon)->Vec<u32>{p.vertices.iter().flat_map(|v|[v.pos[0].to_bits(),v.pos[1].to_bits(),v.pos[2].to_bits(),v.u.to_bits(),v.v.to_bits()]).chain(p.normal.iter().map(|f|f.to_bits())).collect()}
 fn cases()->Vec<(&'static str,ModelPart,Vec<PartPose>,usize)>{
  let m=build();let path=hand_path(&m).unwrap();
  vec![("Skeleton",m,vec![],1),("Crossbow",crossbow(),path,1),("Enderman body + eyes",crate::enderman_renderer::build(),vec![],2),("Spider Pig + saddle",crate::spider_pig_renderer::build(),vec![],2)]
 }
 #[test]fn identical_faces_across_models_and_poses(){
  for(name,base,path,_)in cases(){
   for v in 0..60{
    let mut m=base.clone();vary(&mut m,v,&mut 0);
    let mut pp=path.clone();for(i,p)in pp.iter_mut().enumerate(){p.x_rot+=v as f32*0.01*(i as f32+1.);p.x_scale*=0.9;p.y+=1.2;}
    let old=flatten(&m,&pp,true);let new=flatten(&m,&pp,false);let mut shape=crate::kept_geometry::Cache::new().pose(&base);vary(&mut shape,v,&mut 0);let mut split=Vec::new();faces_from(&base,&shape,&pp,&mut split);assert_eq!(old.len(),split.len());for(a,b)in old.iter().zip(split.iter()){assert_eq!(bits(a),bits(b),"shape-free {name}, variant {v}");}
    assert_eq!(old.len(),new.len(),"{name}, variant {v}");
    for(a,b)in old.iter().zip(new.iter()){assert_eq!(bits(a),bits(b),"{name}, variant {v}");}
   }
  }
 }
 fn collect(p:&ModelPart,out:&mut Vec<PartOverride>){out.push(PartOverride::new(out.len()as u32,p.store_pose(),p.visible));for(_,c)in p.children(){collect(c,out);}}
 fn wrap(m:ModelPart,path:&[PartPose])->ModelPart{path.iter().rev().fold(m,|m,p|ModelPart::new(vec![],vec![("attachment".into(),m)],*p))}
 fn legacy_wire(polys:&[ModelPolygon])->(usize,usize){
  let mut bytes=0;let mut calls=0;
  for batch in polys.chunks(36){
   let part=ModelPart::new(batch.to_vec(),Vec::new(),PartPose::offset(0.,0.,0.));
   let mut w=Writer::new();w.put(&part);w.put_str("mutantmonsters:entity/benchmark");w.put(&0xFFFFFFu32);
   assert!(w.error().is_none());let b=w.into_bytes();let mut r=Reader::new(&b);let _:ModelPart=r.take().unwrap();let _:String=r.take().unwrap();let _:u32=r.take().unwrap();bytes+=black_box(b.len());calls+=1;
  }(bytes,calls)
 }
 fn kept_wire(m:&ModelPart)->usize{
  let mut ops=Vec::new();collect(m,&mut ops);
  let mut w=Writer::new();w.put(&KeptModel::new(1,m.part_count()));w.put(&ops);w.put_str("mutantmonsters:entity/benchmark");w.put(&0xFFFFFFu32);
  assert!(w.error().is_none());let b=w.into_bytes();let mut r=Reader::new(&b);let _:KeptModel=r.take().unwrap();let _:Vec<PartOverride>=r.take().unwrap();let _:String=r.take().unwrap();let _:u32=r.take().unwrap();black_box(b.len())
 }
 #[test]fn wire_bytes(){
  for(name,base,path,layers)in cases(){
   let mut posed=base.clone();vary(&mut posed,0,&mut 0);
   let p=flatten(&posed,&path,true);let a=legacy_wire(&p);
   let kept=wrap(posed,&path);let b=kept_wire(&kept);let mut registration=Writer::new();registration.put(&kept);println!("register {name}: {:?}, {} bytes",registration.error(),registration.bytes().len());
   println!("{name}: parts={} faces={} layers={} wire={} B in {} calls; kept={} B in {} calls; {:.1}% smaller",kept.part_count(),p.len(),layers,a.0*layers,a.1*layers,b*layers,layers,100.*(1.-b as f64/a.0 as f64));
   assert!(b<a.0);
  }
 }
 #[test]#[ignore="native proxy, not game FPS"]fn timings(){
  let loops=1000;
  for(name,base,path,layers)in cases(){
   let mut posed=base.clone();vary(&mut posed,0,&mut 0);
   let p=flatten(&posed,&path,true);let kept=wrap(posed.clone(),&path);let mut old=[0.;5];let mut new=[0.;5];let mut wire=[0.;5];let mut kwire=[0.;5];
   for round in 0..5{
    let bench=|is_old|{let t=Instant::now();for _ in 0..loops{black_box(flatten(black_box(&posed),black_box(&path),is_old));}t.elapsed().as_secs_f64()*1e6/loops as f64};
    if round%2==0{old[round]=bench(true);new[round]=bench(false);}else{new[round]=bench(false);old[round]=bench(true);}
    let t=Instant::now();for _ in 0..loops{for _ in 0..layers{black_box(legacy_wire(&p));}}wire[round]=t.elapsed().as_secs_f64()*1e6/loops as f64;
    let t=Instant::now();for _ in 0..loops{for _ in 0..layers{black_box(kept_wire(&kept));}}kwire[round]=t.elapsed().as_secs_f64()*1e6/loops as f64;
   }
   for x in [&mut old,&mut new,&mut wire,&mut kwire]{x.sort_by(f64::total_cmp);}
   println!("{name}: flatten old {:.3} us cache {:.3} us | wire tree {:.3} us kept {:.3} us (median of 5x{loops} native draws)",old[2],new[2],wire[2],kwire[2]);
  }
 }
}


// Shallow retained geometry, preserving the original hierarchy in the guest pose tree.
// A positive uniform scale and rotation can be composed without shear. Nonuniform
// or non-finite input returns None so the exact legacy per-vertex path remains available.
#[derive(Clone, Copy)]
struct WorldPose { axes:[[f32;3];3], origin:[f32;3], scale:f32 }
impl WorldPose {
 fn identity()->Self{Self{axes:[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]],origin:[0.;3],scale:1.}}
 fn rotate(&self,v:[f32;3])->[f32;3]{std::array::from_fn(|i|self.axes[0][i]*v[0]+self.axes[1][i]*v[1]+self.axes[2][i]*v[2])}
 fn then(self,p:PartPose)->Option<Self>{
  if !p.is_finite()||p.x_scale<=0.||p.x_scale!=p.y_scale||p.x_scale!=p.z_scale{return None;}
  let t=FaceTransform::new(p);let axes=[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]].map(|v|self.rotate(t.apply(v,true)));
  let delta=self.rotate([p.x,p.y,p.z]);let origin=std::array::from_fn(|i|self.origin[i]+delta[i]*self.scale);
  Some(Self{axes,origin,scale:self.scale*p.x_scale})
 }
 fn pose(self)->Option<PartPose>{
  let [a,b,c]=self.axes;let cy=a[0].hypot(a[1]);
  let (x,z)=if cy>1.0e-6{(b[2].atan2(c[2]),a[1].atan2(a[0]))}else{((-c[1]).atan2(b[1]),0.)};
  let y=(-a[2]).atan2(cy);
  let p=PartPose::offset_and_rotation(self.origin[0],self.origin[1],self.origin[2],x,y,z).with_scale(self.scale);
  p.is_finite().then_some(p)
 }
}
struct FlatCache{handle:OnceLock<Option<KeptModel>>}
impl FlatCache{
 const fn new()->Self{Self{handle:OnceLock::new()}}
 fn initialize(&self,h:&mut dyn ClientHost,id:&str,base:&ModelPart){
  if self.handle.get().is_some()||h.local_player().is_none(){return;}
  self.handle.get_or_init(||{let flat=flat_geometry(base);let id=Identifier::parse(id).ok()?;h.keep_model(&id,&flat).ok()});
 }
 fn try_draw(&self,d:&mut dyn BlockEntityDrawContext,base:&ModelPart,posed:&ModelPart,path:&[PartPose],tex:&str)->bool{
  let Some(handle)=self.handle.get().copied().flatten()else{return false;};
  let Some(overrides)=flat_overrides(base,posed,path)else{return false;};
  overrides.len()==handle.parts as usize&&d.kept_model(handle,&overrides,tex,0xFFFFFF)
 }
}
static FLAT_BOW:FlatCache=FlatCache::new();
pub fn prepare_kept(h:&mut dyn ClientHost){
 BODY_POSE.initialize(h,"mutantmonsters:kept_skeleton_indexed",MODEL.get_or_init(build));
 FLAT_BOW.initialize(h,"mutantmonsters:kept_crossbow_flat",CROSSBOW.get_or_init(crossbow));
}
fn flat_geometry(base:&ModelPart)->ModelPart{
 fn walk(p:&ModelPart,parts:&mut Vec<(String,ModelPart)>){
  if !p.polygons.is_empty(){parts.push((format!("bone{}",parts.len()),ModelPart::new(p.polygons.clone(),vec![],PartPose::ZERO)));}
  for(_,c)in p.children(){walk(c,parts);}
 }
 let mut parts=Vec::new();walk(base,&mut parts);ModelPart::new(vec![],parts,PartPose::ZERO)
}
fn flat_overrides(base:&ModelPart,posed:&ModelPart,path:&[PartPose])->Option<Vec<PartOverride>>{
 fn walk(g:&ModelPart,p:&ModelPart,parent:WorldPose,visible:bool,out:&mut Vec<PartOverride>)->Option<()>{
  let w=parent.then(p.store_pose())?;let visible=visible&&p.visible;
  if !g.polygons.is_empty(){out.push(PartOverride::new(out.len()as u32,w.pose()?,visible&&!p.skip_draw));}
  let mut a=g.children();let mut b=p.children();loop{match(a.next(),b.next()){(Some((n,g)),Some((m,p)))if n==m=>walk(g,p,w,visible,out)?,(None,None)=>break,_=>return None,}}
  Some(())
 }
 let mut root=WorldPose::identity();for p in path{root=root.then(*p)?;}
 let mut out=Vec::with_capacity(base.part_count()as usize+1);out.push(PartOverride::new(0,PartPose::ZERO,true));walk(base,posed,root,true,&mut out)?;Some(out)
}
#[cfg(test)]mod flat_geometry_tests{
 use super::*;use mod_api::wire::Writer;
 fn vary(p:&mut ModelPart,v:usize,n:&mut usize){*n+=1;let a=(*n as f32*0.3+v as f32*0.7).sin();p.x+=a*2.;p.y-=a*3.;p.z+=a*0.7;p.x_rot+=a*0.5;p.y_rot+=a*0.9;p.z_rot+=a*0.4;let s=1.+0.2*a;p.x_scale*=s;p.y_scale*=s;p.z_scale*=s;if v%3==1&&*n%7==0{p.visible=false;}if v%3==2&&*n%4==0{p.skip_draw=true;}for(_,c)in p.children_mut(){vary(c,v,n);}}
 #[test]fn shallow_retained_wire_and_visual_parity(){
 for(g,path)in [(build(),vec![]),(crossbow(),hand_path(&build()).unwrap())]{
  let flat=flat_geometry(&g);let mut writer=Writer::new();writer.put(&flat);assert!(writer.error().is_none(),"{:?}",writer.error());
  for v in 0..80{let mut p=g.clone();vary(&mut p,v,&mut 0);let mut attachment=path.clone();for(i,x)in attachment.iter_mut().enumerate(){x.z_rot+=v as f32*0.01*(i+1)as f32;}
   let overrides=flat_overrides(&g,&p,&attachment).unwrap();assert_eq!(flat.part_count()as usize,overrides.len());
   let mut actual=flat.clone();for((_,child),o)in actual.children_mut().zip(overrides.iter().skip(1)){child.load_pose(o.pose);child.visible=o.visible;}
   let(mut a,mut b)=(vec![],vec![]);faces_from(&g,&p,&attachment,&mut a);faces_from(&actual,&actual,&[],&mut b);assert_eq!(a.len(),b.len());
   for(a,b)in a.iter().zip(&b){for(a,b)in a.vertices.iter().zip(&b.vertices){assert_eq!((a.u,a.v),(b.u,b.v));for(i,j)in a.pos.iter().zip(b.pos){assert!((i-j).abs()<0.0003,"position {i} {j}");}}for(i,j)in a.normal.iter().zip(b.normal){assert!((i-j).abs()<0.00005,"normal {i} {j}");}}
  }
 }
 }
 #[test]fn nonuniform_falls_back(){let g=build();let mut p=g.clone();p.x_scale=1.2;assert!(flat_overrides(&g,&p,&[]).is_none());}
}
