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
mod ranger_looks;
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
