//! Adapts upstream SkullSpiritParticle from AGPL source. The original sprite
//! is separately acquired from the pinned JAR, not included in this mod.
use mod_api::*;
use std::sync::Arc;
pub const KIND:&str="mutantmonsters:skull_spirit";
pub struct SkullParticle;
fn draw_random(seed:&mut u64)->f32{*seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);((*seed>>40)as u32)as f32/16_777_216.}
fn initialize(p:&mut ModParticle){let mut rng=p.position[0].to_bits()^p.position[1].to_bits().rotate_left(17)^p.position[2].to_bits().rotate_left(37)^p.velocity[0].to_bits().rotate_left(11);let color=1.-draw_random(&mut rng)*0.2;let scale=0.4+draw_random(&mut rng)*0.6;let base=0.1+draw_random(&mut rng)*0.1;p.state[0]=(base*scale)as f64;p.state[1]=1.;p.lifetime=(8./(draw_random(&mut rng)*0.8+0.2)*scale)as i32;p.lifetime=p.lifetime.max(1);p.rgba=[color,color,color,1.];}
impl ParticleProvider for SkullParticle{fn tick(&self,p:&mut ModParticle){if p.state[1]==0.{initialize(p);}if p.age>=p.lifetime{p.removed=true;return;}p.velocity[1]+=0.002;for i in 0..3{p.position[i]+=p.velocity[i];p.velocity[i]*=0.96;}p.size=p.state[0]as f32*(p.age as f32/p.lifetime as f32*32.).clamp(0.,1.);}}
pub fn register(event:&mut RegisterParticleProvidersEvent){event.providers.register(KIND.into(),Arc::new(SkullParticle));}
pub fn group(groups:&mut Vec<ParticleGroup>){groups.push(ParticleGroup{id:"mutantmonsters:skull_spirit_opaque".into(),blend:ParticleBlend::Opaque,particles:vec![KIND.into()]});}
#[cfg(test)]mod tests{use super::*;#[test]fn original_particle_limits(){let mut p=ModParticle{position:[1.,2.,3.],previous:[1.,2.,3.],velocity:[0.,0.,0.],age:1,lifetime:24,size:0.1,rgba:[1.;4],frame:0,removed:false,state:[0.;4]};SkullParticle.tick(&mut p);assert!((3..=40).contains(&p.lifetime));assert!((0.8..=1.).contains(&p.rgba[0]));assert!((0.04..=0.2).contains(&p.size));assert!(p.position[1]>2.);}}
