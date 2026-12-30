//! Initial Mutant Enderman geometry and idle/walk motion from upstream AGPL source.
//! Lower arms emerge on aggression (client phase follow-up); attacks are not yet ported.
use mod_api::*;
use std::{sync::OnceLock,f32::consts::PI};
pub struct EndermanRenderer;
static MODEL:OnceLock<ModelPart>=OnceLock::new();
static CACHE:crate::kept_geometry::Cache=crate::kept_geometry::Cache::new();
pub fn prepare_kept(h:&mut dyn ClientHost){CACHE.initialize(h,"mutantmonsters:kept_enderman",MODEL.get_or_init(build));}
pub(crate) fn build()->ModelPart{
 let mut m=MeshDefinition::new();let r=m.root();
 let p=m.add_or_replace_child(r,"pelvis",CubeListBuilder::create(),PartPose::offset(0.,-15.5,8.));
 let abdomen=m.add_or_replace_child(p,"abdomen",CubeListBuilder::create().tex_offs(32,0).add_box([-4.,-10.,-2.],[8.,10.,4.]),PartPose::offset_and_rotation(0.,0.,0.,PI/10.,0.,0.));
 let chest=m.add_or_replace_child(abdomen,"chest",CubeListBuilder::create().tex_offs(50,8).add_box([-5.,-16.,-3.],[10.,16.,6.]),PartPose::offset_and_rotation(0.,-8.,0.,PI/8.,0.,0.));
 let neck=m.add_or_replace_child(chest,"neck",CubeListBuilder::create().tex_offs(32,14).add_box([-1.5,-4.,-1.5],[3.,4.,3.]),PartPose::offset_and_rotation(0.,-15.,0.,PI/16.,0.,0.));
 let head=m.add_or_replace_child(neck,"head",CubeListBuilder::create().tex_offs(0,0).add_box_with([-4.,-4.,-8.],[8.,6.,8.],CubeDeformation::new(0.5)).tex_offs(0,14).add_box_with([-4.,3.,-8.],[8.,2.,8.],CubeDeformation::new(0.5)),PartPose::offset_and_rotation(0.,-5.,3.,-PI/4.,0.,0.));
 m.add_or_replace_child(head,"mouth",CubeListBuilder::create().tex_offs(0,24).add_box([-4.,3.,-8.],[8.,2.,8.]),PartPose::offset(0.,0.,0.));
 for(name,sgn,lower)in [("right_arm",-1.,false),("left_arm",1.,false),("right_lower_arm",-1.,true),("left_lower_arm",1.,true)]{
  let mir=sgn>0.;let arm=m.add_or_replace_child(chest,name,CubeListBuilder::create().tex_offs(92,0).set_mirror(mir).add_box_with([-1.5,0.,-1.5],[3.,22.,3.],CubeDeformation::new(0.1)),PartPose::offset_and_rotation(sgn*4.,if lower{-8.}else{-14.},0.,-PI/6.+if lower{0.1}else{0.},0.,-sgn*PI/6.+if lower{sgn*0.2}else{0.}));
  let fore=m.add_or_replace_child(arm,"fore_arm",CubeListBuilder::create().tex_offs(104,0).set_mirror(mir).add_box([-1.5,0.,-1.5],[3.,18.,3.]),PartPose::offset_and_rotation(0.,21.,1.,-PI/5.,0.,0.));
  let hand=m.add_or_replace_child(fore,"hand",CubeListBuilder::create(),PartPose::offset_and_rotation(0.,17.5,0.,0.,sgn*PI/8.,0.));
  for i in 0..3{let len=if i==1{6.}else{5.};let x=(i as f32-1.)*PI/12.;let z=if i==1{-sgn*PI/18.}else{0.};
   let finger=m.add_or_replace_child(hand,&format!("finger{i}"),CubeListBuilder::create().tex_offs(76,0).set_mirror(mir).add_box_with([-0.5,0.,-0.5],[1.,len,1.],CubeDeformation::new(0.6)),PartPose::offset_and_rotation(sgn*0.5,0.,i as f32-1.,x,0.,z));
   m.add_or_replace_child(finger,"fore_finger",CubeListBuilder::create().tex_offs(76,0).set_mirror(mir).add_box_with([-0.5,0.,-0.5],[1.,len,1.],CubeDeformation::new(0.59)),PartPose::offset_and_rotation(0.,len+0.5,0.,0.,0.,sgn*if i==1{PI/8.}else{PI/12.}));}
  m.add_or_replace_child(hand,"thumb",CubeListBuilder::create().tex_offs(76,0).set_mirror(!mir).add_box_with([-0.5,0.,-0.5],[1.,5.,1.],CubeDeformation::new(0.6)),PartPose::offset_and_rotation(-sgn*0.5,0.,-0.5,-PI/5.,0.,sgn*PI/8.));
 }
 for(side,sgn,mir)in [("right",-1.,false),("left",1.,true)]{
  let joint=m.add_or_replace_child(abdomen,&format!("{side}_leg_joint"),CubeListBuilder::create(),PartPose::offset(sgn*1.5,0.,0.75));
  let leg=m.add_or_replace_child(joint,"leg",CubeListBuilder::create().tex_offs(0,34).set_mirror(mir).add_box_with([-1.5,0.,-1.5],[3.,24.,3.],CubeDeformation::new(0.5)),PartPose::offset_and_rotation(0.,-2.,0.,-2.*PI/7.,0.,-sgn*PI/12.));
  m.add_or_replace_child(leg,"lower",CubeListBuilder::create().tex_offs(12,34).set_mirror(mir).add_box_with([-1.5,0.,-1.5],[3.,24.,3.],CubeDeformation::new(0.5)),PartPose::offset_and_rotation(0.,23.,0.,PI/4.,0.,sgn*PI/24.));
 }
 LayerDefinition::create(m,128,64).bake_root()
}
fn melee_pose(c:&mut ModelPart,id:u32){let Some((arm,t))=crate::enderman_melee::read(id,0.)else{return;};let side=if arm%2==0{1.}else{-1.};let (upper,fore,finger,chest)=if t<2.{let r=(t/2.*PI/2.).sin();(r*0.2,0.,r,0.)}else if t<5.{let x=(t-2.)/3.*PI/2.;(x.cos()*1.1-1.1,-x.cos()*0.4,1.,-x.sin()*0.1)}else if t<6.{(-1.1,-0.4,1.,-0.1)}else{let r=((t-6.)/4.*PI/2.).cos().max(0.);(-r*1.1,-r*0.4,r,-r*0.1)};c.y_rot+=chest*side;let Some(a)=c.get_child_mut(["right_arm","left_arm","right_lower_arm","left_lower_arm"][arm as usize])else{return;};a.x_rot+=upper;if let Some(f)=a.get_child_mut("fore_arm"){f.x_rot+=fore;if let Some(h)=f.get_child_mut("hand"){for i in 0..3{if let Some(f)=h.get_child_mut(&format!("finger{i}")){f.z_rot+=finger*0.3*side;if let Some(ff)=f.get_child_mut("fore_finger"){ff.z_rot-=finger*0.5*side;}}}}}}
fn scream_pose(a:&mut ModelPart,t:f32){let (curl,lean,sway,head,mouth,arms)=if t<35.{let r=(t/35.*PI/2.).sin();(r,r,0.,r*0.3,0.,r)}else if t<40.{(1.,1.,0.,0.3,0.,1.)}else if t<44.{let x=(t-40.)/4.*PI/2.;(x.cos(),1.,x.sin()*0.5,x.cos()*1.2-0.8,x.sin()*0.6,1.)}else if t<155.{let r=((t-44.)/111.*PI/2.).cos();(0.,1.,r-0.5,-0.8,0.6,1.)}else if t<160.{let r=((t-155.)/5.*PI/2.).cos();(0.,r,-r*0.5,-r*0.8,r*0.6,r)}else{(0.,0.,0.,0.,0.,0.)};a.x_rot+=lean*0.4-curl*0.1;for(side,s)in [("right",1.),("left",-1.)]{if let Some(l)=a.get_child_mut(&format!("{side}_leg_joint")){l.z_rot+=s*mouth/6.;}}let Some(c)=a.get_child_mut("chest")else{return;};c.x_rot+=lean*0.3+curl*0.1;c.z_rot+=sway;for(n,side,lower)in [("right_arm",1.,false),("left_arm",-1.,false),("right_lower_arm",1.,true),("left_lower_arm",-1.,true)]{if let Some(a)=c.get_child_mut(n){a.x_rot-=curl*if lower{0.4}else{0.6};a.y_rot+=side*(if lower{arms*0.3-curl*0.1}else{arms*0.4});if let Some(f)=a.get_child_mut("fore_arm"){f.x_rot-=curl*0.8;if let Some(h)=f.get_child_mut("hand"){h.z_rot-=side*curl*0.4;for i in 0..3{if let Some(f)=h.get_child_mut(&format!("finger{i}")){f.z_rot+=side*curl*0.3;if let Some(ff)=f.get_child_mut("fore_finger"){ff.z_rot-=side*curl*0.5;}}}}}}}if let Some(n)=c.get_child_mut("neck"){n.x_rot+=curl*0.2;n.z_rot+=sway*0.4;if let Some(h)=n.get_child_mut("head"){h.x_rot+=head;h.z_rot+=sway*0.8;if let Some(m)=h.get_child_mut("mouth"){m.x_rot+=mouth;}}}}
fn death_pose(m:&mut ModelPart,t:f32){let Some(p)=m.get_child_mut("pelvis")else{return;};let (r,k)=if t<80.{((t/80.*PI/2.).sin(),0.)}else if t<84.{let x=(t-80.)/4.*PI/2.;(x.cos(),x.sin())}else{(0.,1.)};p.y-=if t<80.{12.*r}else{12.};let Some(a)=p.get_child_mut("abdomen")else{return;};a.x_rot-=k*0.2;for(n,side)in [("right_leg_joint",1.),("left_leg_joint",-1.)]{if let Some(j)=a.get_child_mut(n){j.x_rot+=-r*0.9+k*0.8;j.y_rot+=r*0.3*side;j.z_rot+=k*0.2*side;if let Some(lo)=j.get_child_mut("leg").and_then(|x|x.get_child_mut("lower")){lo.x_rot+=r*1.6;}}}let Some(c)=a.get_child_mut("chest")else{return;};c.x_rot-=k*0.8;for(n,s,lower)in [("right_arm",1.,false),("left_arm",-1.,false),("right_lower_arm",1.,true),("left_lower_arm",-1.,true)]{if let Some(a)=c.get_child_mut(n){a.visible=true;a.x_scale=1.;a.y_scale=1.;a.z_scale=1.;a.x_rot+=-r*0.4+if lower{k*0.1}else{0.};a.y_rot+=s*(r*if s>0.{0.4}else{0.2}+k*if lower{1.5}else{1.8});a.z_rot+=s*r*0.6;if let Some(f)=a.get_child_mut("fore_arm"){f.x_rot-=r*1.2;}}}if let Some(n)=c.get_child_mut("neck"){n.x_rot+=r*0.3-k*0.1;if let Some(h)=n.get_child_mut("head"){h.x_rot+=r*0.4;if let Some(m)=h.get_child_mut("mouth"){m.x_rot+=k*0.6;}}}}
fn pose(m:&mut ModelPart,e:&EntityRenderState){let Some(l)=e.living.as_ref()else{return;};let pos=l.walk_animation_pos;let sp=l.walk_animation_speed;let walk=(pos*0.3).sin()*sp;let breathe=(e.age*0.15).sin();let pitch=l.x_rot.to_radians();let yaw=l.y_rot.to_radians();let Some(p)=m.get_child_mut("pelvis")else{return;};p.y-=walk.abs();let Some(a)=p.get_child_mut("abdomen")else{return;};
 for(side,sgn)in [("right",-1.),("left",1.)]{if let Some(j)=a.get_child_mut(&format!("{side}_leg_joint")){let joint=if sgn<0.{((pos-0.8)*0.3).sin()+0.8}else{-((pos+0.8)*0.3).sin()+0.8};j.x_rot+=joint*sp*0.6;if let Some(lo)=j.get_child_mut("leg").and_then(|leg|leg.get_child_mut("lower")){let w=if sgn<0.{((pos+0.8)*0.3).sin()-0.8}else{-((pos-0.8)*0.3).sin()-0.8};lo.x_rot+=w*sp*0.3;}}}
 if let Some((3,t))=crate::enderman_special::read(e.id){scream_pose(a,t);} let Some(c)=a.get_child_mut("chest")else{return;};c.y_rot-=walk*0.06;c.x_rot+=pitch*0.2;
 for(name,sgn,lower)in [("right_arm",-1.,false),("left_arm",1.,false),("right_lower_arm",-1.,true),("left_lower_arm",1.,true)]{if let Some(arm)=c.get_child_mut(name){if lower{let scale=crate::enderman_bridge::read(e.id);arm.visible=scale>0.;arm.x_scale*=scale;arm.y_scale*=scale;arm.z_scale*=scale;}arm.z_rot-=sgn*breathe*if lower{0.002}else{0.004};arm.x_rot+=sgn*walk*if lower{0.3}else{0.6};if let Some(f)=arm.get_child_mut("fore_arm"){f.x_rot+=sgn*walk*if lower{0.1}else{0.2};if let Some(h)=f.get_child_mut("hand"){for i in 0..3{if let Some(finger)=h.get_child_mut(&format!("finger{i}")){finger.z_rot-=sgn*breathe*if lower{0.02}else{0.05};}}if let Some(thumb)=h.get_child_mut("thumb"){thumb.z_rot+=sgn*breathe*if lower{0.02}else{0.05};}}}}}
 if let Some((2,t))=crate::enderman_special::read(e.id){let (swing,lift,chest)=if t<18.{let r=(t/18.*PI/2.).sin();(r,0.,r)}else if t<20.{let x=(t-18.)/2.*PI/2.;(1.,x.sin(),x.cos())}else if t<24.{(1.,1.,0.)}else{let r=((t-24.)/6.*PI/2.).cos().max(0.);(r,r,0.)}; c.x_rot-=chest*0.3;for(name,side,lower)in [("right_arm",1.,false),("left_arm",-1.,false),("right_lower_arm",1.,true),("left_lower_arm",-1.,true)]{if let Some(a)=c.get_child_mut(name){a.x_rot-=lift*if lower{0.9}else{0.8};a.y_rot+=swing*0.2*side;a.z_rot+=swing*side*if lower{0.6}else{0.8};if let Some(h)=a.get_child_mut("fore_arm").and_then(|f|f.get_child_mut("hand")){h.y_rot+=swing*1.7*side;}}}}
 crate::ender_block_visual::pose(c,e.id);melee_pose(c,e.id); if let Some(n)=c.get_child_mut("neck"){n.x_rot+=pitch*0.3-breathe*0.02;if let Some(h)=n.get_child_mut("head"){h.x_rot+=pitch*0.5;h.y_rot+=yaw*0.7;h.z_rot-=yaw*0.7;if let Some(m)=h.get_child_mut("mouth"){m.x_rot+=breathe*0.02+0.02;}}}
}
const BODY_SPRITE:&str="mutantmonsters:entity/mutant_enderman/mutant_enderman";
const EYES_SPRITE:&str="mutantmonsters:entity/mutant_enderman/mutant_enderman_eyes";
fn flat_model(base:&ModelPart,posed:&ModelPart,death:Option<f32>)->Vec<ModelPolygon>{
 let mut faces=Vec::new();crate::skeleton_renderer::faces_from(base,posed,&[],&mut faces);
 if let Some(t)=death{if t>80.{let threshold=((t-80.)/200.).clamp(0.,1.);let mut n=0u64;faces.retain(|_|{n+=1;let mut r=n.wrapping_mul(0x9e3779b97f4a7c15);crate::combat::attack_rand(&mut r,1000)as f32/1000.>=threshold});}}
 faces
}
fn draw_flat(d:&mut dyn BlockEntityDrawContext,faces:&[ModelPolygon],sprite:&str,hurt:bool)->bool{
 for b in faces.chunks(36){let part=ModelPart::new(b.to_vec(),Vec::new(),PartPose::offset(0.,0.,0.));if !d.model_part_with_hurt_overlay(&part,sprite,0xFFFFFF,hurt)&&sprite==BODY_SPRITE{return false;}}
 true
}
impl EntityRenderer for EndermanRenderer{
 fn submit(&self,e:&EntityRenderState,draw:&mut dyn BlockEntityDrawContext)->Result<(),String>{
  if crate::ender_clones::read(e.id){return crate::ender_clone_renderer::CloneRenderer.submit(e,draw);}
  let Some(l)=e.living.as_ref()else{return Err("Missing living state".into());};
  let base=MODEL.get_or_init(build);let mut m=CACHE.pose(base);let death=crate::ender_death::read(e.id);
  if let Some(t)=death{death_pose(&mut m,t);}else{pose(&mut m,e);}
  draw.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);draw.scale([l.scale,-l.scale,-l.scale]);draw.translate([0.,-1.501,0.]);
  let dissolve=death.is_some_and(|t|t>80.);
  // Forge only uses hurtTime for this mutant, not the long death animation.
  let hurt=l.has_red_overlay&&l.death_time==0.&&!dissolve;
  let mut flat=None;
  if dissolve||!CACHE.try_draw(draw,&m,BODY_SPRITE,0xFFFFFF,hurt){
   let f=flat.get_or_insert_with(||flat_model(base,&m,death));
   if !draw_flat(draw,f,BODY_SPRITE,hurt){return Err("Original enderman sprite missing".into());}
  }
  if dissolve{return Ok(());}
  crate::ender_block_visual::render(&m,e,draw);draw.unlit(true);
  if !CACHE.try_draw(draw,&m,EYES_SPRITE,0xFFFFFF,false){let f=flat.get_or_insert_with(||flat_model(base,&m,death));let _=draw_flat(draw,f,EYES_SPRITE,false);}
  draw.unlit(false);Ok(())
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn four_arms(){let m=build();let c=m.get_child("pelvis").unwrap().get_child("abdomen").unwrap().get_child("chest").unwrap();for n in ["right_arm","left_arm","right_lower_arm","left_lower_arm"]{assert!(c.get_child(n).unwrap().get_child("fore_arm").unwrap().get_child("hand").is_some());}}}








