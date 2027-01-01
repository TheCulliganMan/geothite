//! Native arena. The field's normal text and input systems stay in charge.
//! This whole module is excluded from the classic client.
mod labels;
use bevy::prelude::{Color, Commands, Component, Query, Res, Sprite, Transform, Vec2, With};
use crystal_voxel_view::{PortraitStudio, RingFrame, Shot};

use super::Phase;
use crate::bevy_shell::{
    BevyRuntimeShell, FieldCommandMarker, PLAYER_GENDER_FEMALE, PLAYFIELD_HEIGHT, PLAYFIELD_WIDTH,
    RenderedTilesetArt, northstar_lcd, party_follower, player_field, prepare_regional_species,
};

#[derive(Component)]
pub(in crate::bevy_shell) struct Window;

pub(in crate::bevy_shell) fn attach(commands: &mut Commands, shell: &BevyRuntimeShell) {
    let Some(game) = &shell.show else { return };
    commands.spawn((
        Sprite::from_color(
            Color::srgb(0.05, 0.10, 0.18),
            Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT),
        ),
        Transform::from_xyz(0., 0., 3.55),
        FieldCommandMarker,
        Window,
    ));
    labels::draw(commands, game, shell.shell.session().state());
}

pub(in crate::bevy_shell) fn present(
    shell: Res<BevyRuntimeShell>,
    mut window: Query<&mut Sprite, With<Window>>,
    art: Res<RenderedTilesetArt>,
    mut studio: PortraitStudio,
) {
    let Some(g) = shell.show.as_ref().filter(|_| art.portraits.enabled) else {
        studio.close();
        return;
    };
    let state = shell.shell.session().state();
    let remembered = if g.phase == Phase::Gallery {
        state.northstar.show.portraits[g.cursor].as_ref()
    } else {
        None
    };
    let contestant = match g.phase {
        Phase::Act => g.current(),
        Phase::Award => g.podium()[0],
        _ => 0,
    };
    let entrant = &g.entrants[contestant];
    let (species, shiny) = remembered.map_or((entrant.species.as_str(), entrant.shiny), |w| {
        (w.species.as_str(), w.shiny)
    });
    let Ok(mut window) = window.single_mut() else {
        return;
    };
    if !prepare_regional_species(&shell.asset_root, species) {
        return;
    }
    let palette = if shiny {
        party_follower::shiny_palette(&shell, species)
    } else {
        None
    };
    let handler = if contestant == 0 {
        if state.player_gender == PLAYER_GENDER_FEMALE {
            "mn_player_f"
        } else {
            "mn_player_m"
        }
    } else {
        match g.entrants[contestant].name.as_str() {
            "Nell" => "mn_var_photographer",
            "Gus" => "mn_var_forester",
            "Mara" => "mn_var_botanist",
            "Dale" => "mn_var_camp_cook",
            "Rae" => "mn_var_orchard_keeper",
            "Otis" => "mn_var_beekeeper",
            "Fern" => "mn_var_forager",
            _ => "mn_var_runner",
        }
    };
    let mut accessory = g.record(state).accessory;
    let w = &g.course;
    let shot = match g.phase {
        Phase::Walk => Shot::Course {
            handler: w.trainer,
            partner: w.partner,
            mark: w.target(),
            facing: w.facing,
        },
        Phase::Care | Phase::Inspection => Shot::Inspection,
        Phase::Act => {
            let Some(o) = &g.outcome else { return };
            if g.current() != 0 {
                accessory = 0;
            }
            Shot::Routine {
                effect: o.effect,
                score: o.points,
                ovation: o.ovation,
            }
        }
        Phase::Award => {
            accessory = g.rank as u8 + 1;
            Shot::Award
        }
        Phase::Gallery if remembered.is_some() => {
            accessory = remembered.map_or(0, |w| w.rank + 1);
            Shot::Award
        }
        _ => Shot::Entrance,
    };
    let frame = RingFrame {
        species,
        palette,
        shot,
        accessory,
        handler,
        style: state
            .player_appearance
            .filter(|_| contestant == 0)
            .map(player_field::style),
        elapsed: g.age() as f32 / 60.,
        time: if g.reduced { 0. } else { g.clock as f32 / 60. },
        glyph: northstar_lcd::letter,
    };
    if let Some(image) = studio.show_ring(frame) {
        window.image = image;
        window.color = bevy::prelude::Color::WHITE;
    }
}
