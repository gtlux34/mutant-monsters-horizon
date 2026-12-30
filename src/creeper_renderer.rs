//! Rust adaptation of AGPL MutantCreeperModel.java and MutantCreeperRenderer.java,
//! Mutant Monsters v26.4.2 commit 5e5c1aec8cc9cf83626264272661fdb3ba23da3b.
//! Visual-only prototype. Do not register natural spawns or claim explosion parity.
use mod_api::*;
use std::{f32::consts::{PI,FRAC_PI_2},sync::OnceLock};
pub struct CreeperRenderer;
static MODEL:OnceLock<ModelPart>=OnceLock::new();
static ARMOR:OnceLock<ModelPart>=OnceLock::new();
static CACHE:crate::kept_geometry::Cache=crate::kept_geometry::Cache::new();static ARMOR_CACHE:crate::kept_geometry::Cache=crate::kept_geometry::Cache::new();
pub fn prepare_kept(h:&mut dyn ClientHost){if h.local_player().is_some(){CACHE.initialize(h,"mutantmonsters:kept_creeper",MODEL.get_or_init(build));ARMOR_CACHE.initialize(h,"mutantmonsters:kept_creeper_armor",ARMOR.get_or_init(||build_with(CubeDeformation::new(2.))));}}
const SPRITE:&str="mutantmonsters:entity/mutant_creeper";
fn build_with(grow:CubeDeformation)->ModelPart{
    let mut m=MeshDefinition::new();let root=m.root();
    let pelvis=m.add_or_replace_child(root,"pelvis",CubeListBuilder::create().tex_offs(0,0).add_box_with([-5.,-14.,-4.],[10.,14.,8.],grow),PartPose::offset_and_rotation(0.,14.,-3.,-PI/4.,0.,0.));
    let body=m.add_or_replace_child(pelvis,"body",CubeListBuilder::create().tex_offs(36,0).add_box_with([-4.5,-14.,-3.5],[9.,16.,7.],grow),PartPose::offset_and_rotation(0.,-12.,0.,3.*PI/10.,0.,0.));
    let neck=m.add_or_replace_child(body,"neck",CubeListBuilder::create().tex_offs(68,0).add_box_with([-4.,-14.,-3.],[8.,14.,6.],grow),PartPose::offset_and_rotation(0.,-11.,1.,PI/3.,0.,0.));
    m.add_or_replace_child(neck,"head",CubeListBuilder::create().tex_offs(0,22).add_box_with([-5.,-12.,-5.],[10.,12.,10.],grow),PartPose::offset_and_rotation(0.,-12.,1.,PI/6.,0.,0.));
    for(side,sign,mirror)in [("right",-1.,true),("left",1.,false)]{
        let front=m.add_or_replace_child(pelvis,&format!("{side}_front_leg"),CubeListBuilder::create().tex_offs(40,24).set_mirror(mirror).add_box_with([-3.,-4.,-14.],[6.,4.,14.],grow),PartPose::offset_and_rotation(sign*3.,0.,0.,PI/10.,-sign*PI/4.,0.));
        m.add_or_replace_child(front,"lower",CubeListBuilder::create().tex_offs(96,0).set_mirror(mirror).add_box_with([-3.5,0.,-4.],[7.,20.,8.],grow),PartPose::offset_and_rotation(0.,-4.,-14.,-PI/15.,sign*PI/8.,0.));
        let hind=m.add_or_replace_child(pelvis,&format!("{side}_hind_leg"),CubeListBuilder::create().tex_offs(0,44).set_mirror(mirror).add_box_with([-2.,-4.,0.],[4.,4.,14.],grow),PartPose::offset_and_rotation(sign*2.,-2.,4.,PI/3.,sign*PI/5.,0.));
        m.add_or_replace_child(hind,"lower",CubeListBuilder::create().tex_offs(80,28).set_mirror(mirror).add_box_with([-3.,0.,-3.],[6.,18.,6.],grow),PartPose::offset_and_rotation(0.,-4.,14.,2.*PI/13.,0.,0.));
    }
    LayerDefinition::create(m,128,64).bake_root()
}
fn build()->ModelPart{build_with(CubeDeformation::NONE)}
fn pose(model:&mut ModelPart,e:&EntityRenderState,swing:f32){
    let Some(l)=e.living.as_ref()else{return;};
    let p=l.walk_animation_pos;let speed=l.walk_animation_speed;
    let breathe=(e.age*0.1).sin();
    let yaw=l.y_rot.to_radians();let pitch=l.x_rot.to_radians();
    let lf=(((p*PI/4.).sin()+0.4)*speed).max(0.);
    let rf=(((p*PI/4.+PI).sin()+0.4)*speed).max(0.);
    let rh=(((p*PI/4.+FRAC_PI_2).sin()+0.4)*speed).max(0.);
    let lh=(((p*PI/4.+PI*1.5).sin()+0.4)*speed).max(0.);
    let fs=(p*PI/8.).sin()*speed*0.2;let hs=(p*PI/8.+FRAC_PI_2).sin()*speed*0.2;
    let Some(pelvis)=model.get_child_mut("pelvis")else{return;};
    pelvis.y+=(p*PI/4.).sin()*speed*0.5;
    for(name,x,yz)in [("left_front_leg",-lf*0.3,fs),("right_front_leg",-rf*0.3,-fs),("left_hind_leg",lh*0.3,-hs),("right_hind_leg",rh*0.3,hs)]{
       if let Some(leg)=pelvis.get_child_mut(name){leg.x_rot+=x;leg.y_rot+=yz;leg.z_rot+=yz;}
    }
    if let Some(body)=pelvis.get_child_mut("body"){
        let attack=(swing*PI).sin();body.x_rot+=breathe*0.02+pitch/3.+attack*PI/3.;body.y_rot+=yaw/3.;
        if let Some(neck)=body.get_child_mut("neck"){
            neck.x_rot+=breathe*0.02+pitch/3.-attack*PI/4.;neck.y_rot=yaw/3.;
            if let Some(head)=neck.get_child_mut("head"){head.x_rot+=breathe*0.02+pitch/3.;head.y_rot=yaw/3.;}
        }
    }
}
impl EntityRenderer for CreeperRenderer{
    fn submit(&self,e:&EntityRenderState,draw:&mut dyn BlockEntityDrawContext)->Result<(),String>{
        let (charged,swing,death)=crate::creeper_visual::read(e.id,e.partial);
        let base=MODEL.get_or_init(build);let mut model=CACHE.pose(base);pose(&mut model,e,swing);
        let Some(l)=e.living.as_ref()else{return Err("Missing living state".into());};
        if death>0.{draw.translate([(e.age*2.13+e.id as f32).sin()*0.07,0.,(e.age*1.79).cos()*0.07]);}
        draw.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);
        let scale=l.scale*(1.2-death/100.*0.4);
        draw.scale([scale,-scale,-scale]);draw.translate([0.,-1.501,0.]);
        if !CACHE.draw(draw,base,&model,SPRITE,0xFFFFFF,l.has_red_overlay){return Err("Original mutant creeper sprite missing".into());}
        if charged{let base_armor=ARMOR.get_or_init(||build_with(CubeDeformation::new(2.)));let mut armor=ARMOR_CACHE.pose(base_armor);pose(&mut armor,e,swing);draw.unlit(true);let _=ARMOR_CACHE.draw(draw,base_armor,&armor,"entity/creeper/creeper_armor",0xFFFFFF,false);draw.unlit(false);}
        Ok(())
    }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn original_legs_and_neck(){let root=build();let p=root.get_child("pelvis").unwrap();assert!(p.get_child("body").unwrap().get_child("neck").unwrap().get_child("head").is_some());for name in ["right_front_leg","left_front_leg","right_hind_leg","left_hind_leg"]{assert!(p.get_child(name).unwrap().get_child("lower").is_some());}}
}




