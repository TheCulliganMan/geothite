//! Bind only displayed portraits to the offscreen camera. The cached source
//! image can also be in use by a move, transition or a classic-mode page.

use bevy::prelude::{Entity, Handle, Image, Local, Query, Rect, Res, Sprite, Vec2, With, Without};
use crystal_render_api::VisualPokemonModelPalette;
use crystal_voxel_view::{PortraitStudio, TrainerPortrait, is_regional_species};

use super::super::{party_follower, prepare_regional_species};
use super::{
    BevyRuntimeShell, PokemonSpriteSide, Portrait, Portraits, RenderedTilesetArt, SpriteFrame,
};

#[derive(Clone)]
pub(super) struct Identity {
    species: String,
    shiny: bool,
    back: bool,
    size: Vec2,
}

impl Portraits {
    pub(in super::super) fn register(
        &mut self,
        frame: &SpriteFrame,
        species: &str,
        side: PokemonSpriteSide,
        shiny: bool,
    ) {
        if is_regional_species(species) {
            self.models.insert(frame.handle.id(), Identity {
                species: species.to_owned(),
                shiny,
                back: side == PokemonSpriteSide::Back,
                size: frame.size,
            });
        }
    }

    pub(in super::super) fn copy_identity(&mut self, source: &Handle<Image>, copy: &SpriteFrame) {
        if let Some(mut identity) = self.models.get(&source.id()).cloned() {
            identity.size = copy.size;
            self.models.insert(copy.handle.id(), identity);
        }
    }
}

struct Prepared {
    identity: Identity,
    palette: Option<VisualPokemonModelPalette>,
}

impl Prepared {
    fn new(shell: &BevyRuntimeShell, identity: &Identity) -> Option<Self> {
        let palette = if identity.shiny {
            Some(party_follower::shiny_palette(shell, &identity.species)?)
        } else {
            None
        };
        prepare_regional_species(&shell.asset_root, &identity.species).then(|| Self {
            identity: identity.clone(),
            palette,
        })
    }
}

pub(in super::super) struct Selection {
    entity: Entity,
    source: Handle<Image>,
    source_rect: Option<Rect>,
    target: Option<Handle<Image>>,
    prepared: Option<Prepared>,
}

/// Track the selected image across retained UI frames. A failed pack read
/// leaves the source intact and retries only on a new selection.
pub(in super::super) fn show_model(
    art: Res<RenderedTilesetArt>,
    shell: Res<BevyRuntimeShell>,
    mut visible: Query<(Entity, &mut Sprite), With<Portrait>>,
    mut trainers: Query<(&TrainerPortrait, &mut Sprite), Without<Portrait>>,
    mut selected: Local<Option<Selection>>,
    mut studio: PortraitStudio,
) {
    let trainer = trainers.iter_mut().next().filter(|_| art.portraits.enabled);
    let current = visible.iter().find(|(entity, sprite)| {
        trainer.is_none() && art.portraits.enabled && (art.portraits.models.contains_key(&sprite.image.id())
            || selected.as_ref().is_some_and(|s| {
                s.entity == *entity && s.target.as_ref() == Some(&sprite.image)
            }))
    }).map(|(entity, sprite)| (entity, sprite.image.clone()));
    if let Some(previous) = selected.as_mut()
        && let Some((entity, image)) = &current
        && previous.source == *image
        && !visible.contains(previous.entity)
    {
        // The LCD can be recommitted each tick while the same rig stays up.
        previous.entity = *entity;
    }
    if let Some(previous) = selected.as_ref()
        && current.as_ref().is_none_or(|(entity, image)| {
            previous.entity != *entity
                || (previous.target.as_ref() != Some(image) && previous.source != *image)
        })
    {
        if let Ok((_, mut sprite)) = visible.get_mut(previous.entity)
            && previous.target.as_ref() == Some(&sprite.image)
        {
            sprite.image.clone_from(&previous.source);
            sprite.rect = previous.source_rect;
        }
        *selected = None;
    }
    if let Some((card, mut sprite)) = trainer {
        let printing = if let Some(intro) = &shell.pending_oak_intro {
            !intro.waiting_for_input && intro.visible_chars < intro.current_text.chars().count()
        } else {
            shell.field_text_reveal.as_ref().is_some_and(|reveal| {
                reveal.text.split('\u{1e}').nth(reveal.page_index)
                    .is_some_and(|page| reveal.visible_chars < page.chars().count())
            })
        };
        let target = studio.show_trainer(*card, printing);
        if sprite.image != target {
            sprite.image = target;
        }
        return;
    }
    let Some((entity, source)) = current else {
        studio.close();
        return;
    };
    let current = selected.get_or_insert_with(|| Selection {
        entity,
        prepared: art.portraits.models.get(&source.id()).and_then(|id| Prepared::new(&shell, id)),
        source,
        source_rect: None,
        target: None,
    });
    let Some(subject) = &current.prepared else {
        studio.close();
        return;
    };
    if let Some(image) = studio.show(
        &subject.identity.species, subject.palette, subject.identity.back,
    ) && let Ok((_, mut sprite)) = visible.get_mut(entity)
        && sprite.image != image
    {
        current.source_rect = sprite.rect;
        if let Some(rect) = sprite.rect {
            let ratio = Vec2::splat(PortraitStudio::SIDE as f32) / subject.identity.size;
            sprite.rect = Some(Rect::from_corners(rect.min * ratio, rect.max * ratio));
        }
        sprite.image.clone_from(&image);
        current.target = Some(image);
    }
}
