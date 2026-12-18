//! Opt-in pixel captures of otherwise transient animation phases.
use std::path::PathBuf;

use anyhow::{Context, Result};
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_core::northstar::weather::{Region, Season, Sky, Weather};
use crystal_core::state::DayCareState;
use crystal_core::systems::gift_pokemon::GiftPokemonRequest;
use image::{RgbaImage, imageops};

use super::super::{
    BevyRuntimeShell, casino, minnesota_battle_backdrop as duel, northstar_frontier,
};
use super::{
    Canvas, Destination, Page, Visit, angling, cabin, camera, camp, city, daybook::Shortcut,
    forecast, nursery, scenery, trailhead,
};

struct Gallery(PathBuf);

impl Gallery {
    fn write(&self, name: &str, frames: Vec<Vec<u8>>) -> Result<()> {
        let mut strip = RgbaImage::new(160 * 12, 144 * frames.len().div_ceil(12) as u32);
        let count = frames.len();
        for (i, rgba) in frames.into_iter().enumerate() {
            let frame = RgbaImage::from_raw(160, 144, rgba).context("LCD dimensions")?;
            if i == count / 2 {
                frame.save(self.0.join(format!("{name}.png")))?;
            }
            if count > 1 {
                imageops::replace(
                    &mut strip,
                    &frame,
                    160 * (i % 12) as i64,
                    144 * (i / 12) as i64,
                );
            }
        }
        if count > 1 {
            strip.save(self.0.join(format!("{name}-{count}-strip.png")))?;
        }
        Ok(())
    }
}

fn portrait(shell: &BevyRuntimeShell, species: &str, side: &str) -> Result<RgbaImage> {
    use super::super::PokemonSpriteSide;
    let side = if side == "back" {
        PokemonSpriteSide::Back
    } else {
        PokemonSpriteSide::Front
    };
    super::canvas::portraits(&shell.asset_root, species, false, side)?
        .into_iter()
        .next()
        .context("Battle portrait")
}

// Stage only the terrain and combatants. Read the roster through the same
// scripted encounter as the room, without walking a save through the League.
fn falls(gallery: &Gallery, shell: &BevyRuntimeShell) -> Result<()> {
    let start = shell.shell.snapshot()?.battle.context("Ryan's entrance")?;
    anyhow::ensure!(
        start.trainer_portrait.as_deref() == Some("mn_cabin_ryan") && start.enemy_party.len() == 6,
        "expected Ryan and the entire cabin team"
    );
    let back = portrait(shell, "voyagear", "back")?;
    let ryan = duel::ryan_portrait(&shell.asset_root)?;
    let show = |tag: &str, cue: &str, front: &RgbaImage, count: u32| {
        gallery.write(
            tag,
            (0..count)
                .map(|i| duel::with_portraits(cue, i * 2, &back, front).into_raw())
                .collect(),
        )
    };
    show("ryan-vs", "ryan-vs", &ryan, 78)?;
    for mon in &start.enemy_party {
        let id = mon.species.id.to_ascii_lowercase();
        let front = portrait(shell, &id, "front")?;
        let name = format!("ryan-{id}-{}", mon.level);
        show(&name, "MnRyansHouse", &front, 56)?;
    }
    let ace = start.enemy_party.last().context("Ryan's ace")?;
    let front = portrait(shell, &ace.species.id, "front")?;
    show("ryan-strike", "ryan-strike", &front, 55)?;
    show("ryan-result", "ryan-result", &ryan, 54)
}

pub(in crate::bevy_shell) fn paint(shell: &mut BevyRuntimeShell) -> Result<()> {
    let gallery = Gallery(
        std::env::var_os("CRYSTAL_OUTINGS_ART")
            .context("capture location")?
            .into(),
    );
    std::fs::create_dir_all(&gallery.0)?;
    if std::env::var_os("CRYSTAL_CABIN_ART").is_some() {
        return falls(&gallery, shell);
    }
    if std::env::var_os("CRYSTAL_ROD_ART").is_some() {
        for (name, frames) in angling::previews(&shell.asset_root) {
            gallery.write(name, frames)?;
        }
        for (name, frame) in angling::field_guide(shell) {
            gallery.write(&name, vec![frame])?;
        }
        if std::env::var_os("CRYSTAL_OUTINGS_SCHOOLS_ONLY").is_some() {
            return Ok(());
        }
        for (name, frames) in casino::pace_previews() {
            gallery.write(name, frames)?;
        }
        return Ok(());
    }
    let state = shell.shell.session_mut().state_mut();
    state.money = 12000;
    state.time.registers.hours = 19;
    for (i, species) in [
        "KINDLIT", "POUCHID", "LOOBIT", "CINDORE", "PUCKLET", "OATLET",
    ]
    .into_iter()
    .enumerate()
    {
        let request = GiftPokemonRequest {
            species_id: species.into(),
            level: 14,
            held_item_id: None,
            nickname: Some(species.into()),
            original_trainer_name: state.player_name.clone(),
            original_trainer_id: state.player_id,
            caught_data: None,
            source_script: "MnOutingsArt".into(),
            command_index: i,
            egg: false,
            dvs: Dv::from_non_hp(9, 12, 8 + i as u8, 15),
        };
        shell
            .runtime
            .data()
            .grant_gift_pokemon_to_state(state, request)?;
    }
    let mut care = DayCareState::default();
    care.man.pokemon = state.storage.party.pokemon[0].clone();
    care.lady.pokemon = state.storage.party.pokemon[1].clone();
    care.compatibility_score = 177;
    care.egg_present = true;
    let mut visit = Visit::new(shell);
    visit.reduced = false;
    visit.map = "MnMinneapolis".into();
    visit.sky = Sky {
        region: Region::Lakes,
        season: Season::Summer,
        weather: Weather::Aurora,
        hour: 22,
        depth: 0,
    };
    visit.visitor = Some("PUCKLET".into());
    let mut index = Canvas::new(true);
    trailhead::draw(
        &mut index,
        Destination::Camp,
        shell,
        &visit,
        angling::Spot::here(shell),
    );
    gallery.write("outings", vec![index.0.pixels()])?;
    let spot = angling::Spot::here(shell);
    for (name, shortcut) in [
        ("daybook", Shortcut::Book(Destination::Camera)),
        ("finds", Shortcut::Finds),
        ("trophy-case", Shortcut::Trophies),
        ("schedule", Shortcut::Schedule),
        ("pair", Shortcut::Pair),
        ("outlook", Shortcut::Later),
    ] {
        let page = shortcut.open(shell, &mut visit, spot);
        let mut canvas = Canvas::new(true);
        page.draw(&mut canvas, shell, &visit);
        gallery.write(name, vec![canvas.0.pixels()])?;
    }
    for (name, pixels) in casino::prize_previews()
        .into_iter()
        .chain(northstar_frontier::previews())
        .chain(cabin::previews(shell, &mut visit))
    {
        gallery.write(name, vec![pixels])?;
    }
    for (name, frames) in angling::previews(&shell.asset_root) {
        gallery.write(name, frames)?;
    }
    let mut pages: Vec<(&str, Box<dyn Page>)> = Vec::new();
    pages.push(("camp", Box::new(camp::Camp::new(shell, &mut visit, false))));
    pages.push((
        "partner",
        Box::new(camp::Camp::new(shell, &mut visit, true)),
    ));
    let mut kitchen = camp::Camp::new(shell, &mut visit, false);
    kitchen.input(shell, &mut visit, GameButton::Start)?;
    pages.push(("kitchen", Box::new(kitchen)));
    pages.push(("camera", Box::new(camera::Camera::new(shell, &mut visit))));
    pages.push(("district", Box::new(city::Town::new(shell, &mut visit))));
    pages.push(("forecast", Box::new(forecast::Forecast::default())));
    for (name, mut page) in pages {
        let mut frames = Vec::new();
        for i in 0..108 {
            visit.clock = i * 2;
            // Exercise only the isolated sheet controls. The overworld, campaign
            // and real save files are never given inputs.
            use GameButton::{A, Down, Start};
            let key = match (name, i) {
                ("partner", 12 | 23 | 34 | 45 | 56 | 67)
                | ("kitchen", 18 | 26 | 43 | 73)
                | ("camera", 37 | 64) => Some(A),
                ("camera", 13) => Some(Down),
                ("camera", 90) => Some(Start),
                _ => None,
            };
            if let Some(key) = key {
                page.input(shell, &mut visit, key)?;
            }
            let mut c = Canvas::new(true);
            page.draw(&mut c, shell, &visit);
            if matches!(
                (name, i),
                ("partner", 2) | ("camera", 17 | 74 | 102) | ("kitchen", 87)
            ) {
                let extra = match (name, i) {
                    ("partner", _) => "friendship",
                    ("kitchen", _) => "recipe",
                    (_, 17) => "viewfinder",
                    (_, 74) => "album",
                    _ => "assignments",
                };
                gallery.write(extra, vec![c.0.pixels.clone()])?;
            }
            frames.push(c.0.pixels());
        }
        gallery.write(name, frames)?;
    }
    gallery.write("cabin-tour", cabin::tour(shell, &mut visit))?;
    for (site, name) in ["glasshouse", "nursery"].into_iter().enumerate() {
        let frames = (0..95)
            .map(|i| {
                visit.clock = i * 2;
                let mut c = Canvas::new(true);
                nursery::draw_window(&mut c, site, 0, &care, &visit, visit.sky, true);
                c.0.pixels()
            })
            .collect();
        gallery.write(name, frames)?;
    }
    for (name, region, season, weather, hour) in [
        (
            "storm",
            Region::Superior,
            Season::Spring,
            Weather::Storm,
            16,
        ),
        ("snow", Region::Pines, Season::Winter, Weather::Snow, 14),
        (
            "prairie",
            Region::Prairie,
            Season::Autumn,
            Weather::Wind,
            17,
        ),
    ] {
        let sky = Sky {
            region,
            season,
            weather,
            hour,
            depth: 3,
        };
        let frames = (0..75)
            .map(|i| {
                let mut c = Canvas::new(true);
                scenery::shore(&mut c, sky, i * 2);
                scenery::air(&mut c, sky, i * 2);
                c.0.pixels()
            })
            .collect();
        gallery.write(name, frames)?;
    }
    let back = portrait(shell, "borealynx", "back")?;
    let front = portrait(shell, "voyagear", "front")?;
    for name in ["rimebrand", "wave", "pole-star", "kettle"] {
        let frames = (0..60)
            .map(|i| duel::with_portraits(name, i * 2, &back, &front).into_raw())
            .collect();
        gallery.write(name, frames)?;
    }
    Ok(())
}
