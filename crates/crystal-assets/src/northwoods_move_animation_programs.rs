//! Native object choreography for the fourteen imported attacks.
use super::IMPORTED_MOVES;
use crate::minnesota_signature_animations::Script;

pub(super) fn programs() -> Vec<(&'static str, Vec<String>)> {
    // Incoming rings remain on screen together rather than jumping back to
    // the attacker each time another pulse starts.
    let mut water = Script::new("IMPORT_");
    water.sound("SFX_BUBBLEBEAM");
    water.pose(&[("WAVE", 54, 83)], 6);
    for (x, y) in [
        (69, 78),
        (83, 73),
        (96, 68),
        (109, 63),
        (121, 58),
        (132, 54),
    ] {
        water.pose(&[("WAVE", x, y), ("WAVE", x - 17, y + 7)], 4);
    }
    water.pose(&[("WAVE", 132, 54)], 13);
    water.hit();

    let mut jet = Script::new("IMPORT_");
    jet.pose(&[("WATER", 46, 88)], 5);
    jet.sound("SFX_WATER_GUN");
    for (x, y) in [
        (53, 85),
        (62, 81),
        (73, 77),
        (86, 72),
        (101, 66),
        (117, 60),
        (132, 54),
    ] {
        jet.pose(&[("WATER", x, y), ("WAKE", x - 17, y + 8)], 3);
    }
    jet.hit();
    jet.pose(&[("WAVE", 132, 54), ("WATER", 138, 62)], 5);
    jet.pose(&[("WAVE", 136, 49), ("WATER", 144, 66)], 5);

    let mut ice = Script::new("IMPORT_");
    ice.pose(&[("SHARD", 54, 83)], 5);
    ice.pose(&[("SHARD", 47, 86)], 4);
    ice.sound("SFX_SHARPEN");
    for (x, y) in [(55, 83), (65, 79), (78, 74), (93, 68), (111, 60), (132, 53)] {
        ice.pose(&[("SHARD", x, y)], 3);
    }
    ice.hit();
    for spread in [6, 11, 15] {
        ice.pose(
            &[
                ("FROST", 131 - spread, 54 - spread),
                ("FROST", 131 + spread, 54 + spread),
            ],
            4,
        );
    }

    let mut energy = Script::new("IMPORT_");
    for (x, y) in [(16, 0), (10, 9), (0, 11), (-8, 7), (-8, 0), (-3, -5)] {
        energy.pose(
            &[
                ("ORB", 52, 80),
                ("LEAF", 52 + x, 80 + y),
                ("LEAF", 52 - x, 80 - y),
            ],
            4,
        );
    }
    energy.sound("SFX_PSYCHIC");
    for (x, y) in [
        (59, 78),
        (68, 75),
        (79, 71),
        (92, 66),
        (106, 61),
        (121, 56),
        (133, 54),
    ] {
        energy.pose(&[("ORB", x, y), ("LEAF", x - 13, y + 7)], 3);
    }
    for spread in [7, 12, 16] {
        energy.pose(
            &[
                ("LEAF", 131 - spread, 54 - spread),
                ("LEAF", 131 + spread, 54 + spread),
                ("ORB", 132, 54),
            ],
            4,
        );
    }
    energy.hit();

    let mut drain = Script::new("IMPORT_");
    drain.pose(&[("FIST", 54, 84)], 5);
    drain.pose(&[("FIST", 45, 87)], 5);
    drain.sound("SFX_MEGA_PUNCH");
    for (x, y) in [(55, 85), (69, 80), (87, 73), (109, 64), (132, 54)] {
        drain.pose(&[("FIST", x, y)], 3);
    }
    drain.hit();
    drain.sound("SFX_GIGA_DRAIN");
    for (x, y, spread) in [
        (128, 55, 3),
        (118, 58, 8),
        (105, 63, 11),
        (91, 68, 12),
        (77, 74, 9),
        (63, 80, 6),
        (51, 87, 3),
    ] {
        drain.pose(&[("MOTE", x, y - spread), ("MOTE", x + 4, y + spread)], 4);
    }
    drain.pose(&[("ORB", 51, 87)], 7);

    let mut signal = Script::new("IMPORT_");
    signal.pose(&[("BEAM_GREEN", 54, 83)], 6);
    signal.sound("SFX_PSYBEAM");
    for (step, (x, y)) in [
        (64, 78),
        (73, 73),
        (82, 76),
        (91, 68),
        (100, 59),
        (109, 62),
        (118, 63),
        (127, 57),
        (134, 50),
    ]
    .into_iter()
    .enumerate()
    {
        let (front, back) = if step % 2 == 0 {
            ("BEAM_BLUE", "BEAM_GREEN")
        } else {
            ("BEAM_GREEN", "BEAM_BLUE")
        };
        signal.pose(
            &[
                (front, x, y),
                (back, x - 17, y + 8),
                (front, x - 34, y + 16),
            ],
            3,
        );
    }
    signal.pose(&[("BEAM_GREEN", 128, 47), ("BEAM_BLUE", 136, 64)], 6);
    signal.hit();

    let mut iron = Script::new("IMPORT_");
    for (x, y) in [(50, 84), (47, 87), (43, 89), (42, 90)] {
        iron.pose(&[("RAM", x, y), ("STAR", 98 - x, y - 14)], 5);
    }
    iron.sound("SFX_HEADBUTT");
    for (x, y) in [(51, 86), (64, 81), (81, 74), (102, 65), (126, 55)] {
        iron.pose(&[("RAM", x, y), ("METAL", x + 8, y - 2)], 3);
    }
    iron.hit();
    for distance in [6, 12, 17] {
        iron.pose(
            &[
                ("STAR", 131 - distance, 54 - distance),
                ("STAR", 131 + distance, 54 + distance),
            ],
            4,
        );
    }

    let mut scissor = Script::new("IMPORT_");
    scissor.pose(&[("CUT_LEFT", 58, 81), ("CUT_RIGHT", 59, 81)], 7);
    scissor.sound("SFX_CUT");
    for (x, y) in [(73, 67), (89, 54), (104, 42), (118, 48), (134, 60)] {
        scissor.pose(&[("CUT_LEFT", x, y)], 3);
    }
    scissor.sound("SFX_CUT");
    for (x, y) in [(104, 77), (112, 70), (119, 64), (127, 58), (134, 52)] {
        scissor.pose(&[("CUT_RIGHT", x, y), ("CUT_LEFT", 133, 55)], 3);
    }
    scissor.pose(&[("CUT_LEFT", 132, 54), ("CUT_RIGHT", 132, 54)], 7);
    scissor.hit();

    let mut wind = Script::new("IMPORT_");
    wind.sound("SFX_RAZOR_WIND");
    for (x, y) in [
        (54, 83),
        (63, 76),
        (72, 69),
        (81, 69),
        (90, 72),
        (99, 67),
        (108, 57),
        (119, 52),
        (131, 54),
    ] {
        wind.pose(
            &[
                ("CURL_LEFT", x, y),
                ("CURL_RIGHT", x - 8, y - 15),
                ("STAR", x + 7, y + 12),
            ],
            4,
        );
    }
    wind.pose(&[("CURL_LEFT", 137, 42), ("CURL_RIGHT", 125, 65)], 6);
    wind.hit();

    let mut voice = Script::new("IMPORT_");
    voice.pose(&[("VOICE", 52, 84), ("STAR", 62, 82)], 6);
    voice.sound("SFX_SING");
    for (x, y, spread) in [
        (61, 81, 4),
        (72, 77, 7),
        (83, 73, 10),
        (95, 69, 13),
        (107, 64, 15),
        (119, 60, 11),
        (134, 54, 8),
    ] {
        voice.pose(
            &[
                ("VOICE", x, y - spread),
                ("VOICE", x - 6, y + spread),
                ("STAR", x + 5, y),
            ],
            4,
        );
    }
    voice.pose(&[("WAVE", 133, 55), ("STAR", 133, 55)], 8);
    voice.hit();

    let mut gleam = Script::new("IMPORT_");
    gleam.pose(&[("STAR", 132, 55)], 6);
    gleam.sound("SFX_PSYCHIC");
    for (x, y) in [
        (7, 0),
        (10, 4),
        (12, 10),
        (8, 16),
        (0, 18),
        (-6, 15),
        (-8, 9),
        (-6, 3),
    ] {
        gleam.pose(
            &[
                ("STAR", 132 - x, 55 - y),
                ("STAR", 132 + x, 55 + y),
                ("STAR", 132 + y, 55 - x),
                ("STAR", 132 - y, 55 + x),
            ],
            4,
        );
    }
    gleam.pose(&[("CRESCENT", 121, 46), ("CRESCENT", 143, 64)], 6);
    gleam.hit();

    let mut rough = Script::new("IMPORT_");
    rough.pose(&[("PALM", 56, 85)], 6);
    rough.sound("SFX_COMET_PUNCH");
    for (first, second, x, y) in [
        ("PALM", "FIST", 118, 43),
        ("PALM", "FIST", 127, 48),
        ("FIST", "PALM", 146, 66),
        ("FIST", "PALM", 137, 58),
        ("PALM", "FIST", 120, 68),
        ("PALM", "FIST", 127, 61),
    ] {
        rough.pose(&[(first, x, y), (second, 265 - x, 110 - y)], 4);
    }
    rough.pose(&[("PALM", 119, 54), ("FIST", 143, 54)], 4);
    rough.pose(&[("PALM", 127, 54), ("FIST", 137, 54)], 4);
    rough.hit();

    let mut moon = Script::new("IMPORT_");
    moon.pose(&[("CRESCENT", 53, 66), ("STAR", 54, 65)], 6);
    moon.sound("SFX_MOONLIGHT");
    moon.pose(&[("MOON", 54, 65)], 7);
    for (x, y) in [
        (61, 58),
        (70, 51),
        (79, 44),
        (88, 39),
        (97, 36),
        (106, 35),
        (115, 37),
        (123, 41),
        (129, 47),
        (133, 54),
    ] {
        moon.pose(&[("MOON", x, y), ("STAR", x - 11, y + 6)], 4);
    }
    moon.pose(
        &[
            ("CRESCENT", 120, 43),
            ("CRESCENT", 142, 66),
            ("STAR", 132, 54),
        ],
        6,
    );
    moon.hit();

    let mut poison = Script::new("IMPORT_");
    poison.pose(&[("VENOM", 54, 83)], 6);
    poison.pose(&[("VENOM", 47, 86)], 4);
    poison.sound("SFX_POISON_STING");
    for (x, y) in [(59, 81), (73, 77), (90, 71), (110, 63), (134, 54)] {
        poison.pose(&[("VENOM", x, y)], 3);
    }
    poison.hit();
    for (dx, dy) in [(6, -4), (10, -9), (14, -11), (16, -8), (17, 0)] {
        poison.pose(
            &[("DROP", 131 - dx, 48 + dy), ("DROP", 131 + dx, 63 + dy)],
            4,
        );
    }

    IMPORTED_MOVES
        .into_iter()
        .zip(
            [
                water, jet, ice, energy, drain, signal, iron, scissor, wind, voice, gleam, rough,
                moon, poison,
            ]
            .map(Script::finish),
        )
        .collect()
}
