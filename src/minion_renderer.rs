//! Original baby creeper mesh: full-size head with +9 texel offset, half-sized body/legs.
use mod_api::*;use std::sync::OnceLock;
pub struct MinionRenderer;static MODEL:OnceLock<ModelPart>=OnceLock::new();static ARMOR:OnceLock<ModelPart>=OnceLock::new();static CACHE:crate::kept_geometry::Cache=crate::kept_geometry::Cache::new();static ARMOR_CACHE:crate::kept_geometry::Cache=crate::kept_geometry::Cache::new();
pub fn prepare_kept(h:&mut dyn ClientHost){if h.local_player().is_some(){CACHE.initialize(h,"mutantmonsters:kept_minion",MODEL.get_or_init(||build(CubeDeformation::NONE)));ARMOR_CACHE.initialize(h,"mutantmonsters:kept_minion_armor",ARMOR.get_or_init(||build(CubeDeformation::new(0.5))));}}
fn build(grow:CubeDeformation)->ModelPart{
 let mut m=MeshDefinition::new();let r=m.root();
 m.add_or_replace_child(r,"head",CubeListBuilder::create().tex_offs(0,0).add_box_with([-4.,-8.,-4.],[8.,8.,8.],grow),PartPose::offset(0.,15.,0.));
 m.add_or_replace_child(r,"body",CubeListBuilder::create().tex_offs(16,16).add_box_with([-4.,0.,-2.],[8.,12.,4.],grow),PartPose::offset(0.,15.,0.).with_scale(0.5));
 for(name,x,z)in [("right_hind_leg",-1.,2.),("left_hind_leg",1.,2.),("right_front_leg",-1.,-2.),("left_front_leg",1.,-2.)]{
  m.add_or_replace_child(r,name,CubeListBuilder::create().tex_offs(0,16).add_box_with([-2.,0.,-2.],[4.,6.,4.],grow),PartPose::offset(x,21.,z).with_scale(0.5));
 }
 LayerDefinition::create(m,64,32).bake_root()
}
fn pose(m:&mut ModelPart,e:&EntityRenderState){let Some(l)=e.living.as_ref()else{return;};if let Some(h)=m.get_child_mut("head"){h.x_rot=l.x_rot.to_radians();h.y_rot=l.y_rot.to_radians();}let w=(l.walk_animation_pos*0.6662).cos()*1.4*l.walk_animation_speed;for(name,sign)in [("right_hind_leg",1.),("left_hind_leg",-1.),("right_front_leg",-1.),("left_front_leg",1.)]{if let Some(leg)=m.get_child_mut(name){leg.x_rot=w*sign;}}if l.pose==Pose::Sitting{for n in ["head","body"]{if let Some(part)=m.get_child_mut(n){part.y+=3.;}}for(n,z,rot)in [("right_hind_leg",-1.,1.),("left_hind_leg",-1.,1.),("right_front_leg",1.,-1.),("left_front_leg",1.,-1.)]{if let Some(part)=m.get_child_mut(n){part.y+=2.;part.z+=z;part.x_rot=rot*std::f32::consts::FRAC_PI_2;}}}}
impl EntityRenderer for MinionRenderer{fn submit(&self,e:&EntityRenderState,draw:&mut dyn BlockEntityDrawContext)->Result<(),String>{let Some(l)=e.living.as_ref()else{return Err("Missing minion state".into());};let (charged,_,_)=crate::creeper_visual::read(e.id,e.partial);let base=MODEL.get_or_init(||build(CubeDeformation::NONE));let mut m=CACHE.pose(base);pose(&mut m,e);draw.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);let scale=crate::minion_fuse::scales(crate::minion_fuse::read(e.id,e.partial));draw.scale([l.scale*scale[0],-l.scale*scale[1],-l.scale*scale[2]]);draw.translate([0.,-1.501,0.]);if !CACHE.draw(draw,base,&m,"entity/creeper/creeper",0xFFFFFF,l.has_red_overlay){return Err("Missing vanilla creeper sprite".into());}if charged{let armor=ARMOR.get_or_init(||build(CubeDeformation::new(0.5)));let mut a=ARMOR_CACHE.pose(armor);pose(&mut a,e);draw.unlit(true);let _=ARMOR_CACHE.draw(draw,armor,&a,"entity/creeper/creeper_armor",0xFFFFFF,false);draw.unlit(false);}Ok(())}}

