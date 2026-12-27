//! Original Minnesota models, built on first use with the installed pack's
//! colors. Artwork is an identity check, independent of the sculpt's topology.

mod aquatic;
mod festival;
mod forest;
mod foundry;
mod gaze;
mod mammals;
mod model;
mod pouchid;
mod seams;
mod shading;
mod starter_sculpts;
mod wings;

use crate::regional_species::{
    BODY, CREST, HEAD, LEFT, LEFT_FOOT, LEFT_HIND, LEFT_TIP, RIGHT, RIGHT_CREST, RIGHT_FOOT,
    RIGHT_HIND, RIGHT_TIP, RegionalSpeciesArt,
};
pub(crate) use gaze::Gaze;
pub(crate) use model::Model;
use model::{DARK, INK, LIGHT, Point, WHITE};
pub(crate) use shading::apply_palette;

pub(crate) fn build(name: &str, art: &RegionalSpeciesArt) -> Option<Model> {
    // Require both full portrait banks. Partial installations must never
    // populate the global cache with the wrong species or a substitute.
    if art.front.len() != 56 * 56 / 4
        || art.back.len() != 48 * 48 / 4
        || art.front.iter().all(|&v| v == 0)
        || art.back.iter().all(|&v| v == 0)
    {
        return None;
    }
    let mut model = Model::new(art.palette, Gaze::for_species(name));
    for sculpt in [
        mammals::sculpt,
        wings::sculpt,
        aquatic::sculpt,
        forest::sculpt,
        foundry::sculpt,
        festival::sculpt,
    ] {
        if sculpt(&mut model, name) {
            model.finish();
            return Some(model);
        }
    }
    None
}
