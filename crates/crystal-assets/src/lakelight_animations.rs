//! Lakelight attack art and choreography for the native battle object VM.

mod art;
mod bank;
mod choreography;

pub(crate) use bank::install;
pub use choreography::{LAKELIGHT_MOVES, programs};
