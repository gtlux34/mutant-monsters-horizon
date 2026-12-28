//! AGPL upstream throw animation equations. Right-arm double application in final original
//! branch is preserved deliberately; unit tests cover keyframes and bounded velocity.
use std::f32::consts::{PI,FRAC_PI_2};
pub const LEAP_TICK:u16=15;pub const MAX_TICKS:u16=100;pub const FINISH_TICKS:u16=10;
#[derive(Clone,Copy,Debug,Default)]pub struct ThrowPose{pub waist:f32,pub chest:f32,pub arm_x:[f32;2],pub arm_y:[f32;2],pub arm_z:[f32;2],pub lower:f32,pub leg:f32}
pub fn pose(t:f32,hit:Option<f32>,finish:Option<f32>)->ThrowPose{
 let mut p=ThrowPose::default();
 if t<3.{let a=(t/3.*FRAC_PI_2).sin();p.chest=-a*0.4;p.arm_x=[-a*1.8;2];p.arm_z=[-a*PI/8.,a*PI/8.];}
 else if t<5.{p.chest=-0.4;p.arm_x=[-1.8;2];p.arm_z=[-PI/8.,PI/8.];}
 else if t<8.{let x=(t-5.)/3.*FRAC_PI_2;let a=x.cos();let l=x.sin();p.waist=l*0.2;p.chest=0.2-a*0.6;p.arm_x=[0.4-a*2.2;2];p.arm_z=[-a*PI/8.,a*PI/8.];p.lower=-l*0.4;}
 else if t<10.{p.waist=0.2;p.chest=0.2;p.arm_x=[0.4;2];p.lower=-0.4;}
 else if t<15.{let x=(t-10.)/5.*FRAC_PI_2;let a=x.cos();p.waist=a*0.39634955-PI/16.;p.chest=a*0.8-0.6;p.arm_x=[a*3.-2.6;2];p.lower=-a*0.4;p.leg=x.sin()*0.6;}
 else if hit.is_none(){p.waist=-PI/16.;p.chest=-0.6;p.arm_x=[-2.6;2];p.leg=0.6;}
 else if let Some(h)=hit.filter(|h|*h<5.){let x=h/3.*FRAC_PI_2;let a=x.cos();let l=x.sin();p.waist=0.2-a*0.39634955;p.chest=0.2-a*0.8;p.arm_x=[-(a*2.2+0.4);2];p.arm_y=[-l*PI/8.,l*PI/8.];p.arm_z=[l*0.4,-l*0.4];p.lower=l*0.2;p.leg=a*0.8-0.2;}
 else if finish.is_none(){p.waist=0.2;p.chest=0.2;p.arm_x=[-0.4;2];p.arm_y=[-PI/8.,PI/8.];p.arm_z=[0.4,-0.4];p.lower=0.2;p.leg=-0.2;}
 else if let Some(f)=finish.filter(|f|*f<10.){let a=(f/10.*FRAC_PI_2).cos();p.waist=a*0.2;p.chest=a*0.2;p.arm_x=[-a*0.8,0.];p.lower=a*0.2;p.leg=-a*0.2;}
 p
}
pub fn leap_velocity(from:[f64;3],to:[f64;3])->Option<[f64;3]>{let [x,y,z]=[to[0]-from[0],to[1]-from[1],to[2]-from[2]];let d=x.hypot(y).hypot(z);if !d.is_finite()||d<1e-6{return None;}Some([x/d*3.4,y/d*1.4,z/d*3.4])}
#[cfg(test)]mod tests{use super::*;#[test]fn original_keys(){assert_eq!(pose(3.,None,None).arm_x,[-1.8;2]);assert_eq!(pose(15.,None,None).arm_x,[-2.6;2]);assert_eq!(pose(22.,Some(7.),None).arm_x,[-0.4;2]);assert_eq!(pose(35.,Some(12.),Some(10.)).arm_x,[0.;2]);}#[test]fn leap_valid(){assert_eq!(leap_velocity([0.;3],[1.,0.,0.]),Some([3.4,0.,0.]));assert_eq!(leap_velocity([0.;3],[0.;3]),None);}}
