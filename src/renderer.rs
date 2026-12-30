//! Rust adaptation of the AGPL-licensed MutantZombieModel.java from
//! Mutant Monsters v26.4.2, commit 5e5c1aec8cc9cf83626264272661fdb3ba23da3b.
//! Authors upstream: shcott21, Chumbanotz, Fuzs, tdstress.
//! Base geometry, UVs, idle and walking are ported; attacks are not yet implemented.
use mod_api::*;
use std::{f32::consts::PI, sync::OnceLock};

pub struct ZombieRenderer;
static MODEL: OnceLock<ModelPart> = OnceLock::new();
static CACHE:crate::kept_geometry::Cache=crate::kept_geometry::Cache::new();
pub fn prepare_kept(h:&mut dyn ClientHost){if h.local_player().is_some(){CACHE.initialize(h,"mutantmonsters:kept_zombie",MODEL.get_or_init(model));}}
const SPRITE: &str = "mutantmonsters:entity/mutant_zombie";

fn model() -> ModelPart {
    let mut m=MeshDefinition::new();
    let root=m.root();
    let pelvis=m.add_or_replace_child(root,"pelvis",CubeListBuilder::create(),PartPose::offset(0.,10.,6.));
    let waist=m.add_or_replace_child(pelvis,"waist",CubeListBuilder::create().tex_offs(0,44).add_box([-7.,-16.,-6.],[14.,16.,12.]),PartPose::offset_and_rotation(0.,0.,0.,PI/16.,0.,0.));
    let chest=m.add_or_replace_child(waist,"chest",CubeListBuilder::create().tex_offs(0,16).add_box([-12.,-12.,-8.],[24.,12.,16.]),PartPose::offset_and_rotation(0.,-12.,0.,PI/6.,0.,0.));
    m.add_or_replace_child(chest,"head",CubeListBuilder::create().tex_offs(0,0).add_box([-4.,-8.,-4.],[8.,8.,8.]),PartPose::offset_and_rotation(0.,-11.,-4.,-11.*PI/48.,0.,0.));
    for (side,sign,mirror) in [("right",-1.0,false),("left",1.0,true)] {
        let arm=m.add_or_replace_child(chest,&format!("{side}_arm"),CubeListBuilder::create().tex_offs(104,0).set_mirror(mirror).add_box([-3.,0.,-3.],[6.,16.,6.]),PartPose::offset_and_rotation(sign*11.,-8.,2.,-5.*PI/48.,0.,-sign*PI/8.));
        m.add_or_replace_child(arm,"lower",CubeListBuilder::create().tex_offs(104,22).set_mirror(mirror).add_box_with([-3.,0.,-3.],[6.,16.,6.],CubeDeformation::new(0.1)),PartPose::offset_and_rotation(0.,14.,0.,-PI/3.,0.,0.));
        let leg=m.add_or_replace_child(pelvis,&format!("{side}_leg"),CubeListBuilder::create().tex_offs(80,0).set_mirror(mirror).add_box([-3.,0.,-3.],[6.,11.,6.]),PartPose::offset_and_rotation(sign*5.,-2.,0.,-PI/4.,0.,0.));
        m.add_or_replace_child(leg,"lower",CubeListBuilder::create().tex_offs(80,17).set_mirror(mirror).add_box_with([-3.,0.,-3.],[6.,8.,6.],CubeDeformation::new(0.1)),PartPose::offset_and_rotation(0.,9.5,0.,PI/4.,0.,0.));
    }
    LayerDefinition::create(m,128,128).bake_root()
}

fn pose(root:&mut ModelPart, entity:&EntityRenderState, death_amount:f32,walk_scale:f32) {
    let Some(s)=entity.living.as_ref() else{return};
    if s.pose==Pose::Dying {
        // Original model's fall/rise offsets, driven by the synchronized phase.
        if let Some(pelvis)=root.get_child_mut("pelvis"){
            pelvis.y+=28.*death_amount;
            if let Some(leg)=pelvis.get_child_mut("right_leg"){leg.x_rot+=PI/6.*death_amount;leg.z_rot+=PI/12.*death_amount;}
            if let Some(leg)=pelvis.get_child_mut("left_leg"){leg.x_rot+=PI/6.*death_amount;leg.z_rot-=PI/12.*death_amount;}
            if let Some(waist)=pelvis.get_child_mut("waist"){
                waist.x_rot-=PI/10.*death_amount;
                if let Some(chest)=waist.get_child_mut("chest"){
                    chest.x_rot-=PI/12.*death_amount;
                    if let Some(head)=chest.get_child_mut("head"){head.x_rot-=PI/10.*death_amount;head.y_rot+=PI/5.*death_amount;}
                    if let Some(arm)=chest.get_child_mut("right_arm"){arm.x_rot-=PI/2.*death_amount;arm.y_rot+=PI/2.8*death_amount;}
                    if let Some(arm)=chest.get_child_mut("left_arm"){arm.x_rot-=PI/2.*death_amount;arm.y_rot-=PI/2.8*death_amount;}
                }
            }
        }
        return;
    }
    let speed=s.walk_animation_speed*walk_scale;
    let pos=s.walk_animation_pos;
    let right=((pos-0.7)*0.4).sin()+0.7;
    let left=-(((pos+0.7)*0.4).sin()-0.7);
    let walk=(pos*0.4).sin()*speed;
    let breath=(entity.age*0.1).sin();
    let pitch=s.x_rot.to_radians()*walk_scale;
    let yaw=s.y_rot.to_radians();
    let Some(pelvis)=root.get_child_mut("pelvis") else{return};
    pelvis.y+=(pos*0.8).sin()*s.walk_animation_speed*0.5;
    if let Some(leg)=pelvis.get_child_mut("right_leg"){leg.x_rot+=right*speed*0.9;}
    if let Some(leg)=pelvis.get_child_mut("left_leg"){leg.x_rot+=left*speed*0.9;}
    let Some(chest)=pelvis.get_child_mut("waist").and_then(|w|w.get_child_mut("chest")) else{return};
    chest.x_rot+=breath*0.02+pitch*0.4;
    chest.y_rot+=yaw*0.2-walk*0.1;
    if let Some(arm)=chest.get_child_mut("right_arm"){arm.z_rot-=breath*0.05;arm.x_rot-=walk*0.6;}
    if let Some(arm)=chest.get_child_mut("left_arm"){arm.z_rot+=breath*0.05;arm.x_rot+=walk*0.6;}
    if let Some(head)=chest.get_child_mut("head"){head.x_rot+=pitch*0.6;head.y_rot+=yaw*0.8;head.z_rot-=yaw*0.2;}
}

fn apply_slam(root:&mut ModelPart,t:f32){
    let s=crate::combat::slam_pose(t);
    let Some(waist)=root.get_child_mut("pelvis").and_then(|p|p.get_child_mut("waist"))else{return;};
    waist.x_rot+=s.torso_x;
    let Some(chest)=waist.get_child_mut("chest")else{return;};
    chest.x_rot+=s.torso_x;
    for (name,sign) in [("right_arm",1.),("left_arm",-1.)]{
        if let Some(arm)=chest.get_child_mut(name){
            arm.x_rot+=s.arm_x;
            arm.z_rot+=sign*(s.right_arm_z-PI/8.);
            if let Some(lower)=arm.get_child_mut("lower"){lower.x_rot+=s.lower_x;}
        }
    }
}
fn apply_roar(root:&mut ModelPart,t:f32){
    let s=crate::roar::roar_pose(t);
    let Some(pelvis)=root.get_child_mut("pelvis")else{return;};
    for (name,sign) in [("right_leg",1.),("left_leg",-1.)]{if let Some(leg)=pelvis.get_child_mut(name){leg.y_rot+=sign*s.right_leg_y;}}
    let Some(waist)=pelvis.get_child_mut("waist")else{return;};waist.x_rot+=s.waist_x;
    let Some(chest)=waist.get_child_mut("chest")else{return;};chest.x_rot+=s.chest_x;chest.y_rot+=s.chest_y;
    if let Some(head)=chest.get_child_mut("head"){head.x_rot+=s.head_x;head.y_rot+=s.head_y;head.z_rot+=s.head_z;}
    for (name,sign) in [("right_arm",1.),("left_arm",-1.)]{if let Some(arm)=chest.get_child_mut(name){arm.x_rot+=s.arm_x;arm.y_rot+=sign*s.right_arm_y;arm.z_rot+=sign*s.right_arm_z;if let Some(lower)=arm.get_child_mut("lower"){lower.x_rot+=s.lower_x;}}}
}
fn apply_throw(root:&mut ModelPart,t:f32,hit:Option<f32>,finish:Option<f32>){
 let p=crate::throw_attack::pose(t,hit,finish);let Some(pelvis)=root.get_child_mut("pelvis")else{return;};
 for name in ["right_leg","left_leg"]{if let Some(leg)=pelvis.get_child_mut(name){leg.x_rot+=p.leg;}}
 let Some(waist)=pelvis.get_child_mut("waist")else{return;};waist.x_rot+=p.waist;
 let Some(chest)=waist.get_child_mut("chest")else{return;};chest.x_rot+=p.chest;
 for (i,name) in ["right_arm","left_arm"].iter().enumerate(){if let Some(arm)=chest.get_child_mut(name){arm.x_rot+=p.arm_x[i];arm.y_rot+=p.arm_y[i];arm.z_rot+=p.arm_z[i];if let Some(lower)=arm.get_child_mut("lower"){lower.x_rot+=p.lower;}}}
}
impl EntityRenderer for ZombieRenderer {
    fn submit(&self,entity:&EntityRenderState,draw:&mut dyn BlockEntityDrawContext)->Result<(),String>{
        let base=MODEL.get_or_init(model);let mut model=CACHE.pose(base);
        let Some(s)=entity.living.as_ref() else{return Err("Missing living state".into())};
        let (amount,angle)=if s.pose==Pose::Dying{crate::animation_sync::visual(entity.id,entity.partial)}else{(0.,0.)};
        let roar=crate::animation_sync::roar_elapsed(entity.id,entity.partial);
        let throw=crate::animation_sync::throw_elapsed(entity.id,entity.partial);
        let walk_scale=roar.map(|t|1.-(t/6.).clamp(0.,1.)).or_else(||throw.map(|(t,_,_)|1.-(t/3.).clamp(0.,1.))).unwrap_or(1.);
        pose(&mut model,entity,amount,walk_scale);
        if s.pose!=Pose::Dying {if let Some((t,h,f))=throw{apply_throw(&mut model,t,h,f);}else if let Some(t)=roar{apply_roar(&mut model,t);}else if let Some(t)=crate::animation_sync::slam_elapsed(entity.id,entity.partial){apply_slam(&mut model,t);}}
        draw.rotate_about([0.,1.,0.],-s.body_rot,[0.;3]);
        // The vanilla render offset precedes the death rotation; our equivalent axis basis flips X.
        draw.translate([0.,-0.0975,0.]);
        if s.pose==Pose::Dying { draw.rotate_about([1.,0.,0.],angle,[0.;3]); }
        let scale=s.scale*1.3;
        draw.scale([scale,-scale,-scale]);
        draw.translate([0.,-1.501,0.]);
        if !CACHE.draw(draw,base,&model,SPRITE,0xFFFFFF,s.has_red_overlay) { return Err("Original mutant zombie sprite missing".into()); }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn original_model_structure(){let m=model();let p=m.get_child("pelvis").unwrap();let c=p.get_child("waist").unwrap().get_child("chest").unwrap();assert_eq!(c.polygons.len(),6);assert!(c.get_child("left_arm").unwrap().get_child("lower").is_some());}
}



#[cfg(test)]mod cache_tests{use super::*;#[test]fn geometry_vs_pose_payload_proxy(){let base=model();let full=serde_json::to_vec(&base).unwrap().len();let pose=CACHE.pose(&base);let only=serde_json::to_vec(&pose).unwrap().len();assert_eq!(base.part_count(),pose.part_count());assert!(only<full);println!("Zombie model JSON={full} bytes; shape-free pose tree JSON={only} bytes; {} parts, raw pose fields {} bytes",base.part_count(),base.part_count()*41);}}
