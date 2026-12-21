//! Gym matchup card drawn on the same native canvas as the field transition.

mod relay;
mod vignette;

use super::art::Canvas;
use crate::bevy_shell::{minnesota_badges, northstar_journal::glyph};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Gym(u8);

struct Design {
    battle: &'static str,
    map: &'static str,
    name: &'static str,
    city: &'static str,
    dark: u32,
    middle: u32,
    light: u32,
}

const DESIGNS: [Design; 8] = [
    Design {
        battle: "MN_GYM_1",
        map: "MnRochesterGym",
        name: "VAREL",
        city: "ROCHESTER",
        dark: 0x243342,
        middle: 0x3e6a72,
        light: 0xf4c172,
    },
    Design {
        battle: "MN_GYM_2",
        map: "MnMankatoGym",
        name: "TORVEN",
        city: "MANKATO",
        dark: 0x44302e,
        middle: 0x915735,
        light: 0xf1c481,
    },
    Design {
        battle: "MN_GYM_3",
        map: "MnMinneapolisGym",
        name: "AVRIN",
        city: "MINNEAPOLIS",
        dark: 0x2d2945,
        middle: 0x535099,
        light: 0xf0df74,
    },
    Design {
        battle: "MN_GYM_4",
        map: "MnStPaulGym",
        name: "BRANNIC",
        city: "ST. PAUL",
        dark: 0x2d3140,
        middle: 0x546577,
        light: 0xe8be8b,
    },
    Design {
        battle: "MN_GYM_5",
        map: "MnStCloudGym",
        name: "SAVEN",
        city: "ST. CLOUD",
        dark: 0x2b3954,
        middle: 0x426e9a,
        light: 0xd2eff8,
    },
    Design {
        battle: "MN_GYM_6",
        map: "MnBrainerdGym",
        name: "SIVREN",
        city: "BRAINERD",
        dark: 0x213c48,
        middle: 0x336c8b,
        light: 0x96ede0,
    },
    Design {
        battle: "MN_GYM_7",
        map: "MnBemidjiGym",
        name: "ORLIS",
        city: "BEMIDJI",
        dark: 0x293e39,
        middle: 0x426f55,
        light: 0xd2e790,
    },
    Design {
        battle: "MN_GYM_8",
        map: "MnDuluthGym",
        name: "NOREK",
        city: "DULUTH",
        dark: 0x283a55,
        middle: 0x4d6999,
        light: 0xd5edff,
    },
];

// Faction battles share the card clock and portrait slide, never a badge
// or a location opener. A role is bound to a battle, not its map or class.
const ICE: [Design; 3] = [ice("AGENT"), ice("VOSS"), ice("REED")];

const fn ice(name: &'static str) -> Design {
    Design {
        name,
        battle: "",
        map: "",
        city: "TEAM ICE",
        dark: 0x15273c,
        middle: 0x28536c,
        light: 0x9ce7ed,
    }
}

impl Gym {
    pub(super) fn faction(self) -> bool {
        usize::from(self.0) >= DESIGNS.len()
    }

    pub(super) fn for_battle(battle: &str, map: &str) -> Option<Self> {
        let role = match battle {
            "MN_ICE_ENFORCER" => Some(1),
            "MN_REED_RELAY" => Some(2),
            "MN_ICE_CARGO_GUARD"
            | "MN_ICE_RELAY_GUARD"
            | "MN_ICE_ARC_INTAKE_WEST"
            | "MN_ICE_ARC_INTAKE_RECORDS" => Some(0),
            id if id.starts_with("MN_ICE_HQ_") => Some(0),
            _ => None,
        };
        if let Some(role) = role {
            return Some(Self(DESIGNS.len() as u8 + role));
        }
        DESIGNS
            .iter()
            .position(|d| d.battle == battle && d.map == map)
            .map(|index| Self(index as u8))
    }

    fn design(self) -> &'static Design {
        let slot = usize::from(self.0);
        if self.faction() {
            &ICE[slot - DESIGNS.len()]
        } else {
            &DESIGNS[slot]
        }
    }
}

pub(super) struct Portrait {
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) rgba: Vec<u8>,
}

pub(super) struct Matchup {
    pub(super) name: String,
    pub(super) player: Portrait,
    pub(super) leader: Portrait,
}

const INK: u32 = 0x100f21;
const CREAM: u32 = 0xfff1cd;
const LEFT: u32 = 0x254e65;

/// Full-speed slides last ten LCD ticks. Still mode goes straight to the final
/// pose; the battle controller owns the exact cut, not the compositor.
pub(super) const PRELUDE: u16 = 36;
pub(super) const SETTLED: u16 = 10;
pub(super) const CUT_AT: u16 = 34;

pub(super) fn draw(canvas: &mut Canvas, gym: Gym, art: &Matchup, frame: u16, still: bool) {
    if !still && frame < PRELUDE {
        if gym.faction() {
            relay::draw(canvas, frame);
        } else {
            vignette::draw(canvas, gym, frame);
        }
        return;
    }
    let frame = frame.saturating_sub(PRELUDE);
    let d = gym.design();
    let center = canvas.width / 2;
    let middle = canvas.height / 2;
    let half = (canvas.width / 2).min(89);
    let top = middle - 66;
    let bottom = middle + 65;
    let offset = (half * 9 / 16).max(38);
    let f = if still { SETTLED } else { frame.min(SETTLED) };
    let remaining = i32::from(SETTLED - f);
    let shove = remaining * remaining * 4 / 5;
    let (player_x, leader_x) = (center - offset - shove, center + offset + shove);
    let impact = if still {
        0
    } else {
        match f {
            6 => 5,
            7 => 3,
            8 => 1,
            _ => 0,
        }
    };
    for y in 0..canvas.height {
        canvas.span(0, y, canvas.width, INK);
    }
    for y in top..=bottom {
        let sy = y - middle;
        let split = -sy / 2;
        for x in center - half..center + half {
            let sx = x - center;
            let seam = sx - split;
            let right = seam >= 0;
            let ink = if seam.abs() <= 3 + impact {
                d.light
            } else if seam.abs() <= 6 {
                INK
            } else if right {
                if motif(gym.0, sx, sy) {
                    d.middle
                } else {
                    d.dark
                }
            } else if (sx * 2 + sy * 3).rem_euclid(39) < 6 {
                LEFT
            } else {
                0x18263e
            };
            canvas.dot(x, y, ink);
        }
    }
    // Throw a few long shards along the break, never a full-screen flash.
    if f < SETTLED {
        let reach = 18 + remaining * 3;
        for n in 0..6i32 {
            let sx = center + (n * 23).rem_euclid(47) - 23;
            let sy = middle + (n * 31).rem_euclid(93) - 46;
            canvas.line(sx - reach, sy + 9, sx, sy - 4, d.light);
        }
    }
    for y in top..top + 20 {
        canvas.span(center - half, y, 2 * half, INK);
    }
    canvas.span(center - half, top + 20, 2 * half, d.light);
    if gym.faction() {
        label(canvas, center, top + 7, d.city, 1, d.light);
        for side in [-1, 1] {
            relay::meter(canvas, center + side * (half - 16), top + 14, 4);
        }
    } else {
        label(
            canvas,
            center + 6,
            top + 7,
            &format!("{} GYM", d.city),
            1,
            CREAM,
        );
        badge(canvas, gym, center + offset, top + 23, 2, Some(d.light));
    }
    portrait(canvas, &art.player, player_x, bottom - 18, 65, 0x75c2db);
    portrait(canvas, &art.leader, leader_x, bottom - 18, 74, d.light);

    for dy in -19i32..=19 {
        // Asymmetric splash rather than a flat mid-screen panel.
        let lean = -dy / 3;
        let taper = dy.abs() / 3;
        let left = center + lean - 24 + taper;
        let right = center + lean + 24 - taper;
        canvas.span(left, middle + dy, right - left, d.light);
        if dy.abs() < 17 {
            canvas.span(left + 2, middle + dy, right - left - 4, INK);
        }
    }
    let vs_scale = if f < 4 { 2 } else { 3 };
    let vs_top = middle - vs_scale * 7 / 2;
    label(canvas, center + 2, vs_top + 2, "VS", vs_scale, d.middle);
    label(canvas, center, vs_top, "VS", vs_scale, CREAM);

    for y in bottom - 18..=bottom {
        canvas.span(center - half, y, half, INK);
        canvas.span(center, y, half, d.dark);
    }
    canvas.span(center - half, bottom - 18, 2 * half, d.light);
    canvas.span(center - half, bottom, 2 * half, d.light);
    label(canvas, center - offset, bottom - 12, &art.name, 1, CREAM);
    let scale = if d.name.len() as i32 * 12 <= half - 4 {
        2
    } else {
        1
    };
    label(
        canvas,
        center + half / 2,
        bottom - 9 - 3 * scale,
        d.name,
        scale,
        CREAM,
    );
    // Keep the minted badge itself in color on the near side of the header;
    // the much larger ghost above distinguishes the leader side by silhouette.
    if !gym.faction() {
        badge(canvas, gym, center - half + 16, top, 1, None);
    }
}

fn badge(canvas: &mut Canvas, gym: Gym, center: i32, top: i32, scale: i32, tint: Option<u32>) {
    for y in 0..20 {
        for x in 0..20 {
            if let Some(ink) = minnesota_badges::challenge_pixel(usize::from(gym.0), x, y) {
                for dy in 0..scale {
                    canvas.span(
                        center + (x - 10) * scale,
                        top + y * scale + dy,
                        scale,
                        tint.unwrap_or(ink),
                    );
                }
            }
        }
    }
}

fn motif(slot: u8, x: i32, y: i32) -> bool {
    match slot {
        // ECG: a narrow rising trace, then a large downward pulse and recovery.
        0 => {
            let t = (x + 5).rem_euclid(39);
            let beat = match t {
                6..=11 => (t - 6) * 2,
                12..=17 => (16 - t) * 4,
                18..=23 => (t - 23) * 2,
                _ => 0,
            };
            (y - beat).rem_euclid(31) <= 3
        }
        // Prairie strata / terraces.
        1 => (y + (x.div_euclid(7) % 4) * 3).rem_euclid(19) <= 7,
        // Charging forks.
        2 => (x + (y.rem_euclid(29) - 14).abs() * 2).rem_euclid(32) < 8,
        // Capitol colonnade and roofline.
        3 => x.rem_euclid(18) <= 4 || y.rem_euclid(31) <= 4,
        // Long slashed gusts.
        4 => (y * 3 + x).rem_euclid(37) <= 7 && (x * 2 - y).rem_euclid(57) > 11,
        // Bands of wakes spreading in opposite directions.
        5 => (y + (x.rem_euclid(38) - 19).abs() / 2).rem_euclid(17) <= 6,
        // Full pine chevrons rather than crosshatch.
        6 => (y + (x.rem_euclid(30) - 15).abs() * 2).rem_euclid(27) <= 8,
        // Interlocking ice faces.
        _ => (x + 2 * y).rem_euclid(35) <= 3 || (x - 2 * y).rem_euclid(43) <= 5,
    }
}

fn label(canvas: &mut Canvas, center: i32, y: i32, value: &str, scale: i32, ink: u32) {
    let count = value.chars().take(16).count() as i32;
    let start = center - (count * 6 - 1) * scale / 2;
    for (i, c) in value.chars().take(16).enumerate() {
        let c = if c.is_ascii() {
            c.to_ascii_uppercase() as u8
        } else {
            b'?'
        };
        for (row, bits) in glyph(c).into_iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    for line in 0..scale {
                        canvas.span(
                            start + (i as i32 * 6 + col) * scale,
                            y + row as i32 * scale + line,
                            scale,
                            ink,
                        );
                    }
                }
            }
        }
    }
}

fn portrait(canvas: &mut Canvas, source: &Portrait, cx: i32, bottom: i32, height: i32, edge: u32) {
    let width = (source.width * height / source.height).max(1);
    let left = cx - width / 2;
    let top = bottom - height;
    let sample = |x: i32, y: i32| -> Option<u32> {
        if x < 0 || x >= width || y < 0 || y >= height {
            return None;
        }
        let pos =
            ((y * source.height / height * source.width + x * source.width / width) * 4) as usize;
        let rgb = &source.rgba[pos..pos + 4];
        (rgb[3] >= 128).then(|| u32::from_be_bytes([0, rgb[0], rgb[1], rgb[2]]))
    };
    for y in -1..=height {
        for x in -1..=width {
            if let Some(ink) = sample(x, y) {
                canvas.dot(left + x, top + y, ink);
            } else if [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .iter()
                .any(|(dx, dy)| sample(x + dx, y + dy).is_some())
            {
                canvas.dot(left + x, top + y, edge);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CUT_AT, DESIGNS, Gym, Matchup, Portrait, SETTLED};
    use crate::bevy_shell::northstar_transition::art;

    #[test]
    fn only_the_eight_matching_gym_challenges_get_cards() {
        let portrait = || Portrait {
            width: 1,
            height: 1,
            rgba: vec![0; 4],
        };
        let matchup = Matchup {
            name: "PLAYER".into(),
            player: portrait(),
            leader: portrait(),
        };
        for (i, design) in DESIGNS.iter().enumerate() {
            let gym = Gym::for_battle(design.battle, design.map).unwrap();
            assert_eq!(usize::from(gym.0), i);
            assert_eq!(Gym::for_battle(design.battle, "MnRoute1"), None);
            assert_eq!(Gym::for_battle("GENTLEMAN", design.map), None);
            assert_eq!(
                Gym::for_battle(&format!("{}_REMATCH", design.battle), design.map),
                None
            );
            for (w, h) in [(160, 144), (144, 312), (256, 144)] {
                let normal = |frame| art::paint_gym(w, h, gym, &matchup, frame, false);
                let still = |frame| art::paint_gym(w, h, gym, &matchup, frame, true);
                assert_ne!(normal(0), normal(6));
                assert_ne!(normal(0), normal(super::PRELUDE - 1));
                let settled = normal(super::PRELUDE + SETTLED);
                assert_ne!(normal(super::PRELUDE - 1), settled);
                assert_eq!(normal(super::PRELUDE + CUT_AT - 1), settled);
                assert_eq!(still(0), settled);
                assert_eq!(still(6), settled);
                assert_eq!(still(CUT_AT - 1), settled);
                assert!(settled.chunks_exact(4).all(|p| p[3] == 255));
            }
        }
    }

    #[test]
    #[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_ICE_DIR"]
    fn ice_relay_cards() -> anyhow::Result<()> {
        use super::super::{Intro, Style};
        use crate::bevy_shell::{RenderedTilesetArt, northstar_cast};
        use bevy::prelude::{Assets, Image};
        use std::path::PathBuf;
        let path = PathBuf::from(std::env::var_os("MN_BADGE_TRAILS_PACK").expect("pack"));
        let root = crystal_assets::AssetRoot::new(path.parent().expect("pack directory"));
        let runtime = crystal_runtime::CrystalRuntime::from_loaded_compiled_pack(
            &root,
            crystal_assets::read_loaded_verified_compiled_game_pack(&path)?,
        )?;
        let root = runtime.materialize_runtime_files()?;
        let dir = PathBuf::from(std::env::var_os("NORTHSTAR_ICE_DIR").expect("receipt folder"));
        std::fs::create_dir_all(&dir)?;
        let mut images = Assets::<Image>::default();
        let mut tiles = RenderedTilesetArt::default();
        let mut portrait = |key: &str| -> anyhow::Result<Portrait> {
            let frame = northstar_cast::battle_frame(&mut tiles, &root, key, &mut images)?;
            let image = images.get(&frame.handle).expect("portrait");
            Ok(Portrait {
                width: image.width() as i32,
                height: image.height() as i32,
                rgba: image.data.clone().expect("CPU pixels"),
            })
        };
        for (id, map) in [
            ("MN_ICE_CARGO_GUARD", "MnIceCargoBasement"),
            ("MN_ICE_ENFORCER", "MnIceRelayFloor"),
            ("MN_REED_RELAY", "MnIceRelayFloor"),
            ("MN_GYM_8", "MnDuluthGym"),
        ] {
            let trainer = &runtime.data().trainers.trainers[id];
            let asset = runtime.trainer_portrait(id, &trainer.trainer_class);
            let entry = Gym::for_battle(id, map).expect("card");
            assert_eq!(entry.faction(), id != "MN_GYM_8");
            eprintln!(
                "{id} {} {asset} {}",
                trainer.trainer_class,
                entry.design().name
            );
            let matchup = Matchup {
                name: "CHRIS".into(),
                player: portrait("battle-player:chris_back")?,
                leader: portrait(&format!("battle-trainer:{asset}"))?,
            };
            let render = |f| art::paint_gym(160, 144, entry, &matchup, f, false);
            assert_eq!(
                render(super::PRELUDE + SETTLED),
                art::paint_gym(160, 144, entry, &matchup, 0, true)
            );
            for frame in [0, 9, 18, 29, 35, 36, 42, 46] {
                image::save_buffer(
                    dir.join(format!("{id}-{frame}.png")),
                    &render(frame),
                    160,
                    144,
                    image::ColorType::Rgba8,
                )?;
            }
            image::save_buffer(
                dir.join(format!("{asset}.png")),
                &matchup.leader.rgba,
                matchup.leader.width as u32,
                matchup.leader.height as u32,
                image::ColorType::Rgba8,
            )?;
        }
        for id in [
            "MN_ICE_BOARDER_NILS",
            "MN_ICE_SKIER_ELSA",
            "MN_REED_MINE",
            "MN_R02_T01",
        ] {
            assert!(Gym::for_battle(id, "MnIceRelayFloor").is_none());
        }
        for (file, style) in [
            ("rotation-bridge", Style::Duel(Intro::LiftBridge)),
            ("wild", Style::Aurora),
        ] {
            let frame = art::paint(160, 144, style, 0.75, 0.0, false, None);
            image::save_buffer(
                dir.join(format!("{file}.png")),
                &frame,
                160,
                144,
                image::ColorType::Rgba8,
            )?;
        }
        Ok(())
    }
}
