//! The field switches travel modes in one update. Keep a rider's own
//! frame or hull visible until the weight has moved off it.

use bevy::color::Alpha;
use bevy::light::NotShadowCaster;
use bevy::prelude::{AlphaMode, Assets, Commands, Entity, Handle, MeshMaterial3d, StandardMaterial};

pub(crate) struct MountPaint {
    source: Handle<StandardMaterial>,
    fading: Option<(Handle<StandardMaterial>, f32)>,
}

impl MountPaint {
    pub(crate) fn new(source: Handle<StandardMaterial>) -> Self {
        Self { source, fading: None }
    }

    /// A rider and its moving parts share one temporary material. Respect
    /// the original tint and translucency of a remote player. Restore the
    /// shared material as soon as the rider is seated.
    pub(crate) fn show(
        &mut self,
        commands: &mut Commands,
        materials: &mut Assets<StandardMaterial>,
        parts: &[Entity],
        opacity: f32,
    ) {
        // A transparent material still writes a solid shadow. Stop writing
        // it during the fade so an empty hull can't leave a black outline.
        let hidden = opacity < 1.;
        let paint = if !hidden {
            if self.fading.take().is_none() {
                return;
            }
            &self.source
        } else if let Some((paint, alpha)) = &self.fading {
            if let Some(mut material) = materials.get_mut(paint) {
                material.base_color.set_alpha(*alpha * opacity);
            }
            return;
        } else {
            let Some(mut material) = materials.get(&self.source).cloned() else {
                return;
            };
            let alpha = material.base_color.alpha();
            material.alpha_mode = AlphaMode::Blend;
            material.base_color.set_alpha(alpha * opacity);
            &self.fading.insert((materials.add(material), alpha)).0
        };
        for &part in parts {
            let mut entity = commands.entity(part);
            entity.insert(MeshMaterial3d(paint.clone()));
            if hidden {
                entity.insert(NotShadowCaster);
            } else {
                entity.remove::<NotShadowCaster>();
            }
        }
    }
}
