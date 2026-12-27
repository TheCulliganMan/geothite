//! Northstar character designs for field sprites and articulated models.
mod bug_catcher;
mod civilian_looks;
mod designs;
mod duty;
mod extended;
mod field_details;
mod heads;
mod outfits;
mod resident_looks;
mod route_looks;
mod walking;

#[cfg(test)]
mod tests;

pub use designs::{CAST, Cut, Design, Hair, Hat, Mark, look as field_design};
pub use field_details::{Gesture, Outerwear};
pub use extended::*;
use walking::Canvas;
pub use walking::Facing;

/// Resolve a regional field identity. Shared object names do not match.
pub fn find(source: &str) -> Option<&'static Design> {
    CAST.iter().find(|design| design.source == source)
}
