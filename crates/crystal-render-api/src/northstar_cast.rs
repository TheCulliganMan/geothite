//! Northstar character designs for field sprites and articulated models.
mod designs;
mod field_details;
mod heads;
mod outfits;
mod walking;

#[cfg(test)]
mod tests;

pub use designs::{CAST, Cut, Design, Hair, Hat, Mark};
pub use field_details::{Gesture, Outerwear};
use walking::Canvas;
pub use walking::Facing;

/// Resolve a regional field identity. Shared object names do not match.
pub fn find(source: &str) -> Option<&'static Design> {
    CAST.iter().find(|design| design.source == source)
}
