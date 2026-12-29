//! Mutant Skeleton base geometry and locomotion, adapted from upstream AGPL source.
//! Combat animation and crossbow layer are separate pending milestones.
use mod_api::*;
use std::{f32::consts::PI,sync::OnceLock};
pub struct SkeletonRenderer;
static MODEL:OnceLock<ModelPart>=OnceLock::new();static CROSSBOW:OnceLock<ModelPart>=OnceLock::new();
fn build()->ModelPart{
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
fn crossbow()->ModelPart{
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
fn transform(mut v:[f32;3],p:&PartPose,normal:bool)->[f32;3]{
 if !normal{v=[v[0]*p.x_scale,v[1]*p.y_scale,v[2]*p.z_scale];}
 let(s,c)=p.x_rot.sin_cos();v=[v[0],v[1]*c-v[2]*s,v[1]*s+v[2]*c];
 let(s,c)=p.y_rot.sin_cos();v=[v[0]*c+v[2]*s,v[1],-v[0]*s+v[2]*c];
 let(s,c)=p.z_rot.sin_cos();v=[v[0]*c-v[1]*s,v[0]*s+v[1]*c,v[2]];
 if !normal{v=[v[0]+p.x,v[1]+p.y,v[2]+p.z];}v
}
fn hand_path(m:&ModelPart)->Option<Vec<PartPose>>{let mut p=m;let mut out=vec![p.store_pose()];for n in ["base","pelvis","waist","middle1","middle2","middle3","right_shoulder","arm","inner","lower","inner"]{p=p.get_child(n)?;out.push(p.store_pose());}Some(out)}
pub(crate) fn faces(part:&ModelPart,path:&mut Vec<PartPose>,out:&mut Vec<ModelPolygon>){
 if !part.visible{return;}path.push(part.store_pose());
 if !part.skip_draw{for poly in &part.polygons{let mut q=poly.clone();for p in path.iter().rev(){for v in &mut q.vertices{v.pos=transform(v.pos,p,false);}q.normal=transform(q.normal,p,true);}out.push(q);}}
 for(_,c)in part.children(){faces(c,path,out);}path.pop();
}
impl EntityRenderer for SkeletonRenderer{
 fn submit(&self,e:&EntityRenderState,draw:&mut dyn BlockEntityDrawContext)->Result<(),String>{let Some(l)=e.living.as_ref()else{return Err("Missing living state".into());};
 // The original shatters immediately and sets deathTime=19, leaving its
 // eighteen detached pieces rather than an intact corpse. The native host
 // exposes the render death timer but no write-side setter: hide the corpse
 // while its ordinary server-side death/loot cleanup finishes.
 if l.death_time>0.{return Ok(());}
 let mut m=MODEL.get_or_init(build).clone();pose(&mut m,e);ranged_pose(&mut m,e);draw.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);draw.scale([l.scale,-l.scale,-l.scale]);draw.translate([0.,-1.501,0.]);let mut polys=Vec::with_capacity(216);faces(&m,&mut Vec::with_capacity(12),&mut polys);for batch in polys.chunks(36){let part=ModelPart::new(batch.to_vec(),Vec::new(),PartPose::offset(0.,0.,0.));if !draw.model_part(&part,"mutantmonsters:entity/mutant_skeleton",0xFFFFFF){return Err("Original skeleton sprite missing".into());}}if let Some(mut path)=hand_path(&m){let mut bow=Vec::with_capacity(54);let mut cb=CROSSBOW.get_or_init(crossbow).clone();bow_pose(&mut cb,e);faces(&cb,&mut path,&mut bow);for batch in bow.chunks(36){let part=ModelPart::new(batch.to_vec(),Vec::new(),PartPose::offset(0.,0.,0.));if !draw.model_part(&part,"mutantmonsters:entity/mutant_crossbow",0xFFFFFF){return Err("Original crossbow sprite missing".into());}}}Ok(())}
}
#[cfg(test)]mod tests{use super::*;#[test]fn full_skeleton_ribcage(){let root=build();let p=root.get_child("base").unwrap().get_child("pelvis").unwrap();let mut m=p.get_child("waist").unwrap();for i in 1..=3{m=m.get_child(&format!("middle{i}")).unwrap();for side in ["left","right"]{assert!(m.get_child(&format!("{side}_rib1")).unwrap().get_child("rib2").unwrap().get_child("rib3").is_some());}}assert!(m.get_child("neck").is_some());}}





