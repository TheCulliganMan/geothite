//! Original Minnesota move poses, played by the production Gen II OAM VM.
//!
//! Each pose is six 8×8 2bpp tiles in the existing 24×16 HORN layout. Reusing
//! that layout avoids changing any original frameset or OAM definition. Ink0
//! is transparent; the three visible inks use existing cartridge palettes.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::{GameDataSet, northwoods_move_animations, starter_signature_animations};

#[path = "northstar_move_animations.rs"]
mod northstar;
#[path = "northstar_move_script.rs"]
mod script;

pub use northstar::NORTHSTAR_MOVES;
pub(crate) use script::Script;

/// Signature IDs in their pack presentation-table order.
pub const SIGNATURE_MOVES: [&str; 5] = [
    "MAGNETIC_RAIL",
    "BOG_SIPHON",
    "TIP_UP_STRIKE",
    "SLIPPER_WALTZ",
    "PIKE_DRILL",
];

#[derive(Clone, Copy)]
enum Pose {
    Rail,
    Pellet,
    Needle,
    Pressure,
    FlagLow,
    FlagMiddle,
    FlagHigh,
    IceJaw,
    SlipperLeft,
    SlipperRight,
    Pike,
    PikeTurn,
}

const POSES: [(&str, Pose, &str); 12] = [
    ("RAIL", Pose::Rail, "GRAY"),
    ("PELLET", Pose::Pellet, "GRAY"),
    ("NEEDLE", Pose::Needle, "RED"),
    ("PRESSURE", Pose::Pressure, "RED"),
    ("FLAG_LOW", Pose::FlagLow, "RED"),
    ("FLAG_MIDDLE", Pose::FlagMiddle, "RED"),
    ("FLAG_HIGH", Pose::FlagHigh, "RED"),
    ("ICE_JAW", Pose::IceJaw, "BLUE"),
    ("SLIPPER_LEFT", Pose::SlipperLeft, "RED"),
    ("SLIPPER_RIGHT", Pose::SlipperRight, "RED"),
    ("PIKE", Pose::Pike, "BLUE"),
    ("PIKE_TURN", Pose::PikeTurn, "BLUE"),
];

/// Install five scripts and original pose tiles after their move records exist.
///
/// Returns an error for missing moves/table slots, malformed animation data, or
/// an existing pose asset. Original graphics, scripts and audio remain intact.
pub(crate) fn install_northwoods_signature_animations(
    data: &mut GameDataSet,
    runtime_files: &mut BTreeMap<String, Vec<u8>>,
) -> Result<()> {
    let mut bundle: Value = serde_json::from_str(&data.battle_anim_bundle)
        .context("decode battle animation bundle for Minnesota signatures")?;
    for (name, pose, palette) in POSES {
        install_pose(&mut bundle, runtime_files, name, palette, &draw_pose(pose))?;
    }
    data.battle_anim_bundle = serde_json::to_string(&bundle)?;
    install_programs(data, programs())
}

/// Replace the Northstar base's donor aliases and five earlier signature
/// timelines. Install the seven new moves after their table slots are allocated.
///
/// # Errors
/// Fails on an incomplete base, conflicting pose graphics or missing move slots.
pub(crate) fn install_northstar_animations(
    data: &mut GameDataSet,
    runtime_files: &mut BTreeMap<String, Vec<u8>>,
) -> Result<()> {
    northwoods_move_animations::install(data)?;
    let mut bundle: Value = serde_json::from_str(&data.battle_anim_bundle)
        .context("decode Northstar animation bank")?;
    for (name, mask, palette) in northstar::POSES {
        let pixels = starter_signature_animations::pixels(mask);
        install_pose(&mut bundle, runtime_files, name, palette, &pixels)?;
    }
    data.battle_anim_bundle = serde_json::to_string(&bundle)?;
    install_programs(data, programs())?;
    install_programs(data, northstar::programs())
}

pub(crate) fn install_pose(
    bundle: &mut Value,
    runtime_files: &mut BTreeMap<String, Vec<u8>>,
    name: &str,
    palette: &str,
    pixels: &[u8; 384],
) -> Result<()> {
    let object = format!("BATTLE_ANIM_OBJ_MN_{name}");
    let gfx = format!("BATTLE_ANIM_GFX_MN_{name}");
    let source = format!("Minnesota{name}GFX");
    let path = format!("gfx/battle_anims/minnesota_{name}.2bpp");
    ensure!(
        !runtime_files.contains_key(&path)
            && bundle["objects"].get(&object).is_none()
            && bundle["gfx_table"].get(&gfx).is_none()
            && bundle["gfx_sources"].get(&source).is_none(),
        "signature graphics already installed: {path}"
    );
    runtime_files.insert(path.clone(), encode_tiles(pixels));
    // The VM mirrors both axes for traveling attacks. Grounded or floating
    // props should face the other side while staying upright.
    let upright = matches!(
        name,
        "FLAG_LOW"
            | "FLAG_MIDDLE"
            | "FLAG_HIGH"
            | "SLIPPER_LEFT"
            | "SLIPPER_RIGHT"
            | "FLOE"
            | "ORE"
            | "PINE_CONE"
            | "PUCK"
            | "AURORA"
            | "BISON"
            | "BOG_NOTE"
            | "RUNE"
            | "VENOM"
    );
    bundle["objects"][&object] = json!({
        "object_id": object, "flags": if upright { 33 } else { 97 }, "fix_y": 144,
        "frameset": "BATTLE_ANIM_FRAMESET_HORN", "function": null,
        "palette": format!("PAL_BATTLE_OB_{palette}"), "gfx_id": gfx
    });
    bundle["gfx_table"][&gfx] = json!([6, source]);
    bundle["gfx_sources"][&source] = json!(path);
    Ok(())
}

pub(crate) fn install_programs(
    data: &mut GameDataSet,
    scripts: Vec<(&str, Vec<String>)>,
) -> Result<()> {
    for (id, commands) in scripts {
        let move_data = data
            .moves
            .get(id)
            .with_context(|| format!("missing signature move {id}"))?;
        let index = usize::from(move_data.source_index);
        let label = animation_label(id);
        let slot = data
            .battle_animation_table
            .get_mut(index)
            .with_context(|| format!("signature animation table has no slot {index}"))?;
        *slot = label.clone();
        data.battle_animations.insert(label, commands);
    }
    Ok(())
}

/// Return the unique source-program label for a Minnesota signature move ID.
pub fn animation_label(id: &str) -> String {
    format!("BattleAnim_Minnesota_{id}")
}

/// Return authored Minnesota scripts in the cartridge command vocabulary.
/// Waits include the VM yield tick.
pub fn programs() -> Vec<(&'static str, Vec<String>)> {
    let mut rail = Script::new("");
    for (spread, delay) in [(19, 5), (14, 4), (10, 3), (8, 5)] {
        rail.pose(
            &[
                ("RAIL", 52, 84 - spread),
                ("RAIL", 52, 84 + spread),
                ("PELLET", 52, 84),
            ],
            delay,
        );
    }
    rail.sound("SFX_RAGE");
    for (x, y, delay) in [
        (58, 82, 4),
        (67, 79, 3),
        (78, 75, 3),
        (92, 69, 3),
        (110, 62, 2),
        (131, 54, 4),
    ] {
        // The plates recoil away from the accelerating pellet.
        let kick = (x - 52) / 5;
        rail.pose(
            &[
                ("RAIL", 52 - kick, 76 - kick),
                ("RAIL", 52 - kick, 92 + kick),
                ("PELLET", x, y),
            ],
            delay,
        );
    }
    rail.hit();

    let mut bog = Script::new("");
    for (x, y) in [(53, 84), (66, 79), (84, 71), (106, 63), (126, 56)] {
        bog.pose(&[("NEEDLE", x, y)], 3);
    }
    bog.sound("SFX_GIGA_DRAIN");
    // Two staggered pulses trace an uninterrupted return to the user.
    for (x, y) in [(113, 60), (101, 63), (89, 68), (77, 73), (65, 79), (52, 85)] {
        bog.pose(&[("NEEDLE", 126, 56), ("PRESSURE", x, y)], 3);
    }
    for (x, y) in [(111, 60), (93, 66), (74, 74), (54, 83), (47, 88)] {
        bog.pose(&[("PRESSURE", x, y), ("PRESSURE", x + 18, y - 8)], 4);
    }
    bog.pose(&[("PRESSURE", 47, 88)], 6);

    let mut tip = Script::new("");
    tip.pose(&[("FLAG_LOW", 52, 83)], 7);
    tip.pose(&[("FLAG_MIDDLE", 52, 83)], 3);
    tip.sound("SFX_SHARPEN");
    tip.pose(&[("FLAG_HIGH", 52, 83)], 6);
    for (x, y) in [(64, 87), (85, 83), (110, 77), (127, 68), (132, 53)] {
        tip.pose(&[("FLAG_HIGH", 52, 83), ("ICE_JAW", x, y)], 3);
    }
    tip.hit();
    tip.pose(&[("ICE_JAW", 123, 46), ("ICE_JAW", 140, 61)], 4);
    tip.pose(&[("ICE_JAW", 115, 43), ("ICE_JAW", 145, 67)], 4);

    let mut slipper = Script::new("");
    for (x, y, dx, dy) in [
        (51, 85, 10, -7),
        (54, 81, 2, -10),
        (59, 79, -9, -6),
        (67, 76, -12, 3),
        (77, 72, -5, 10),
        (89, 67, 6, 9),
    ] {
        slipper.pose(
            &[
                ("SLIPPER_LEFT", x - dx, y - dy),
                ("SLIPPER_RIGHT", x + dx, y + dy),
            ],
            4,
        );
    }
    slipper.sound("SFX_SWORDS_DANCE");
    for (x, y, dx, dy) in [
        (103, 62, 14, 1),
        (117, 58, 10, -12),
        (130, 54, -2, -18),
        (132, 54, -14, -12),
        (132, 54, -16, 1),
        (132, 54, -9, 11),
        (132, 54, 2, 11),
        (132, 54, 8, 5),
        (132, 54, 5, -3),
    ] {
        slipper.pose(
            &[
                ("SLIPPER_LEFT", x - dx, y - dy),
                ("SLIPPER_RIGHT", x + dx, y + dy),
            ],
            4,
        );
    }
    slipper.hit();

    let mut pike = Script::new("");
    pike.pose(&[("PIKE", 52, 86)], 6);
    pike.pose(&[("PIKE_TURN", 47, 88)], 4);
    pike.pose(&[("PIKE", 42, 91)], 5);
    pike.sound("SFX_HORN_ATTACK");
    for (step, (x, y)) in [
        (49, 88),
        (57, 84),
        (66, 80),
        (76, 75),
        (88, 69),
        (101, 63),
        (115, 57),
        (128, 53),
        (132, 52),
    ]
    .into_iter()
    .enumerate()
    {
        let (blade, offset) = if step % 2 == 0 {
            ("PIKE", -4)
        } else {
            ("PIKE_TURN", 4)
        };
        pike.pose(&[(blade, x, y), ("PIKE_TURN", x - 14, y + 6 + offset)], 3);
    }
    pike.hit();

    SIGNATURE_MOVES
        .into_iter()
        .zip([rail, bog, tip, slipper, pike].map(Script::finish))
        .collect()
}

fn draw_pose(pose: Pose) -> [u8; 384] {
    let mut pixels = [0; 384];
    match pose {
        Pose::Rail => {
            for y in [5, 10] {
                line(&mut pixels, (1, y), (22, y), 3);
                line(&mut pixels, (2, y + 1), (21, y + 1), 1);
            }
            for x in [3, 9, 15, 21] {
                line(&mut pixels, (x, 4), (x, 12), 2);
            }
        }
        Pose::Pellet => {
            for y in 1..15 {
                for x in 4..21 {
                    let distance = (x - 12_i32).abs() + (y - 8_i32).abs();
                    if distance < 11 {
                        pixels[(y * 24 + x) as usize] =
                            if distance >= 9 || x == 4 || x == 20 || y == 1 || y == 14 {
                                3
                            } else if x + y < 20 {
                                1
                            } else {
                                2
                            };
                    }
                }
            }
            line(&mut pixels, (0, 5), (4, 5), 2);
            line(&mut pixels, (1, 11), (5, 11), 3);
            line(&mut pixels, (10, 4), (16, 7), 1);
            line(&mut pixels, (15, 9), (18, 10), 3);
        }
        Pose::Needle => {
            line(&mut pixels, (1, 12), (22, 3), 3);
            line(&mut pixels, (4, 12), (21, 4), 1);
            line(&mut pixels, (19, 2), (22, 3), 3);
        }
        Pose::Pressure => {
            for offset in [0, 6, 12] {
                line(&mut pixels, (offset + 1, 7), (offset + 5, 3), 3);
                line(&mut pixels, (offset + 1, 7), (offset + 5, 11), 3);
                line(&mut pixels, (offset + 3, 7), (offset + 6, 7), 1);
            }
        }
        Pose::FlagLow | Pose::FlagMiddle | Pose::FlagHigh => {
            line(&mut pixels, (2, 14), (21, 14), 3);
            line(&mut pixels, (6, 13), (18, 13), 1);
            let tip = match pose {
                Pose::FlagLow => (20, 10),
                Pose::FlagMiddle => (18, 5),
                _ => (11, 0),
            };
            line(&mut pixels, (11, 13), tip, 3);
            for row in 0..5 {
                line(
                    &mut pixels,
                    (tip.0, tip.1 + row),
                    (tip.0 + (5 - row).min(23 - tip.0), tip.1 + row),
                    if row == 0 || row == 4 { 3 } else { 2 },
                );
            }
        }
        Pose::IceJaw => {
            for (a, b) in [
                ((1, 1), (11, 12)),
                ((11, 12), (22, 1)),
                ((4, 0), (11, 8)),
                ((11, 8), (19, 0)),
            ] {
                line(&mut pixels, a, b, 3);
                line(&mut pixels, (a.0, a.1 + 1), (b.0, b.1 + 1), 1);
            }
            for x in [7, 12, 17] {
                line(&mut pixels, (x, 2), (x, 5), 2);
            }
        }
        Pose::SlipperLeft | Pose::SlipperRight => {
            let mirror = matches!(pose, Pose::SlipperRight);
            for y in 5..13 {
                for x in 5..17 {
                    let dx = x - 11_i32;
                    let dy = y - 9_i32;
                    if dx * dx + dy * dy * 2 < 39 {
                        let x = if mirror { 23 - x } else { x };
                        pixels[(y * 24 + x) as usize] = if dy == -3 || dy == 3 || dx.abs() >= 5 {
                            3
                        } else if dy < 0 {
                            1
                        } else {
                            2
                        };
                    }
                }
            }
            for (a, b) in [
                ((10, 6), (3, 1)),
                ((12, 6), (20, 2)),
                ((11, 5), (12, 0)),
                ((7, 12), (3, 14)),
            ] {
                let (a, b) = if mirror {
                    ((23 - a.0, a.1), (23 - b.0, b.1))
                } else {
                    (a, b)
                };
                line(&mut pixels, a, b, 3);
            }
        }
        Pose::Pike | Pose::PikeTurn => {
            let narrow = matches!(pose, Pose::PikeTurn);
            line(&mut pixels, (1, 13), (22, 3), 3);
            line(&mut pixels, (2, 14), (22, 4), 1);
            let breadth = if narrow { 2 } else { 5 };
            line(&mut pixels, (22, 3), (13, 3 - breadth / 2), 3);
            line(&mut pixels, (22, 3), (17, 3 + breadth), 3);
            line(&mut pixels, (13, 3 - breadth / 2), (17, 3 + breadth), 2);
            for x in [4, 8] {
                line(&mut pixels, (x, 9), (x + 1, 12), 2);
            }
        }
    }
    pixels
}

fn line(pixels: &mut [u8; 384], a: (i32, i32), b: (i32, i32), ink: u8) {
    let (mut x, mut y) = a;
    let dx = (b.0 - x).abs();
    let sx = if x < b.0 { 1 } else { -1 };
    let dy = -(b.1 - y).abs();
    let sy = if y < b.1 { 1 } else { -1 };
    let mut error = dx + dy;
    loop {
        if (0..24).contains(&x) && (0..16).contains(&y) {
            pixels[(y * 24 + x) as usize] = ink;
        }
        if (x, y) == b {
            break;
        }
        let doubled = 2 * error;
        if doubled >= dy {
            error += dy;
            x += sx;
        }
        if doubled <= dx {
            error += dx;
            y += sy;
        }
    }
}

fn encode_tiles(pixels: &[u8; 384]) -> Vec<u8> {
    let mut tiles = Vec::with_capacity(96);
    for ty in 0..2 {
        for tx in 0..3 {
            for row in 0..8 {
                let mut low = 0;
                let mut high = 0;
                for x in 0..8 {
                    let ink = pixels[(ty * 8 + row) * 24 + tx * 8 + x];
                    low |= (ink & 1) << (7 - x);
                    high |= ((ink >> 1) & 1) << (7 - x);
                }
                tiles.extend([low, high]);
            }
        }
    }
    tiles
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poses_round_trip_six_native_tiles_without_resampling() {
        let mut unique = std::collections::BTreeSet::new();
        let original = POSES.map(|(name, pose, _)| (name, draw_pose(pose)));
        let added = northstar::POSES.map(|(name, mask, _)| {
            assert_eq!(mask.len(), 16, "{name}: wrong raster height");
            for row in mask {
                assert_eq!(row.len(), 24, "{name}: wrong raster width");
                assert!(
                    row.bytes().all(|ink| matches!(ink, b'.' | b'1'..=b'3')),
                    "{name}"
                );
            }
            (name, starter_signature_animations::pixels(mask))
        });
        for (name, pixels) in original.into_iter().chain(added) {
            assert!(pixels.iter().all(|ink| *ink < 4), "{name}");
            assert!(
                pixels.iter().filter(|ink| **ink != 0).count() > 15,
                "{name}"
            );
            let tiles = encode_tiles(&pixels);
            assert_eq!(tiles.len(), 96);
            assert!(
                unique.insert(tiles.clone()),
                "poses need distinct geometry: {name}"
            );
            for y in 0..16 {
                for x in 0..24 {
                    let offset = ((y / 8) * 3 + x / 8) * 16 + (y % 8) * 2;
                    let shift = 7 - x % 8;
                    assert_eq!(
                        pixels[y * 24 + x],
                        ((tiles[offset] >> shift) & 1) | (((tiles[offset + 1] >> shift) & 1) << 1)
                    );
                }
            }
        }
    }

    #[test]
    fn scripts_bound_duration_slots_and_clear_terminal_oam() {
        for (id, commands) in programs().into_iter().chain(northstar::programs()) {
            let mut live = 0;
            let mut frames = 0;
            for command in &commands {
                if command == "anim_clearobjs" {
                    live = 0;
                }
                if command.starts_with("anim_obj ") {
                    live += 1;
                }
                assert!(live <= 3, "{id} exceeds original OAM scanline budget");
                if let Some(wait) = command.strip_prefix("anim_wait ") {
                    frames += wait.parse::<u16>().expect("numeric wait") + 1;
                }
            }
            assert!((45..=120).contains(&frames), "{id}: {frames}");
            assert_eq!(commands[commands.len() - 3], "anim_clearobjs");
            assert_eq!(commands.last().map(String::as_str), Some("anim_ret"));
        }
    }

    #[test]
    fn regional_attacks_use_registered_art_and_reach_both_battlers() {
        let mut used = std::collections::BTreeSet::new();
        let scripts = northstar::programs();
        assert_eq!(scripts.len(), NORTHSTAR_MOVES.len());
        for ((id, script), expected) in scripts.iter().zip(NORTHSTAR_MOVES) {
            assert_eq!(*id, expected);
            let mut poses = std::collections::BTreeSet::new();
            let mut origin = false;
            let mut contact = false;
            for line in script {
                let Some(object) = line.strip_prefix("anim_obj BATTLE_ANIM_OBJ_MN_") else {
                    continue;
                };
                let mut fields = object.split(", ");
                let name = fields.next().expect("pose name");
                if !matches!(name, "IMPORT_LEAF" | "STARTER_DROPLETS") {
                    assert!(
                        northstar::POSES.iter().any(|pose| pose.0 == name),
                        "{id}: {name}"
                    );
                    used.insert(name);
                }
                let x: i32 = fields.next().expect("x").parse().expect("numeric x");
                let y: i32 = fields.next().expect("y").parse().expect("numeric y");
                assert!(
                    (24..=148).contains(&x) && (32..=104).contains(&y),
                    "{id}: {object}"
                );
                poses.insert((name, x, y));
                origin |= (x - 52).abs() <= 12 && (y - 84).abs() <= 12;
                contact |= (x - 132).abs() <= 6 && (y - 54).abs() <= 6;
            }
            assert!(
                origin && contact && poses.len() >= 10,
                "{id}: incomplete attack path"
            );
        }
        assert_eq!(used.len(), northstar::POSES.len());
    }
}
