//! Upload immutable model geometry once; animation sends only poses. Fall back to the original
//! full tree if registration or a kept draw is refused, without changing the visual result.
use mod_api::*;
use std::sync::OnceLock;
pub struct Cache{handle:OnceLock<Option<KeptModel>>,pose:OnceLock<ModelPart>}
impl Cache{
 pub const fn new()->Self{Self{handle:OnceLock::new(),pose:OnceLock::new()}}
 pub fn initialize(&self,h:&mut dyn ClientHost,id:&str,base:&ModelPart){if self.handle.get().is_some()||h.local_player().is_none(){return;}self.handle.get_or_init(||Identifier::parse(id).ok().and_then(|i|h.keep_model_parts(&i,&KeptModelPart::from_tree(base)).ok()));}
 pub fn pose(&self,base:&ModelPart)->ModelPart{self.pose.get_or_init(||pose_tree(base)).clone()}
 // No model_part fallback here: callers that used flattened faces must preserve their own
 // fallback (deep JSON trees may be refused by this SDK).
 pub fn try_draw(&self,d:&mut dyn BlockEntityDrawContext,posed:&ModelPart,sprite:&str,tint:u32,hurt:bool)->bool{
  if let Some(handle)=self.handle.get().copied().flatten(){let mut overrides=Vec::with_capacity(handle.parts as usize);collect(posed,&mut overrides);return overrides.len()==handle.parts as usize&&if hurt{d.kept_model_with_hurt_overlay(handle,&overrides,sprite,tint,true)}else{d.kept_model(handle,&overrides,sprite,tint)};}
  false
 }
 pub fn draw(&self,d:&mut dyn BlockEntityDrawContext,base:&ModelPart,posed:&ModelPart,sprite:&str,tint:u32,hurt:bool)->bool{
  if self.try_draw(d,posed,sprite,tint,hurt){return true;}
  let mut full=base.clone();if copy_pose(&mut full,posed){if hurt{d.model_part_with_hurt_overlay(&full,sprite,tint,true)}else{d.model_part(&full,sprite,tint)}}else{false}
 }
}
fn pose_tree(base:&ModelPart)->ModelPart{let children=base.children().map(|(name,p)|(name.to_owned(),pose_tree(p))).collect();let mut p=ModelPart::new(Vec::new(),children,base.initial_pose());p.load_pose(base.store_pose());p.visible=base.visible;p.skip_draw=base.skip_draw;p}
fn collect(p:&ModelPart,out:&mut Vec<PartOverride>){out.push(PartOverride::new(out.len()as u32,p.store_pose(),p.visible));for(_,c)in p.children(){collect(c,out);}}
fn copy_pose(dst:&mut ModelPart,src:&ModelPart)->bool{dst.load_pose(src.store_pose());dst.visible=src.visible;dst.skip_draw=src.skip_draw;let mut ds=dst.children_mut();let mut ss=src.children();loop{match(ds.next(),ss.next()){(Some((a,d)),Some((b,s)))if a==b=>{if !copy_pose(d,s){return false;}},(None,None)=>return true,_=>return false,}}}
#[cfg(test)]mod tests{use super::*;#[test]fn reconstructs_original_mesh_and_pose(){let mut mesh=MeshDefinition::new();let root=mesh.root();mesh.add_or_replace_child(root,"head",CubeListBuilder::create().tex_offs(0,0).add_box([-1.,-1.,-1.],[2.,2.,2.]),PartPose::offset(0.,2.,0.));let base=LayerDefinition::create(mesh,16,16).bake_root();let mut pose=pose_tree(&base);let p=pose.get_child_mut("head").unwrap();p.x_rot=0.37;p.visible=false;assert!(p.polygons.is_empty());let mut fallback=base.clone();assert!(copy_pose(&mut fallback,&pose));let h=fallback.get_child("head").unwrap();assert_eq!(h.polygons.len(),base.get_child("head").unwrap().polygons.len());assert_eq!(h.x_rot,0.37);assert!(!h.visible);let mut v=vec![];collect(&pose,&mut v);assert_eq!(v.len()as u32,base.part_count());assert_eq!(v[1].index,base.part_index("head").unwrap());}}

#[cfg(test)]
mod indexed_hurt_tests {
    use super::*;

    #[derive(Default)]
    struct RecordingDraw {
        keep_ok: bool,
        calls: Vec<(&'static str, bool)>,
    }

    impl BlockEntityDrawContext for RecordingDraw {
        fn kept_model(&mut self, _: KeptModel, _: &[PartOverride], _: &str, _: u32) -> bool {
            self.calls.push(("kept", false));
            self.keep_ok
        }
        fn kept_model_with_hurt_overlay(&mut self, _: KeptModel, _: &[PartOverride], _: &str, _: u32, hurt: bool) -> bool {
            self.calls.push(("kept", hurt));
            self.keep_ok
        }
        fn model_part(&mut self, _: &ModelPart, _: &str, _: u32) -> bool {
            self.calls.push(("tree", false));
            true
        }
        fn model_part_with_hurt_overlay(&mut self, _: &ModelPart, _: &str, _: u32, hurt: bool) -> bool {
            self.calls.push(("tree", hurt));
            true
        }
    }

    fn deep() -> ModelPart {
        let mut m = MeshDefinition::new();
        let mut parent = m.root();
        for n in 0..16 {
            parent = m.add_or_replace_child(parent, &format!("p{n}"),
                CubeListBuilder::create().tex_offs(0, 0).add_box([-1.; 3], [2.; 3]),
                PartPose::offset_and_rotation(n as f32, 2., 3., 0.1, 0.2, 0.3));
        }
        LayerDefinition::create(m, 16, 16).bake_root()
    }

    #[test]
    fn indexed_deep_tree_preserves_hierarchy_vertices_and_override_order() {
        let mut base = deep();
        let child = base.get_child_mut("p0").unwrap();
        child.visible = false;
        child.skip_draw = true;
        let list = KeptModelPart::from_tree(&base);
        assert_eq!(list.len(), 17);
        assert!(list[0].parent.is_none());
        assert!(!list[1].visible && list[1].skip_draw);
        let mut cur = &base;
        for (i, part) in list.iter().enumerate() {
            assert_eq!(part.pose, cur.store_pose());
            assert_eq!(part.polygons, cur.polygons);
            assert_eq!(part.visible, cur.visible);
            assert_eq!(part.skip_draw, cur.skip_draw);
            if i > 0 { assert_eq!(part.parent, Some((i - 1) as u32)); }
            if i < 16 { cur = cur.get_child(&format!("p{i}")).unwrap(); }
        }
        let mut wire = mod_api::wire::Writer::new();
        wire.put(&list);
        assert!(wire.error().is_none(), "{:?}", wire.error());
        let mut pose = pose_tree(&base);
        pose.get_child_mut("p0").unwrap().visible = true;
        let mut overrides = Vec::new();
        collect(&pose, &mut overrides);
        assert_eq!(overrides.len(), list.len());
        for (i, ov) in overrides.iter().enumerate() {
            assert_eq!(ov.index, i as u32);
            assert_eq!(ov.pose, list[i].pose);
        }
        assert!(overrides[1].visible);
    }

    #[test]
    fn hurt_is_per_draw_with_identical_fallback_and_unchanged_normal_path() {
        let base = deep();
        let cache = Cache::new();
        cache.handle.set(Some(KeptModel::new(5, base.part_count()))).unwrap();
        let posed = cache.pose(&base);
        let mut d = RecordingDraw { keep_ok: true, ..Default::default() };
        assert!(cache.draw(&mut d, &base, &posed, "test", 0xFFFFFF, true));
        assert!(cache.draw(&mut d, &base, &posed, "test", 0xFFFFFF, false));
        d.keep_ok = false;
        assert!(cache.draw(&mut d, &base, &posed, "test", 0xFFFFFF, true));
        assert!(cache.draw(&mut d, &base, &posed, "test", 0xFFFFFF, false));
        assert_eq!(d.calls, vec![("kept", true), ("kept", false), ("kept", true),
            ("tree", true), ("kept", false), ("tree", false)]);
    }
}
