//! Original AGPL MutantZombieModel.animateRoar pose equations; gameplay bridge follows.
use std::f32::consts::{PI,FRAC_PI_2};
pub const ROAR_TICKS:u16=120;
pub const ROAR_DAMAGE_TICK:u16=10;
pub fn resurrection_tick(t:u16)->bool{(20..80).contains(&t)&&t%10==0}
#[derive(Debug,Default,Clone,Copy)]
pub struct RoarPose{pub waist_x:f32,pub chest_x:f32,pub chest_y:f32,pub head_x:f32,pub head_y:f32,pub head_z:f32,pub arm_x:f32,pub right_arm_y:f32,pub right_arm_z:f32,pub lower_x:f32,pub right_leg_y:f32}
pub fn roar_pose(time:f32)->RoarPose{
 let t=time.clamp(0.,ROAR_TICKS as f32);let mut p=RoarPose::default();
 if t<10.{let f=t/10.;let a=(f*FRAC_PI_2).sin();p.waist_x=a*0.2;p.chest_x=a*0.4;p.chest_y=(f*PI*PI/8.).sin()*0.06;p.head_x=a*0.8;p.arm_x=-a*1.2;p.right_arm_z=a*0.6;p.lower_x=-a*0.8;}
 else if t<15.{let f=(t-10.)/5.*FRAC_PI_2;let a=f.cos();let s=f.sin();p.waist_x=a*0.39634955-PI/16.;p.chest_x=a*0.6-0.2;p.head_x=a-0.2;p.arm_x=1.-a*2.2;p.right_arm_y=s*0.4;p.right_arm_z=0.6;p.lower_x=0.2-a;p.right_leg_y=s*0.3;}
 else if t<75.{p.waist_x=-PI/16.;p.chest_x=-0.2;p.head_x=-0.2;p.arm_x=1.;p.right_arm_y=0.4;p.right_arm_z=0.6;p.lower_x=0.2;p.right_leg_y=0.3;}
 else if t<90.{let a=((t-75.)/15.*FRAC_PI_2).cos();p.waist_x=0.5-a*0.69634956;p.chest_x=0.5-a*0.7;p.head_x=0.4-a*0.6;p.arm_x=a*2.6-1.6;p.right_arm_y=a*0.4;p.right_arm_z=a*0.99269915-PI/8.;p.lower_x=0.8-a*0.6;p.right_leg_y=a*0.3;}
 else {let a=if t<110.{1.}else{((t-110.)/10.*FRAC_PI_2).cos().max(0.)};p.waist_x=a*0.5;p.chest_x=a*0.5;p.head_x=a*0.4;p.arm_x=-1.6*a;p.right_arm_z=-PI/8.*a;p.lower_x=0.8*a;}
 if (10.0..75.0).contains(&t){let phase=(t-10.)/65.*PI*8.;let a=phase.sin();let s=(phase+PI/4.).sin();p.head_y=a*0.5-s*0.2;p.head_z=-a*0.5;p.chest_y+=s*0.06;}
 p
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn roar_timing(){assert_eq!((0..=120).filter(|&t|resurrection_tick(t)).collect::<Vec<_>>(),vec![20,30,40,50,60,70]);assert_eq!(ROAR_DAMAGE_TICK,10);}
 #[test]fn roar_keys(){let a=roar_pose(0.);assert_eq!(a.arm_x,0.);let a=roar_pose(45.);assert_eq!(a.arm_x,1.);assert_eq!(a.right_leg_y,0.3);let a=roar_pose(100.);assert_eq!(a.arm_x,-1.6);assert!(roar_pose(120.).arm_x.abs()<1e-6);}
 #[test]fn finite_throughout(){for i in 0..=1200{let p=roar_pose(i as f32/10.);assert!(p.waist_x.is_finite()&&p.arm_x.is_finite()&&p.head_y.is_finite());}}
}
