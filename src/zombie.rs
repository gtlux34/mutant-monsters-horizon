//! Pure state machine for the upstream 26.4.2 zombie death/revival contract.
//! Source: MutantZombie.java, commit 5e5c1aec8cc9cf83626264272661fdb3ba23da3b (AGPL).
//! Integration must persist state per entity and prevent template death/removal.
pub const INITIAL_LIVES: u8=3;
pub const REVIVE_TICKS: u16=140;
pub const FINAL_DEATH_TICKS:u16=100;
pub const REVIVAL_HEALTH_FRACTION:f32=0.25;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum State { Alive, Downed{ticks_left:u16}, FinalDeath{ticks_left:u16}, Removed }
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Transition { None, Revived{health_fraction:f32}, Remove }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Revival { state:State, remaining:u8 }

impl Default for Revival {
    fn default()->Self{Self::new(INITIAL_LIVES)}
}
impl Revival {
    pub fn new(remaining:u8)->Self{Self{state:State::Alive,remaining}}
    pub fn state(&self)->State{self.state}
    pub fn remaining(&self)->u8{self.remaining}
    fn final_death(&mut self){self.remaining=0;self.state=State::FinalDeath{ticks_left:FINAL_DEATH_TICKS};}
    pub fn lethal_hit(&mut self,burning:bool){
        if self.state!=State::Alive{return}
        if burning || self.remaining==0 {self.final_death();}
        else{self.state=State::Downed{ticks_left:REVIVE_TICKS};}
    }
    pub fn ignite(&mut self){
        if matches!(self.state,State::Downed{..}){self.final_death();}
    }
    pub fn tick(&mut self)->Transition{
        match self.state{
            State::Alive|State::Removed=>Transition::None,
            State::Downed{ticks_left:1}=>{
                self.remaining=self.remaining.saturating_sub(1);
                self.state=State::Alive;Transition::Revived{health_fraction:REVIVAL_HEALTH_FRACTION}
            }
            State::Downed{ticks_left}=>{
                self.state=State::Downed{ticks_left:ticks_left-1};Transition::None
            }
            State::FinalDeath{ticks_left:1}=>{
                self.state=State::Removed;Transition::Remove
            }
            State::FinalDeath{ticks_left}=>{
                self.state=State::FinalDeath{ticks_left:ticks_left-1};Transition::None
            }
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn revive_at_140_ticks(){let mut x=Revival::default(); x.lethal_hit(false); for _ in 0..139{assert_eq!(x.tick(),Transition::None);} assert_eq!(x.remaining(),3); assert_eq!(x.tick(),Transition::Revived{health_fraction:0.25}); assert_eq!(x.remaining(),2); assert_eq!(x.state(),State::Alive);}
    #[test]fn fire_at_lethal_hit(){let mut x=Revival::default();x.lethal_hit(true);assert_eq!(x.state(),State::FinalDeath{ticks_left:100});assert_eq!(x.remaining(),0);}
    #[test]fn fire_while_downed(){let mut x=Revival::default();x.lethal_hit(false);x.ignite();assert_eq!(x.state(),State::FinalDeath{ticks_left:100});}
    #[test]fn exactly_three_revivals(){let mut x=Revival::default();for _ in 0..3{x.lethal_hit(false);for _ in 0..140{x.tick();}assert_eq!(x.state(),State::Alive);} x.lethal_hit(false);assert_eq!(x.state(),State::FinalDeath{ticks_left:100});}
    #[test]fn repeated_hit_does_not_reset_down_timer(){let mut x=Revival::default();x.lethal_hit(false);x.tick();x.lethal_hit(false);assert_eq!(x.state(),State::Downed{ticks_left:139});}
    #[test]fn final_death_removes_once_at_100(){let mut x=Revival::new(0);x.lethal_hit(false);for _ in 0..99{assert_eq!(x.tick(),Transition::None);}assert_eq!(x.tick(),Transition::Remove);assert_eq!(x.tick(),Transition::None);}
}
