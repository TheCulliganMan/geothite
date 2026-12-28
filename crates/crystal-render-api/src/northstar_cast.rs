//! Northstar character designs for field sprites and articulated models.
mod bug_catcher;
mod civilian_looks;
mod crowd_wardrobes;
mod designs;
mod duty;
mod extended;
mod field_details;
mod heads;
mod ice_uniform;
mod outfits;
mod resident_looks;
mod route_looks;
mod walking;

#[cfg(test)]
mod tests;

pub use designs::{CAST, Cut, Design, Hair, Hat, Mark, look as field_design};
pub use field_details::{Gesture, Outerwear};
pub use extended::*;
pub use crowd_wardrobes::CROWD_WARDROBES;
use walking::Canvas;
pub use walking::Facing;
pub fn team_ice_source(source: &str) -> Option<&'static str> { ice_uniform::source(source) }

/// Resolve a regional field identity. Shared object names do not match.
pub fn find(source: &str) -> Option<&'static Design> {
    CAST.iter().chain(ICE_CREW.iter()).find(|design| design.source == source)
}


// The faction is comically bad at standing on its namesake. This presentation
// beat is only called by consumers after verifying actual seasonal ice. The
// clock never moves a gameplay actor, consumes RNG, or modifies a step.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum IceSlip { FlailLeft, FlailRight, Recover }
impl IceSlip {
    pub fn lean(self) -> f32 { match self { Self::FlailLeft => -1., Self::FlailRight => 1., Self::Recover => -0.32 } }
}
pub fn team_ice_slip(source:&str, tick:u64, actor_seed:u64)->Option<IceSlip> {
    team_ice_source(source)?;
    let phase=(tick.wrapping_add(actor_seed.wrapping_mul(17)))%79;
    match phase {
        0..=1 => Some(IceSlip::FlailLeft),
        2..=4 => Some(IceSlip::FlailRight),
        5..=6 => Some(IceSlip::Recover),
        _=>None
    }
}
#[cfg(test)]
#[test]
fn slips_are_brief_staggered_and_faction_only() {
    assert_eq!((0..79).filter(|&t|team_ice_slip("mn_portrait_ice_agent",t,0).is_some()).count(),7);
    assert_ne!(team_ice_slip("mn_portrait_ice_agent",0,0),team_ice_slip("mn_portrait_ice_agent",0,1));
    assert!((0..79).all(|t|team_ice_slip("mn_player_m",t,0).is_none()));
}
