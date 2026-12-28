//! Animation timing and pose for the next combat milestone.
//! Adapted from AGPL MutantZombieModel.animateMelee and SlamGroundGoal in original 26.4.2.
//! Kept independent: do not install an attack hook until wave/cooldown tests pass.
use std::f32::consts::{PI,FRAC_PI_2};
pub const SLAM_TICKS:u16=25;
pub const AIM_LOCK_TICK:u16=8;
pub const IMPACT_TICK:u16=12;
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct SlamPose{
    pub torso_x:f32,
    pub arm_x:f32,
    pub right_arm_z:f32,
    pub lower_x:f32,
}
pub fn slam_pose(t:f32)->SlamPose{
    let t=t.clamp(0.,SLAM_TICKS as f32);
    if t<8.{
        let p=t/8.*FRAC_PI_2;
        let swing=-p.sin();let sway=p.cos();
        SlamPose{torso_x:swing*0.2,arm_x:swing*2.3,right_arm_z:sway*PI/8.,lower_x:swing*0.8}
    }else if t<12.{
        let p=(t-8.)/4.*FRAC_PI_2;
        let swing=-p.cos();let sway=p.sin();
        SlamPose{torso_x:swing*0.9+0.7,arm_x:swing*0.2-2.1,right_arm_z:sway*0.3,lower_x:swing+0.2}
    }else if t<16.{
        SlamPose{torso_x:0.7,arm_x:-2.1,right_arm_z:0.3,lower_x:0.2}
    }else if t<24.{
        let swing=((t-16.)/8.*FRAC_PI_2).cos();
        SlamPose{torso_x:swing*0.7,arm_x:-swing*2.1,right_arm_z:swing*(-0.09269908)+PI/8.,lower_x:swing*0.2}
    }else{SlamPose{torso_x:0.,arm_x:0.,right_arm_z:PI/8.,lower_x:0.}}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum SlamStep{Windup,LockDirection,Travel,Impact,Recover,Done}
pub fn slam_step(tick:u16)->SlamStep{
    match tick{0..=7=>SlamStep::Windup,AIM_LOCK_TICK=>SlamStep::LockDirection,
        9..=11=>SlamStep::Travel,IMPACT_TICK=>SlamStep::Impact,13..=24=>SlamStep::Recover,_=>SlamStep::Done}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn slam_events_exact(){assert_eq!(slam_step(8),SlamStep::LockDirection);assert_eq!(slam_step(12),SlamStep::Impact);assert_eq!(slam_step(25),SlamStep::Done);assert_eq!((0..=25).filter(|&t|slam_step(t)==SlamStep::Impact).count(),1);}
    #[test] fn pose_matches_original_keys(){let a=slam_pose(8.);assert!((a.arm_x+2.3).abs()<0.001);
        let b=slam_pose(12.);assert_eq!(b.torso_x,0.7);assert_eq!(b.arm_x,-2.1);
        let c=slam_pose(25.);assert_eq!(c.arm_x,0.);assert_eq!(c.lower_x,0.);}
    #[test] fn pose_continuous_across_keyframes(){for t in [8.,12.,16.,24.]{let a=slam_pose(t-0.001);let b=slam_pose(t);assert!((a.arm_x-b.arm_x).abs()<0.005);assert!((a.torso_x-b.torso_x).abs()<0.005);assert!((a.lower_x-b.lower_x).abs()<0.005);}}
}

/// Ground wave path from the original SeismicWave.createWaves, after target lock.
/// Returns x/z block positions, from two to eight blocks ahead, in propagation order.
/// Ground-height sampling/terrain effects are deliberately left to the server bridge.
pub fn wave_cells(origin:[f64;2],direction:[f64;2])->Vec<[i32;2]>{wave_cells_from(origin,direction,2.)}
pub fn wave_cells_from(origin:[f64;2],direction:[f64;2],start_distance:f64)->Vec<[i32;2]>{
    let d=direction[0].hypot(direction[1]);
    if !d.is_finite()||d<=1e-6||!origin.iter().all(|x|x.is_finite()&&x.abs()<30_000_000.){return Vec::new();}
    let dir=[direction[0]/d,direction[1]/d];
    let start=[(origin[0]+dir[0]*start_distance).floor() as i32,(origin[1]+dir[1]*start_distance).floor() as i32];
    let end=[(origin[0]+dir[0]*8.).floor() as i32,(origin[1]+dir[1]*8.).floor() as i32];
    let delta=[(end[0]-start[0]).abs(),(end[1]-start[1]).abs()];
    let step=[if end[0]<start[0]{-1}else{1},if end[1]<start[1]{-1}else{1}];
    let mut x=start[0];let mut z=start[1];let mut out=vec![start];
    if delta[0]>=delta[1]{
        let mut err=delta[0];
        for _ in 0..delta[0]{x+=step[0];err+=delta[1]*2;if err>delta[0]*2{z+=step[1];err-=delta[0]*2;}out.push([x,z]);}
    }else{
        let mut err=delta[1];
        for _ in 0..delta[1]{z+=step[1];err+=delta[0]*2;if err>delta[1]*2{x+=step[0];err-=delta[1]*2;}out.push([x,z]);}
    }
    out
}
#[cfg(test)]
mod wave_tests{
    use super::*;
    #[test]fn cardinal_exact(){assert_eq!(wave_cells([0.5,0.5],[0.,1.]),vec![[0,2],[0,3],[0,4],[0,5],[0,6],[0,7],[0,8]]);}
    #[test]fn direction_and_bounded_length(){for dir in [[1.,1.],[-7.,3.],[2.,-3.],[-1.,0.]]{
        let v=wave_cells([0.5,0.5],dir);assert!(!v.is_empty()&&v.len()<=10);
        for w in v.windows(2){let dx=(w[1][0]-w[0][0]).abs();let dz=(w[1][1]-w[0][1]).abs();assert!(dx<=1&&dz<=1&&dx+dz>0);}
    }}
    #[test]fn rejects_invalid_direction(){assert!(wave_cells([0.5,0.5],[0.,0.]).is_empty());assert!(wave_cells([0.5,0.5],[f64::NAN,1.]).is_empty());}
}

/// Independent bounded random draws for WASM combat until a mob-specific RNG handle is exposed.
/// SplitMix64 avoids moving the world's random stream.
pub fn attack_rand(seed:&mut u64,bound:u32)->u32{
    if bound==0{return 0;}
    *seed=seed.wrapping_add(0x9e3779b97f4a7c15);
    let mut z=*seed;
    z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);
    ((z^(z>>31))%bound as u64) as u32
}
#[cfg(test)]
mod rng_tests{
    #[test]fn random_ranges_stay_bounded(){let mut seed=12;for _ in 0..1000{assert!(super::attack_rand(&mut seed,4)<4);assert!(super::attack_rand(&mut seed,3)<3);}}
}

