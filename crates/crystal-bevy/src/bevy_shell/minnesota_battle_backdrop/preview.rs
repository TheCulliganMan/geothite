//! Offscreen art fixtures. These never install a gameplay session, consume
//! RNG or touch party saves. The caller supplies the real pack portraits.
use anyhow::{Context, Result};
use bevy::prelude::{Assets, Image};
use crystal_assets::AssetRoot;
use crystal_core::battle::damage::Weather;
use crystal_core::northstar::weather::{Region, Season, Sky, Weather as Front};
use crystal_core::world::encounters::TimeOfDay;
use crystal_render_api::{SoudanStation, VisualSoudan};
use image::{RgbaImage, imageops};

use super::baptism;
use super::duel::{Duel, Entrance};
use super::spotlight::Strike;
use super::stage::{self, Setting};
use super::{Landscape, Scene, Shore};
use crate::bevy_shell::northstar_battle_motion::Element;
use crate::bevy_shell::{BattlePortraitTravel, RenderedTilesetArt, northstar_cast};

/// Resolve Ryan's cabin portrait through the production battle renderer.
/// The fixture supplies the player silhouette independently.
pub(in crate::bevy_shell) fn ryan_portrait(root: &AssetRoot) -> Result<RgbaImage> {
    let mut images = Assets::<Image>::default();
    let frame = northstar_cast::battle_frame(
        &mut RenderedTilesetArt::default(),
        root,
        "battle-trainer:mn_cabin_ryan",
        &mut images,
    )?;
    let pixels = images
        .get(&frame.handle)
        .and_then(|i| i.data.as_ref())
        .context("missing Ryan entry pixels")?;
    RgbaImage::from_raw(56, 56, pixels.clone()).context("expected 56 by 56 Ryan entry")
}

/// The native 160×144 scenic layer. Frame numbers are in 60 Hz script ticks.
pub(in crate::bevy_shell) fn capture(name: &str, frame: u32) -> Vec<u8> {
    let mut s = Scene::new(stage::scenery_phase(u128::from(frame) * 1_000 / 60));
    let setting = match name {
        baptism::HOUSE | "ryan-vs" | "ryan-strike" | "ryan-result" => Setting::Porch,
        "soudan" => Setting::Soudan(VisualSoudan {
            level: 8,
            station: SoudanStation::VentShaft,
        }),
        "soudan-stope" => Setting::Soudan(VisualSoudan {
            level: 27,
            station: SoudanStation::MontanaStope,
        }),
        "mill-vs" => Setting::Hall("MnMinneapolisGym".into()),
        "crown-result" => Setting::Hall("MnLeagueChampion".into()),
        map if map.starts_with("Mn")
            && !matches!(map, "MnMinneapolis" | "MnStPaul" | "MnStateFairgrounds"
                | "MnStPaulFair" | "MnSoudan" | "MnMaraisCedarApproach") =>
        {
            Setting::Hall(map.into())
        }
        _ => {
            let (landscape, period, near) = match name {
                "shower" => (Landscape::Harbor, TimeOfDay::Day, Shore::Rock),
                "dusk" => (Landscape::Superior, TimeOfDay::Night, Shore::Rock),
                "kettle" => (Landscape::Kettle, TimeOfDay::Morning, Shore::Rock),
                "rimebrand" => (Landscape::Pines, TimeOfDay::Night, Shore::Snow),
                map if map.starts_with("Mn") => (Landscape::at(map), TimeOfDay::Day, Shore::Grass),
                _ => (Landscape::Marais, TimeOfDay::Morning, Shore::Grass),
            };
            Setting::Outdoor {
                landscape,
                period,
                sky: Sky {
                    region: Region::Superior,
                    season: if near == Shore::Snow {
                        Season::Winter
                    } else {
                        Season::Summer
                    },
                    weather: if name == "dusk" {
                        Front::Aurora
                    } else {
                        Front::Fair
                    },
                    hour: if period == TimeOfDay::Night { 22 } else { 8 },
                    depth: u8::from(near == Shore::Snow),
                },
                snowy: near == Shore::Snow,
                frozen: false,
                flakes: near == Shore::Snow,
                rain: false,
                near,
                far: near,
            }
        }
    };
    let weather = if name == "shower" {
        Weather::Rain
    } else {
        Weather::None
    };
    setting.draw(&mut s, false, weather);
    match name {
        "mill-vs" | "ryan-vs" => {
            let duel = if name == "ryan-vs" {
                Duel::new("FISHER", baptism::FINAL, "RYAN", "NOVA")
            } else {
                Duel::new("MN_LEADER_AVRIN", "MN_GYM_3_MASTER", "AVRIN", "NOVA")
            };
            let cue = if frame < 73 {
                Entrance::Slide(frame as u8)
            } else {
                Entrance::FaceOff
            };
            duel.paint(&mut s, cue);
        }
        "crown-result" | "ryan-result" => {
            let duel = if name == "ryan-result" {
                Duel::new("FISHER", baptism::FINAL, "RYAN", "NOVA")
            } else {
                Duel::new("CHAMPION", "MN_CHAMPION", "CASEY", "NOVA")
            };
            duel.paint(
                &mut s,
                Entrance::Return {
                    frame: frame.min(64) as u8,
                    won: true,
                    still: false,
                },
            );
        }
        "pole-star" | "rimebrand" | "wave" | "ryan-strike" => {
            let (id, element, contact, length) = match name {
                "pole-star" | "ryan-strike" => ("POLE_STAR", Element::Electric, 36, 68),
                "rimebrand" => ("RIMEBRAND", Element::Fire, 59, 83),
                _ => ("PADDLE_SWEEP", Element::Water, 44, 76),
            };
            let cel = (frame % 120) as u16;
            if cel + 1 < length {
                Strike::fixture(id, element, cel, contact, length)
                    .paint(&mut s, matches!(setting, Setting::Porch));
            }
        }
        _ => {}
    }
    s.0.into_flattened()
}

/// Layer the two supplied portrait banks in their production positions. This
/// shows the portrait and scenery pass only, without VM objects or text.
pub(in crate::bevy_shell) fn with_portraits(
    name: &str,
    frame: u32,
    back: &RgbaImage,
    front: &RgbaImage,
) -> RgbaImage {
    let mut out = RgbaImage::from_raw(160, 144, capture(name, frame)).expect("battle LCD size");
    if matches!(name, "mill-vs" | "ryan-vs") && frame < 73 {
        let (player, enemy) = BattlePortraitTravel::Northstar.intro(frame as u8);
        for (pic, x, y) in [(back, player, 48), (front, enemy, 0)] {
            let mut silhouette = pic.clone();
            for pixel in silhouette.pixels_mut() {
                pixel.0[..3].fill(0);
            }
            imageops::overlay(&mut out, &silhouette, i64::from(x), y);
        }
    } else {
        let x = if matches!(name, "crown-result" | "ryan-result") {
            BattlePortraitTravel::Northstar.result_x(frame.min(24) as u8)
        } else {
            96
        };
        imageops::overlay(&mut out, front, i64::from(x), 0);
        imageops::overlay(&mut out, back, 16, 48);
    }
    out
}

#[test]
fn portrait_cues_reveal_the_field_and_leave_transparent_bank_pixels_intact() {
    let back = RgbaImage::new(48, 48);
    let front = RgbaImage::new(56, 56);
    for name in [
        "mill-vs",
        "ryan-vs",
        "ryan-result",
        "ryan-strike",
        baptism::HOUSE,
        "crown-result",
        "rimebrand",
        "wave",
        "pole-star",
        "kettle",
        "shower",
    ] {
        for t in [0, 14, 38, 61, 72, 100] {
            let image = super::with_portraits(name, t, &back, &front);
            assert_eq!(image.as_raw(), &super::capture(name, t));
            assert!(image.pixels().all(|p| p.0[3] == 255));
        }
    }
}
