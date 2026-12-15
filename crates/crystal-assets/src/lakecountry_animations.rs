//! Lake Country move art and choreography. All drawings become ordinary OAM
//! objects in the pack. Clients use the same timeline and rasterizer.
mod bank;
mod choreography;
mod design;
mod drawing;
mod lakes;
mod motifs;
mod night;
mod scene;
mod sky;

pub(crate) use bank::install;
pub use design::NEW_MOVES;
