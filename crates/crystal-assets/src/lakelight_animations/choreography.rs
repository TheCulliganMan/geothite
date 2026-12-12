//! Each sequence uses at most three 24×16 objects at once. The VM mirrors the
//! anchors and applies the battler gesture and contact recoil on either side.

use crate::minnesota_signature_animations::Script;

pub use crate::lakelight::LAKELIGHT_MOVES;

/// Return the source programs with launch, impact and object cleanup included.
#[must_use]
pub fn programs() -> Vec<(&'static str, Vec<String>)> {
    let tracks: [fn(&str) -> Script; LAKELIGHT_MOVES.len()] = [
        hive_rivet,
        sap_flare,
        bank_shot,
        pole_star,
        loon_echo,
        grey_tag,
        herd_roll,
        bog_chord,
        tile_veil,
        rune_stomp,
        patina_fang,
        paw_trail,
    ];
    LAKELIGHT_MOVES
        .into_iter()
        .zip(tracks)
        .map(|(id, track)| (id, track(id).finish()))
        .collect()
}

fn launch(id: &str, gesture: &str, frames: u8, strength: u8) -> Script {
    let mut script = Script::new("");
    script.gesture(gesture, frames, strength);
    script.sound(&format!("SFX_MN_{id}_CAST"));
    script
}

fn impact(script: &mut Script, id: &str) {
    script.hit_with_sound(&format!("SFX_MN_{id}_HIT"));
}

fn hive_rivet(id: &str) -> Script {
    let mut s = launch(id, "STRIKE", 20, 4);
    // The press closes over the wax. Its die stays behind while the rivet
    // streaks out and two more lock into a triangle around it.
    for gap in [18, 13, 8, 6] {
        s.pose(
            &[
                ("COMB", 53, 84),
                ("RIVET", 53, 84 - gap),
                ("RIVET", 53, 84 + gap),
            ],
            3,
        );
    }
    for (x, y, gap) in [
        (61, 81, 7),
        (71, 77, 10),
        (82, 73, 13),
        (96, 68, 16),
        (111, 62, 16),
        (125, 56, 13),
        (134, 53, 10),
    ] {
        s.pose(
            &[
                ("RIVET", x, y),
                ("RIVET", x - 14, y - gap),
                ("RIVET", x - 14, y + gap),
            ],
            3,
        );
    }
    s.pose(
        &[("RIVET", 136, 54), ("COMB", 124, 47), ("COMB", 124, 61)],
        3,
    );
    impact(&mut s, id);
    for (x, y) in [(8, 5), (13, 8), (15, 12), (13, 15), (9, 17)] {
        s.pose(
            &[
                ("COMB", 132, 54),
                ("GLINT", 132 + x, 54 - y),
                ("GLINT", 132 - x, 54 + y),
            ],
            3,
        );
    }
    s
}

fn sap_flare(id: &str) -> Script {
    let mut s = launch(id, "RISE", 24, 3);
    for y in [89, 85, 79, 74] {
        s.pose(&[("PINE_CONE", 52, y), ("STARTER_EMBER", 52, y - 11)], 4);
    }
    // A lantern-like cone lofts, stalls, then drops. The flame follows the
    // curve with a lag and peels away from the cone on the descent.
    for (x, y, tail_x, tail_y) in [
        (58, 65, 47, 74),
        (69, 55, 55, 68),
        (82, 46, 64, 60),
        (95, 40, 77, 51),
        (108, 38, 90, 44),
        (119, 40, 105, 39),
        (127, 45, 116, 37),
        (132, 54, 126, 40),
    ] {
        s.pose(
            &[
                ("PINE_CONE", x, y),
                ("STARTER_EMBER", tail_x, tail_y),
                ("GLINT", x + 3, y - 6),
            ],
            3,
        );
    }
    impact(&mut s, id);
    for (dx, dy) in [(4, -5), (8, -11), (11, -13), (13, -10), (15, -4), (16, 5)] {
        s.pose(
            &[
                ("STARTER_EMBER", 132 - dx, 54 + dy),
                ("STARTER_EMBER", 132 + dx, 57 + dy),
                ("GLINT", 130, 54 - dx),
            ],
            3,
        );
    }
    s
}

fn bank_shot(id: &str) -> Script {
    let mut s = launch(id, "STRIKE", 18, 4);
    for x in [52, 46, 42] {
        s.pose(&[("PUCK", x, 84), ("SHIVERS", x + 11, 88)], 3);
    }
    // Kick up ice at the low bank and leave it hanging there for a beat.
    for (x, y, ice_x, ice_y) in [
        (57, 88, 43, 85),
        (69, 93, 54, 88),
        (81, 98, 68, 93),
        (92, 102, 86, 94),
        (102, 92, 92, 96),
        (112, 79, 95, 96),
        (122, 66, 110, 80),
        (132, 54, 121, 66),
    ] {
        s.pose(&[("PUCK", x, y), ("SHIVERS", ice_x, ice_y)], 3);
    }
    impact(&mut s, id);
    for (x, y, gap) in [
        (124, 51, 6),
        (113, 50, 10),
        (104, 52, 13),
        (97, 57, 15),
        (93, 65, 16),
    ] {
        s.pose(
            &[
                ("PUCK", x, y),
                ("SHIVERS", 132 + gap, 55 - gap),
                ("SHIVERS", 132 - gap, 55 + gap),
            ],
            3,
        );
    }
    s
}

fn pole_star(id: &str) -> Script {
    let mut s = launch(id, "CAST", 28, 3);
    // Keep the star perfectly still. Two curtains sweep in from opposite
    // heights, bending toward the point where the bolt leaves the star.
    for (gap, rise) in [
        (25, 15),
        (22, 8),
        (20, -2),
        (18, -10),
        (16, -13),
        (13, -8),
        (10, 0),
    ] {
        s.pose(
            &[
                ("GLINT", 66, 68),
                ("AURORA", 66 - gap, 68 + rise),
                ("AURORA", 66 + gap, 68 - rise),
            ],
            4,
        );
    }
    for (x, y) in [(79, 66), (96, 62), (114, 58), (132, 54)] {
        s.pose(
            &[
                ("GLINT", 66, 68),
                ("ARC_BOLT", x, y),
                ("ARC_BOLT", x - 18, y + 4),
            ],
            2,
        );
    }
    impact(&mut s, id);
    for (dx, dy) in [(7, 1), (12, 5), (14, 10), (11, 15), (5, 19)] {
        s.pose(
            &[
                ("GLINT", 132, 54),
                ("AURORA", 132 - dx, 54 - dy),
                ("AURORA", 132 + dx, 54 + dy),
            ],
            4,
        );
    }
    s
}

fn loon_echo(id: &str) -> Script {
    let mut s = launch(id, "CALL", 24, 3);
    for gap in [0, 6, 11] {
        s.pose(&[("ECHO", 51, 83), ("WISP", 51 - gap, 81 - gap)], 4);
    }
    // A train of call rings crosses the lake. Offset the answering reflection
    // from the outward wave so the two voices pass through one another.
    for (x, y) in [
        (62, 79),
        (73, 73),
        (85, 67),
        (97, 62),
        (109, 59),
        (121, 57),
        (132, 54),
    ] {
        s.pose(
            &[
                ("ECHO", x, y),
                ("ECHO", x - 18, y + 10),
                ("WISP", x - 28, y + 5),
            ],
            4,
        );
    }
    impact(&mut s, id);
    for (x, y) in [(127, 54), (114, 58), (98, 63), (81, 69), (65, 76), (52, 84)] {
        s.pose(
            &[
                ("ECHO", x, y),
                ("WISP", x + 13, y + 4),
                ("ECHO", 132, 54 - (132 - x) / 4),
            ],
            3,
        );
    }
    s
}

fn grey_tag(id: &str) -> Script {
    let mut s = launch(id, "ARC", 18, 4);
    for (x, y) in [(46, 83), (56, 92), (46, 78)] {
        s.pose(&[("WEBBED", x, y)], 3);
    }
    // Alternate sides of the chase line, then plant a foot above the target.
    for (x, y, last_x, last_y) in [
        (60, 89, 46, 78),
        (69, 73, 60, 89),
        (82, 81, 69, 73),
        (94, 63, 82, 81),
        (107, 66, 94, 63),
        (120, 44, 107, 66),
        (132, 54, 120, 44),
    ] {
        s.pose(&[("WEBBED", x, y), ("WEBBED", last_x, last_y)], 3);
    }
    impact(&mut s, id);
    for (x, y) in [
        (140, 61),
        (133, 69),
        (119, 71),
        (101, 69),
        (82, 75),
        (61, 84),
    ] {
        s.pose(&[("WEBBED", x, y), ("PRESSURE", x + 8, y - 7)], 3);
    }
    s
}

fn herd_roll(id: &str) -> Script {
    let mut s = launch(id, "PUSH", 20, 4);
    for y in [85, 88, 90, 84] {
        s.pose(&[("BISON", 52, y), ("ARC_BOLT", 52, y - 9)], 3);
    }
    // Dusty second rank runs half a stride behind the charged lead horns.
    for (x, y, stride) in [
        (60, 78, 4),
        (68, 81, -3),
        (78, 74, 4),
        (88, 75, -3),
        (99, 66, 4),
        (109, 67, -3),
        (121, 57, 4),
        (132, 54, -3),
    ] {
        s.pose(
            &[
                ("BISON", x, y),
                ("ARC_BOLT", x, y - 9),
                ("BISON", x - 21, y + 9 + stride),
            ],
            3,
        );
    }
    impact(&mut s, id);
    for (dx, dy) in [(6, 4), (11, 8), (15, 11), (16, 13), (14, 15), (10, 16)] {
        s.pose(
            &[
                ("ARC_BOLT", 132 + dx, 54 - dy),
                ("ARC_BOLT", 132 - dx, 54 + dy),
                ("ORE", 126 - dx, 65 + dy / 2),
            ],
            3,
        );
    }
    s
}

fn bog_chord(id: &str) -> Script {
    let mut s = launch(id, "CALL", 26, 4);
    // Each voice enters on its own beat. Their paths cross as the chord
    // tightens, then the poison sacs pop into falling drops.
    s.pose(&[("BOG_NOTE", 48, 88)], 5);
    s.pose(&[("BOG_NOTE", 44, 84), ("BOG_NOTE", 59, 75)], 5);
    s.pose(
        &[
            ("BOG_NOTE", 40, 79),
            ("BOG_NOTE", 59, 67),
            ("BOG_NOTE", 63, 94),
        ],
        5,
    );
    for (x, y, dx, dy) in [
        (64, 78, -7, 16),
        (73, 74, -14, 10),
        (82, 70, -17, -2),
        (93, 66, -11, -11),
        (104, 62, -2, -15),
        (115, 59, 7, -12),
        (125, 56, 11, -5),
        (132, 54, 6, 4),
    ] {
        s.pose(
            &[
                ("BOG_NOTE", x, y),
                ("BOG_NOTE", x + dx, y + dy),
                ("BOG_NOTE", x - dx, y - dy),
            ],
            3,
        );
    }
    impact(&mut s, id);
    for (dx, dy) in [(6, -7), (10, -12), (13, -13), (15, -9), (16, -1), (16, 10)] {
        s.pose(
            &[
                ("VENOM", 132 - dx, 54 + dy),
                ("VENOM", 132 + dx, 57 + dy),
                ("VENOM", 130, 45 + dy),
            ],
            3,
        );
    }
    s
}

fn tile_veil(id: &str) -> Script {
    let mut s = launch(id, "SWAY", 24, 3);
    for gap in [3, 8, 14, 17] {
        s.pose(
            &[
                ("MOSAIC_L", 52 - gap, 84 - gap / 2),
                ("MOSAIC_R", 52 + gap, 84 - gap / 2),
            ],
            4,
        );
    }
    // The wings fold edge-on over a bright tile, then exchange places.
    for (x, y, dx, dy) in [
        (60, 76, 15, -5),
        (69, 73, 10, -12),
        (80, 69, 1, -16),
        (91, 64, -9, -12),
        (103, 59, -17, 0),
        (115, 55, -11, 10),
        (125, 54, -2, 13),
        (132, 54, 7, 4),
    ] {
        s.pose(
            &[
                ("MOSAIC_L", x - dx, y - dy),
                ("MOSAIC_R", x + dx, y + dy),
                ("TILE", x, y),
            ],
            3,
        );
    }
    impact(&mut s, id);
    for (dx, dy) in [(6, 3), (11, 7), (15, 12), (12, 16), (5, 20)] {
        s.pose(
            &[
                ("TILE", 132 - dx, 54 - dy),
                ("TILE", 132 + dx, 54 + dy),
                ("TILE", 132 - dy, 54 + dx),
            ],
            4,
        );
    }
    s
}

fn rune_stomp(id: &str) -> Script {
    let mut s = launch(id, "STAMP", 18, 4);
    for y in [86, 78, 74, 80] {
        s.pose(&[("RUNE", 51, y)], 3);
    }
    // The crest of the wave kicks each engraved stone up behind the stamp.
    for (x, y, kick) in [
        (54, 96, 0),
        (67, 90, 7),
        (80, 84, 12),
        (93, 78, 16),
        (106, 71, 14),
        (119, 63, 10),
        (132, 54, 6),
    ] {
        s.pose(
            &[
                ("RUNE", x, y),
                ("RUNE", x - 14, y + 6 - kick),
                ("ORE", x - 26, y + 8),
            ],
            3,
        );
    }
    impact(&mut s, id);
    for (dx, dy, sink) in [
        (6, -6, 0),
        (10, -10, 3),
        (13, -7, 7),
        (15, 2, 10),
        (16, 15, 11),
    ] {
        s.pose(
            &[
                ("RUNE", 132, 54 + sink),
                ("ORE", 132 - dx, 54 + dy),
                ("ORE", 132 + dx, 54 + dy),
            ],
            4,
        );
    }
    s
}

fn patina_fang(id: &str) -> Script {
    let mut s = launch(id, "BRACE", 24, 4);
    for gap in [7, 12, 17] {
        s.pose(
            &[("FANG_UPPER", 52, 84 - gap), ("FANG_LOWER", 52, 84 + gap)],
            4,
        );
    }
    // Let the lower jaw lag behind the upper one until the teeth interlock.
    for (x, y, gap, lag) in [
        (60, 81, 18, 7),
        (71, 76, 19, 13),
        (84, 71, 20, 17),
        (99, 66, 20, 18),
        (115, 60, 19, 13),
        (128, 55, 17, 7),
        (134, 54, 12, 3),
        (132, 54, 6, 0),
    ] {
        s.pose(
            &[
                ("FANG_UPPER", x, y - gap),
                ("FANG_LOWER", x - lag, y + gap),
                ("VENOM", x - 4, y - gap + 11),
            ],
            3,
        );
    }
    impact(&mut s, id);
    for (dx, dy) in [(6, 0), (11, 2), (14, 6), (16, 12), (16, 20)] {
        s.pose(
            &[("VENOM", 132 - dx, 50 + dy), ("VENOM", 132 + dx, 46 + dy)],
            4,
        );
    }
    s
}

fn paw_trail(id: &str) -> Script {
    let mut s = launch(id, "DRAW", 18, 3);
    for (x, y) in [(41, 90), (50, 80), (57, 88)] {
        s.pose(&[("TRACK", x, y), ("GLINT", x - 10, y - 6)], 4);
    }
    // Two luminous trails find the target from opposite sides of the field.
    for (x, y, spread) in [
        (62, 83, 9),
        (72, 79, 15),
        (83, 74, 20),
        (94, 69, 23),
        (105, 64, 23),
        (116, 60, 18),
        (125, 56, 12),
        (132, 54, 5),
    ] {
        s.pose(
            &[
                ("TRACK", x, y - spread),
                ("TRACK", x - 5, y + spread),
                ("GLINT", x - 14, y + 6),
            ],
            3,
        );
    }
    impact(&mut s, id);
    for (x, y, gap) in [
        (132, 54, 6),
        (126, 53, 10),
        (116, 50, 14),
        (103, 46, 15),
        (87, 44, 11),
        (68, 42, 5),
    ] {
        s.pose(
            &[
                ("TRACK", x, y),
                ("GLINT", x + gap, y - gap / 2),
                ("GLINT", x - gap, y + gap / 2),
            ],
            3,
        );
    }
    s
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::programs;

    #[test]
    fn attacks_land_on_their_cues_and_clear_the_field() {
        // Contact and exclusive end in the renderer's frame coordinates.
        let timing = [
            (37, 65),
            (41, 72),
            (34, 62),
            (37, 70),
            (41, 72),
            (31, 62),
            (37, 68),
            (40, 71),
            (41, 74),
            (34, 67),
            (37, 70),
            (37, 68),
        ];
        for ((id, commands), (contact, end)) in programs().into_iter().zip(timing) {
            let mut frame = 1_u16;
            let mut cues = Vec::new();
            let mut strikes = Vec::new();
            let mut poses = BTreeSet::new();
            let mut live = 0;
            let mut origin = false;
            let mut arrival = false;
            for command in &commands {
                if let Some(wait) = command.strip_prefix("anim_wait ") {
                    frame += 1 + wait.parse::<u16>().expect("numeric wait");
                } else if command == "anim_clearobjs" {
                    live = 0;
                } else if let Some(cue) = command.strip_prefix("anim_sound 0, 1, ") {
                    cues.push((frame, cue.to_owned()));
                } else if let Some(spawn) = command.strip_prefix("anim_obj ") {
                    live += 1;
                    assert!(live <= 3, "{id} exceeds the scanline budget");
                    if spawn.starts_with("BATTLE_ANIM_OBJ_HIT_YFIX,") {
                        strikes.push(frame);
                        continue;
                    }
                    let mut fields = spawn.split(", ").skip(1);
                    let x: i32 = fields.next().expect("x").parse().expect("numeric x");
                    let y: i32 = fields.next().expect("y").parse().expect("numeric y");
                    assert!(
                        (24..=148).contains(&x) && (32..=104).contains(&y),
                        "{id} {spawn}"
                    );
                    poses.insert(spawn);
                    origin |= frame <= 12 && (x - 52).abs() <= 12 && (y - 84).abs() <= 12;
                    arrival |= (contact - 5..contact).contains(&frame)
                        && (x - 132).abs() <= 6
                        && (y - 54).abs() <= 6;
                }
            }
            assert_eq!(
                cues,
                [
                    (1, format!("SFX_MN_{id}_CAST")),
                    (contact, format!("SFX_MN_{id}_HIT"))
                ]
            );
            assert_eq!(strikes, [contact], "{id}");
            assert!(
                origin && arrival && poses.len() >= 16,
                "incomplete path for {id}"
            );
            assert_eq!(live, 0, "{id} leaves objects behind");
            assert_eq!(frame + 1, end, "{id}");
            assert_eq!(commands.last().map(String::as_str), Some("anim_ret"));
        }
    }
}
