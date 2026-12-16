//! The Fly selector shares the walking atlas. Only unlocked stops get
//! landing lights. The moving bird is a separate, presentation-only sprite.
use anyhow::{Context, Result};
use bevy::prelude::{
    Assets, Commands, Component, Handle, Image, Query, Res, Sprite, Transform, Vec2, default,
};
use crystal_runtime::{RuntimeFlyDestinationKey, RuntimeShellSnapshot};

use super::screen::art::{map, player_marker, point};
use super::stop_name;
use crate::bevy_shell::battle_panel::Panel;
use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, LAKE, MINT, NIGHT, Screen};
use crate::bevy_shell::{
    self as ui, BevyRuntimeShell, FieldCommandMarker, PLAYFIELD_LEFT, PLAYFIELD_TOP,
    PresentedFullscreenFrameSource, RenderedTilesetArt, SOURCE_TILE_SIZE, TILE_SIZE,
    minnesota_atlas_routes::Stop, northstar_journal, northstar_opening,
};

#[derive(Clone, Copy)]
struct Arc {
    launch: Vec2,
    landing: Vec2,
}

impl Arc {
    fn at(self, t: f32) -> Vec2 {
        let distance = self.launch.distance(self.landing);
        let mut p = self.launch.lerp(self.landing, t);
        // Bow east on north-south runs, where a purely vertical parabola
        // would send the bird back over its own trail.
        let bend = 4. * t * (1. - t);
        if (self.launch.x - self.landing.x).abs() < 9. {
            p.x += bend * (distance * 0.38).clamp(5., 18.);
        } else {
            let height = (distance * 0.28).clamp(6., 24.);
            let headroom = self.launch.y.min(self.landing.y) - 20.;
            p.y -= bend * height.min(headroom);
        }
        p.clamp(Vec2::new(6., 20.), Vec2::new(153., 101.)).round()
    }

    fn trail(self, lcd: &mut Screen) {
        let count = (self.launch.distance(self.landing) / 4.).ceil() as usize;
        for i in 1..count {
            let p = self.at(i as f32 / count as f32);
            let (x, y) = (p.x as usize, p.y as usize);
            lcd.rect(x - 1, y - 1, 3, 3, NIGHT);
            lcd.rect(x, y, 1, 1, CREAM);
        }
    }
}

#[derive(Component)]
pub(in crate::bevy_shell) struct Flight {
    path: Arc,
    poses: [Handle<Image>; 3],
}

fn wings(pose: usize) -> Panel {
    let mut bird = Panel::new(13, 9);
    for i in 0..5 {
        let y = match pose {
            0 => 1 + i / 2,
            1 => 3,
            _ => 7 - i / 2,
        };
        bird.rect(1 + i, y - 1, 2, 3, NIGHT);
        bird.rect(1 + i, y, 2, 1, MINT);
    }
    bird.rect(0, 3, 4, 3, NIGHT);
    bird.rect(1, 4, 4, 1, CREAM);
    bird.rect(3, 3, 8, 4, NIGHT);
    bird.rect(4, 4, 6, 2, CREAM);
    bird.rect(8, 1, 4, 4, NIGHT);
    bird.rect(9, 2, 2, 1, CREAM);
    bird.rect(9, 3, 1, 1, CREAM);
    bird.rect(11, 3, 2, 1, GOLD);
    bird.rect(4, 4, 2, 1, LAKE);
    bird
}

pub(in crate::bevy_shell) fn animate(
    shell: Res<BevyRuntimeShell>,
    mut flights: Query<(&Flight, &mut Sprite, &mut Transform)>,
) {
    for (flight, mut sprite, mut transform) in &mut flights {
        let tick = shell.lcd_animation_frame;
        let t = (tick % 150) as f32 / 149.;
        let p = flight.path.at(t);
        let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
        transform.translation.x = PLAYFIELD_LEFT + (p.x + 0.5) * scale;
        transform.translation.y = PLAYFIELD_TOP - (p.y + 0.5) * scale;
        let pose = [0, 1, 2, 1][((tick / 6) % 4) as usize];
        if sprite.image != flight.poses[pose] {
            sprite.image.clone_from(&flight.poses[pose]);
        }
    }
}

fn position(stop: &Stop) -> Vec2 {
    let (x, y) = point(stop);
    Vec2::new(f32::from(x), f32::from(y))
}

fn destination<'a>(stops: &'a [Stop], key: &RuntimeFlyDestinationKey) -> Option<&'a Stop> {
    // A town may share its landmark constant with a road in older packs.
    let name = ui::fly_destination_label(key);
    stops
        .iter()
        .find(|s| s.route.is_none() && s.landmark.name == name)
        .or_else(|| stops.iter().find(|s| s.landmark.constant == key.label))
}

fn preview(lcd: &mut Screen, stop: &Stop, selected: usize, count: usize) -> Result<()> {
    let scene = northstar_journal::panorama(&stop.landmark.constant);
    lcd.rect(0, 106, 160, 38, NIGHT);
    lcd.rect(0, 106, 160, 1, GOLD);
    lcd.rect(2, 109, 40, 33, CREAM);
    for row in 0..29 {
        let from = ((scene.focus.1 + row) * 160 + scene.focus.0 - 18) * 4;
        let to = ((111 + row) * 160 + 4) * 4;
        lcd.pixels[to..to + 144].copy_from_slice(&scene.pixels[from..from + 144]);
    }
    lcd.text(45, 110, "FLY TO", GOLD)?;
    let index = format!("{}/{count}", selected + 1);
    lcd.text(155 - index.len() * 6, 110, &index, MINT)?;
    let name = ui::compact_scene_label(&stop_name(stop), 19);
    lcd.text(45, 121, &name, CREAM)?;
    lcd.text(45, 133, "A FLY", MINT)?;
    lcd.text(119, 133, "B BACK", GOLD)
}

pub(in crate::bevy_shell) fn show(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    keys: &[RuntimeFlyDestinationKey],
    selected: usize,
) -> Result<()> {
    let stops = &shell.minnesota_atlas;
    let cursor = ui::visible_pokegear_initial_cursor_index(snapshot, true)?;
    let here = stops
        .iter()
        .find(|s| s.cursor == cursor)
        .context("Fly origin missing")?;
    let to = destination(stops, &keys[selected]).context("Fly landing missing")?;
    let mut lcd = Screen::new(true);
    lcd.rect(0, 0, 160, 15, NIGHT);
    lcd.rect(0, 14, 160, 1, MINT);
    player_marker(&mut lcd, (6, 7));
    lcd.text(13, 4, "YOU", MINT)?;
    lcd.text(36, 4, &ui::compact_scene_label(&stop_name(here), 20), CREAM)?;
    map(&mut lcd, stops, here, None, &[], None);
    let path = Arc {
        launch: position(here),
        landing: position(to),
    };
    path.trail(&mut lcd);
    for landing in keys.iter().filter_map(|key| destination(stops, key)) {
        let (x, y) = point(landing);
        let (x, y) = (x as usize, y as usize);
        lcd.rect(x - 2, y - 2, 5, 5, NIGHT);
        lcd.rect(x - 1, y - 1, 3, 3, GOLD);
        lcd.rect(x, y, 1, 1, CREAM);
    }
    player_marker(&mut lcd, point(here));
    let (x, y) = point(to);
    for dx in [-1, 1] {
        for dy in [-1, 1] {
            let x = (x + dx * 4) as usize;
            let y = (y + dy * 4) as usize;
            lcd.rect(x - 1, y - 1, 3, 3, NIGHT);
            lcd.rect(x, y, 1, 1, GOLD);
        }
    }
    // The western margin stays clear of every landing and road.
    lcd.rect(2, 17, 38, 12, NIGHT);
    lcd.rect(5, 21, 3, 3, GOLD);
    lcd.text(11, 19, "LAND", CREAM)?;
    preview(&mut lcd, to, selected, keys.len())?;
    let frame = ui::trainer_card_sprite_frame(lcd.pixels(), images);
    ui::commit_presented_fullscreen_frame(
        commands,
        art,
        &frame,
        PresentedFullscreenFrameSource::Transient,
        3.4,
        images,
    )?;
    if path.launch != path.landing && !northstar_opening::prefers_reduced_motion() {
        let poses = std::array::from_fn(|i| wings(i).texture(images, &mut None));
        let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
        commands.spawn((
            Sprite {
                image: poses[0].clone(),
                custom_size: Some(Vec2::new(13., 9.) * scale),
                flip_x: path.landing.x < path.launch.x,
                ..default()
            },
            Transform::from_xyz(0., 0., 3.7),
            Flight { path, poses },
            FieldCommandMarker,
        ));
    }
    Ok(())
}
