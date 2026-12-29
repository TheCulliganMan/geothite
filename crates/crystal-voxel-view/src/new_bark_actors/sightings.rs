//! Pokémon briefly seen between the blades or at the surface of a lake.
//! Keep the presentation pool outside the object, terrain and interaction
//! lists. Only the final skin pass needs to see it.

use bevy::prelude::{Resource, Vec2};
use crystal_render_api::{VisualActor, VisualActorId, VisualWorldFrame};

use crate::regional_species;

#[derive(Default, Resource)]
pub struct FieldSightings {
    entries: Vec<Sighting>,
}

pub(super) struct Sighting {
    pub(super) actor: VisualActor,
    pub(super) cover: f32,
    pub(super) water: bool,
}

impl FieldSightings {
    /// Forget the previous presentation without releasing the small pool.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Publish a prepared local species at a fractional position in 16-pixel
    /// walking squares. A fully submerged or unavailable model leaves no card.
    pub fn place(
        &mut self,
        frame: &VisualWorldFrame,
        species: &str,
        patch: [u16; 2],
        position: Vec2,
        facing: Vec2,
        cover: f32,
        water: bool,
    ) {
        if !frame.active || !frame.map_id.starts_with("Mn") || cover >= 1.
            || !position.is_finite() || !cover.is_finite() || !facing.is_finite()
        {
            return;
        }
        let Some(rig) = regional_species::rig(species) else { return };
        let token = rig.species.name();
        if water && !regional_species::aquatic(token) {
            return;
        }
        let size = frame.tile_size * 2.;
        let local = position * 2. + Vec2::ONE - frame.grid_origin.as_vec2();
        let bounds = frame.grid_size.as_vec2();
        if local.min_element() < 1. || (bounds - local).min_element() < 1. {
            return;
        }
        let center = frame.center
            + (local - bounds * 0.5) * frame.tile_size * Vec2::new(1., -1.);
        // Map objects have u16 slots, the partner has bit 16 and connected
        // residents have bit 31. Our patch key stays local to the skin pass.
        let [x, y] = patch.map(u32::from);
        if x >= 1 << 15 || y >= 1 << 15 {
            return;
        }
        let id = VisualActorId::Object(0x4000_0000 | (y << 15) | x);
        self.entries.push(Sighting {
            actor: VisualActor {
                id,
                source_id: format!("species:{species}:{token}").into(),
                model_palette: None,
                texture: Default::default(),
                size,
                center,
                flip_x: false,
                above_priority: false,
                facing: facing.try_normalize(),
            },
            cover: cover.clamp(0., 1.),
            water,
        });
    }

    pub(super) fn models(&self) -> &[Sighting] {
        &self.entries
    }
}
