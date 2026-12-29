//! Upload immutable model geometry once; animation sends only poses. Fall back to the original
//! full tree if registration or a kept draw is refused, without changing the visual result.
use mod_api::*;
use std::sync::OnceLock;
pub struct Cache{handle:OnceLock<Option<KeptModel>>,pose:OnceLock<ModelPart>}
impl Cache{
 pub const fn new()->Self{Self{handle:OnceLock::new(),pose:OnceLock::new()}}
 pub fn initialize(&self,h:&mut dyn ClientHost,id:&str,base:&ModelPart){if self.handle.get().is_some()||h.local_player().is_none(){return;}self.handle.get_or_init(||Identifier::parse(id).ok().and_then(|i|h.keep_model(&i,base).ok()));}
 pub fn pose(&self,base:&ModelPart)->ModelPart{self.pose.get_or_init(||pose_tree(base)).clone()}
 // No model_part fallback here: callers that used flattened faces must preserve their own
 // fallback (deep JSON trees may be refused by this SDK).
 pub fn try_draw(&self,d:&mut dyn BlockEntityDrawContext,posed:&ModelPart,sprite:&str,tint:u32)->bool{
  if let Some(handle)=self.handle.get().copied().flatten(){let mut overrides=Vec::with_capacity(handle.parts as usize);collect(posed,&mut overrides);return overrides.len()==handle.parts as usize&&d.kept_model(handle,&overrides,sprite,tint);}
  false
 }
 pub fn draw(&self,d:&mut dyn BlockEntityDrawContext,base:&ModelPart,posed:&ModelPart,sprite:&str,tint:u32)->bool{
  if self.try_draw(d,posed,sprite,tint){return true;}
  let mut full=base.clone();if copy_pose(&mut full,posed){d.model_part(&full,sprite,tint)}else{false}
 }
}
fn pose_tree(base:&ModelPart)->ModelPart{let children=base.children().map(|(name,p)|(name.to_owned(),pose_tree(p))).collect();let mut p=ModelPart::new(Vec::new(),children,base.initial_pose());p.load_pose(base.store_pose());p.visible=base.visible;p.skip_draw=base.skip_draw;p}
fn collect(p:&ModelPart,out:&mut Vec<PartOverride>){out.push(PartOverride::new(out.len()as u32,p.store_pose(),p.visible));for(_,c)in p.children(){collect(c,out);}}
fn copy_pose(dst:&mut ModelPart,src:&ModelPart)->bool{dst.load_pose(src.store_pose());dst.visible=src.visible;dst.skip_draw=src.skip_draw;let mut ds=dst.children_mut();let mut ss=src.children();loop{match(ds.next(),ss.next()){(Some((a,d)),Some((b,s)))if a==b=>{if !copy_pose(d,s){return false;}},(None,None)=>return true,_=>return false,}}}
#[cfg(test)]mod tests{use super::*;#[test]fn reconstructs_original_mesh_and_pose(){let mut mesh=MeshDefinition::new();let root=mesh.root();mesh.add_or_replace_child(root,"head",CubeListBuilder::create().tex_offs(0,0).add_box([-1.,-1.,-1.],[2.,2.,2.]),PartPose::offset(0.,2.,0.));let base=LayerDefinition::create(mesh,16,16).bake_root();let mut pose=pose_tree(&base);let p=pose.get_child_mut("head").unwrap();p.x_rot=0.37;p.visible=false;assert!(p.polygons.is_empty());let mut fallback=base.clone();assert!(copy_pose(&mut fallback,&pose));let h=fallback.get_child("head").unwrap();assert_eq!(h.polygons.len(),base.get_child("head").unwrap().polygons.len());assert_eq!(h.x_rot,0.37);assert!(!h.visible);let mut v=vec![];collect(&pose,&mut v);assert_eq!(v.len()as u32,base.part_count());assert_eq!(v[1].index,base.part_index("head").unwrap());}}
