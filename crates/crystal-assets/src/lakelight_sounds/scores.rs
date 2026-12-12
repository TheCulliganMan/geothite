//! Hand-scored attack and impact gestures. Time is measured in battle frames.

use anyhow::Result;
use crystal_audio::original_cry::{CryScore, NoisePart, PulsePart};

pub(super) struct Pair {
    pub(super) cast: CryScore,
    pub(super) hit: CryScore,
}

pub(super) fn for_move(id: &str) -> Result<Pair> {
    Ok(match id {
        "HIVE_RIVET" => hive_rivet(),
        "SAP_FLARE" => sap_flare(),
        "BANK_SHOT" => bank_shot(),
        "POLE_STAR" => pole_star(),
        "LOON_ECHO" => loon_echo(),
        "GREY_TAG" => grey_tag(),
        "HERD_ROLL" => herd_roll(),
        "BOG_CHORD" => bog_chord(),
        "TILE_VEIL" => tile_veil(),
        "RUNE_STOMP" => rune_stomp(),
        "PATINA_FANG" => patina_fang(),
        "PAW_TRAIL" => paw_trail(),
        _ => anyhow::bail!("missing Lakelight score for {id}"),
    })
}

// Pulse rows are [frames, start Hz, end Hz, start level, end level].
// The compiler interpolates in register space without resetting phase and
// adds three release frames. The duty pattern cycles once every four frames.
fn pulse(delay: u16, duty: [u8; 4], rows: &[[i32; 5]]) -> PulsePart {
    let mut part = PulsePart {
        delay,
        duty,
        notes: Vec::with_capacity(rows.len()),
        contours: Default::default(),
        duties: Default::default(),
    };
    for &[frames, from, to, start, end] in rows {
        if from != to || start != end {
            part.contours.insert(part.notes.len(), [to, end]);
        }
        part.notes.push([frames, from, start, 0]);
    }
    part
}

// Noise rows are [frames, NR43, level, envelope pace]. The low three bits
// of NR43 select the divider, bit 3 selects periodic rather than broad noise.
fn cue(lead: PulsePart, counter: PulsePart, noise: &[[i32; 4]]) -> CryScore {
    CryScore {
        pulse1: Some(lead),
        pulse2: Some(counter),
        noise: Some(NoisePart {
            delay: 0,
            notes: noise.to_vec(),
        }),
    }
}

fn hive_rivet() -> Pair {
    // Detuned wings tighten to unison under three accelerating ratchet clicks.
    // A blunt hammer sound leaves a high, inharmonic ring in the metal.
    Pair {
        cast: cue(
            pulse(
                0,
                [0, 1, 2, 1],
                &[
                    [12, 147, 233, 4, 9],
                    [10, 220, 330, 7, 10],
                    [10, 313, 494, 8, 3],
                ],
            ),
            pulse(
                3,
                [1, 0, 1, 0],
                &[[16, 161, 318, 3, 7], [13, 312, 494, 6, 2]],
            ),
            &[
                [3, 0x29, 8, 1],
                [10, 0x4a, 2, 0],
                [3, 0x19, 8, 1],
                [7, 0x4a, 3, 0],
                [3, 0x09, 10, 1],
                [6, 0x32, 5, 1],
            ],
        ),
        hit: cue(
            pulse(0, [2; 4], &[[5, 295, 79, 14, 4], [14, 937, 922, 8, 0]]),
            pulse(0, [0; 4], &[[5, 2050, 1860, 10, 4], [15, 1420, 1400, 7, 0]]),
            &[[2, 0x01, 11, 1], [4, 0x43, 7, 2], [8, 0x18, 4, 1]],
        ),
    }
}

fn sap_flare() -> Pair {
    // Three small resin pops kindle a rushing roar. The burst sheds sparks
    // that get higher and quieter while the body of the flame sinks away.
    Pair {
        cast: cue(
            pulse(
                0,
                [1; 4],
                &[
                    [4, 831, 243, 8, 0],
                    [5, 0, 0, 0, 0],
                    [4, 1109, 371, 9, 0],
                    [3, 0, 0, 0, 0],
                    [4, 1397, 469, 10, 0],
                    [16, 132, 392, 4, 10],
                ],
            ),
            pulse(
                11,
                [0, 2, 0, 1],
                &[[13, 98, 139, 2, 6], [12, 136, 299, 5, 2]],
            ),
            &[
                [1, 0x02, 6, 0],
                [8, 0x34, 2, 0],
                [2, 0x03, 7, 1],
                [5, 0x33, 3, 0],
                [2, 0x01, 9, 1],
                [8, 0x52, 4, -2],
                [6, 0x32, 8, -2],
                [4, 0x10, 8, 1],
            ],
        ),
        hit: cue(
            pulse(0, [3, 2, 1, 2], &[[12, 380, 71, 14, 3], [8, 95, 71, 4, 0]]),
            pulse(
                5,
                [0; 4],
                &[
                    [3, 1245, 196, 9, 0],
                    [4, 1661, 441, 7, 0],
                    [3, 0, 0, 0, 0],
                    [5, 2637, 692, 5, 0],
                ],
            ),
            &[
                [5, 0x13, 12, 2],
                [7, 0x32, 9, 2],
                [4, 0x43, 5, 1],
                [6, 0x01, 3, 1],
            ],
        ),
    }
}

fn bank_shot() -> Pair {
    // Puck skates down in pitch until the sharp board rebound on frame 18.
    // A click and hollow knock on contact give way to ice chatter.
    Pair {
        cast: cue(
            pulse(
                0,
                [1; 4],
                &[
                    [4, 330, 115, 11, 3],
                    [14, 1320, 665, 5, 2],
                    [3, 1233, 201, 12, 3],
                    [8, 880, 1661, 5, 1],
                ],
            ),
            pulse(4, [0; 4], &[[14, 1380, 674, 4, 1], [10, 387, 338, 8, 0]]),
            &[
                [3, 0x21, 8, 1],
                [15, 0x00, 3, 0],
                [2, 0x12, 10, 1],
                [9, 0x01, 5, 2],
            ],
        ),
        hit: cue(
            pulse(0, [2; 4], &[[3, 1520, 324, 12, 6], [13, 189, 138, 12, 0]]),
            pulse(
                4,
                [0; 4],
                &[
                    [4, 2217, 1760, 7, 0],
                    [5, 1479, 1319, 6, 0],
                    [6, 1109, 1109, 4, 0],
                ],
            ),
            &[
                [2, 0x02, 11, 1],
                [5, 0x42, 7, 1],
                [3, 0x0a, 6, 1],
                [7, 0x08, 4, 1],
            ],
        ),
    }
}

fn pole_star() -> Pair {
    // A fixed high beacon over a shifting fifth. The aurora breaks into
    // alternating short electrical arcs at frame 28, followed by thunder.
    Pair {
        cast: cue(
            pulse(
                0,
                [0; 4],
                &[
                    [12, 988, 988, 2, 8],
                    [8, 988, 988, 8, 4],
                    [8, 988, 988, 4, 9],
                    [4, 1976, 264, 11, 3],
                ],
            ),
            pulse(
                0,
                [2; 4],
                &[
                    [11, 330, 494, 3, 6],
                    [9, 494, 659, 6, 7],
                    [8, 659, 988, 7, 3],
                    [2, 198, 1180, 11, 5],
                    [2, 162, 988, 9, 4],
                ],
            ),
            &[
                [14, 0x04, 1, -5],
                [14, 0x00, 3, 0],
                [2, 0x08, 11, 1],
                [2, 0x22, 9, 1],
            ],
        ),
        hit: cue(
            pulse(
                0,
                [1, 3, 1, 3],
                &[
                    [3, 2489, 110, 12, 8],
                    [3, 1480, 98, 10, 7],
                    [14, 196, 73, 12, 0],
                ],
            ),
            pulse(0, [0; 4], &[[6, 1976, 988, 9, 4], [14, 988, 988, 6, 0]]),
            &[
                [3, 0x08, 11, 1],
                [2, 0x10, 6, 1],
                [4, 0x01, 12, 1],
                [12, 0x42, 9, 2],
            ],
        ),
    }
}

fn loon_echo() -> Pair {
    // A low upward scoop bends into a sustained, slightly beating call.
    // The answering voice enters late, then trails the falling echo.
    Pair {
        cast: cue(
            pulse(
                0,
                [2; 4],
                &[
                    [8, 369, 554, 2, 10],
                    [9, 554, 548, 10, 8],
                    [6, 548, 740, 8, 10],
                    [13, 740, 725, 10, 1],
                ],
            ),
            pulse(
                7,
                [2; 4],
                &[
                    [8, 365, 550, 1, 6],
                    [10, 550, 545, 6, 4],
                    [11, 545, 735, 5, 1],
                ],
            ),
            &[[8, 0x23, 3, 2], [13, 0x31, 1, 0], [12, 0x22, 2, 5]],
        ),
        hit: cue(
            pulse(
                0,
                [2; 4],
                &[
                    [4, 740, 782, 8, 11],
                    [8, 782, 370, 11, 6],
                    [10, 370, 349, 6, 0],
                ],
            ),
            pulse(5, [2; 4], &[[7, 751, 555, 6, 4], [10, 555, 367, 4, 0]]),
            &[[5, 0x52, 7, 1], [11, 0x21, 2, 4]],
        ),
    }
}

fn grey_tag() -> Pair {
    // Three quick webbed footfalls six frames apart, then a pivot squeak.
    // Leave a little air between the slap and the answering heel tap.
    Pair {
        cast: cue(
            pulse(
                0,
                [1; 4],
                &[
                    [6, 330, 123, 8, 0],
                    [6, 440, 147, 9, 0],
                    [6, 587, 165, 11, 0],
                    [8, 392, 1175, 4, 8],
                ],
            ),
            pulse(
                3,
                [2; 4],
                &[
                    [6, 125, 84, 5, 0],
                    [6, 153, 103, 6, 0],
                    [6, 177, 128, 7, 0],
                    [5, 988, 490, 6, 0],
                ],
            ),
            &[
                [6, 0x22, 6, 1],
                [6, 0x14, 7, 1],
                [6, 0x11, 8, 1],
                [8, 0x01, 3, -3],
            ],
        ),
        hit: cue(
            pulse(
                0,
                [2; 4],
                &[[6, 784, 97, 14, 1], [4, 0, 0, 0, 0], [7, 349, 109, 8, 0]],
            ),
            pulse(1, [0; 4], &[[6, 1479, 220, 10, 0], [10, 784, 1760, 5, 0]]),
            &[[3, 0x02, 13, 1], [7, 0x34, 6, 1], [6, 0x11, 7, 1]],
        ),
    }
}

fn herd_roll() -> Pair {
    // A pair of bass hoofbeats bunch closer together as the herd accelerates.
    // The charge runs up between them and splinters on contact.
    Pair {
        cast: cue(
            pulse(
                0,
                [2; 4],
                &[
                    [10, 160, 77, 10, 1],
                    [9, 177, 80, 11, 2],
                    [7, 197, 81, 12, 3],
                    [6, 221, 85, 13, 4],
                ],
            ),
            pulse(
                4,
                [0, 2, 1, 0],
                &[
                    [10, 102, 77, 6, 1],
                    [9, 123, 92, 7, 1],
                    [5, 147, 114, 9, 3],
                    [4, 194, 1350, 7, 11],
                ],
            ),
            &[
                [4, 0x42, 6, 1],
                [6, 0x54, 4, 1],
                [4, 0x32, 7, 1],
                [5, 0x43, 5, 1],
                [3, 0x21, 8, 1],
                [4, 0x42, 6, 1],
                [3, 0x18, 8, 1],
                [3, 0x08, 10, 1],
            ],
        ),
        hit: cue(
            pulse(0, [2; 4], &[[8, 311, 76, 14, 8], [14, 121, 70, 11, 0]]),
            pulse(
                0,
                [1, 3, 0, 2],
                &[
                    [4, 110, 880, 10, 4],
                    [4, 330, 1760, 8, 3],
                    [4, 495, 2640, 7, 2],
                    [8, 165, 83, 6, 0],
                ],
            ),
            &[
                [4, 0x12, 10, 2],
                [5, 0x43, 11, 1],
                [3, 0x09, 7, 1],
                [10, 0x51, 9, 1],
            ],
        ),
    }
}

fn bog_chord() -> Pair {
    // Three entrances, five frames apart. Hold the root and alternate the
    // upper voices to sustain a minor chord before it curdles and bubbles.
    Pair {
        cast: cue(
            pulse(
                0,
                [2; 4],
                &[
                    [12, 214, 220, 3, 8],
                    [14, 220, 220, 8, 10],
                    [9, 220, 206, 10, 4],
                ],
            ),
            pulse(
                5,
                [1; 4],
                &[
                    [5, 253, 262, 4, 7],
                    [5, 321, 330, 6, 8],
                    [4, 262, 262, 7, 8],
                    [4, 330, 330, 8, 9],
                    [3, 262, 262, 9, 10],
                    [3, 330, 330, 9, 10],
                    [6, 337, 301, 10, 2],
                ],
            ),
            &[
                [5, 0x44, 4, 1],
                [5, 0x33, 4, 1],
                [5, 0x22, 4, 1],
                [13, 0x42, 1, -5],
                [7, 0x28, 4, 2],
            ],
        ),
        hit: cue(
            pulse(
                0,
                [1; 4],
                &[
                    [6, 303, 95, 13, 5],
                    [4, 174, 740, 8, 1],
                    [5, 130, 523, 7, 0],
                    [6, 95, 370, 5, 0],
                ],
            ),
            pulse(
                2,
                [2; 4],
                &[
                    [6, 397, 113, 10, 2],
                    [5, 147, 784, 8, 0],
                    [7, 113, 554, 6, 0],
                ],
            ),
            &[
                [3, 0x22, 10, 1],
                [5, 0x43, 8, 2],
                [4, 0x34, 6, 1],
                [7, 0x52, 5, 1],
            ],
        ),
    }
}

fn tile_veil() -> Pair {
    // Two mirrored runs pass through the same note and reverse. A detuned
    // pair of chimes converges again as the wing fragments disappear.
    Pair {
        cast: cue(
            pulse(
                0,
                [0; 4],
                &[
                    [5, 349, 349, 8, 2],
                    [5, 523, 523, 8, 2],
                    [5, 698, 698, 8, 2],
                    [6, 1047, 1047, 10, 2],
                    [5, 698, 698, 8, 2],
                    [5, 523, 523, 7, 1],
                    [5, 349, 349, 6, 0],
                ],
            ),
            pulse(
                0,
                [1; 4],
                &[
                    [5, 1397, 1397, 6, 1],
                    [5, 1047, 1047, 7, 2],
                    [5, 698, 698, 8, 2],
                    [6, 523, 523, 10, 2],
                    [5, 698, 698, 8, 2],
                    [5, 1047, 1047, 7, 1],
                    [5, 1397, 1397, 6, 0],
                ],
            ),
            &[
                [10, 0x00, 2, 0],
                [10, 0x08, 2, -4],
                [5, 0x08, 5, 1],
                [11, 0x00, 2, 5],
            ],
        ),
        hit: cue(
            pulse(0, [0; 4], &[[5, 2093, 988, 10, 5], [16, 988, 1047, 7, 0]]),
            pulse(0, [1; 4], &[[5, 262, 1109, 11, 6], [16, 1109, 1047, 7, 0]]),
            &[[2, 0x00, 9, 1], [5, 0x18, 4, 1], [8, 0x03, 2, 4]],
        ),
    }
}

fn rune_stomp() -> Pair {
    // A short stone scrape lifts away. The foot comes down on frame 12,
    // waking three successively lower inscriptions in the ground.
    Pair {
        cast: cue(
            pulse(
                0,
                [2; 4],
                &[
                    [8, 91, 170, 4, 7],
                    [4, 0, 0, 0, 0],
                    [5, 270, 74, 15, 9],
                    [12, 92, 71, 9, 2],
                ],
            ),
            pulse(
                12,
                [1; 4],
                &[
                    [6, 587, 554, 9, 2],
                    [6, 440, 415, 9, 2],
                    [5, 294, 277, 9, 2],
                ],
            ),
            &[
                [8, 0x45, 4, -4],
                [4, 0, 0, 0],
                [3, 0x23, 10, 1],
                [7, 0x42, 9, 2],
                [7, 0x53, 7, 1],
            ],
        ),
        hit: cue(
            pulse(0, [2, 2, 1, 2], &[[10, 208, 70, 15, 8], [12, 92, 70, 8, 0]]),
            pulse(0, [1; 4], &[[7, 277, 139, 11, 4], [14, 147, 132, 7, 0]]),
            &[
                [5, 0x33, 10, 1],
                [4, 0x45, 9, 1],
                [4, 0x52, 7, 1],
                [9, 0x54, 5, 1],
            ],
        ),
    }
}

fn patina_fang() -> Pair {
    // Copper jaws scrape toward the same pitch. On the snap, leave a gap
    // before a pair of wet falling drops separate from the metallic ring.
    Pair {
        cast: cue(
            pulse(
                0,
                [0, 0, 1, 0],
                &[[17, 415, 622, 3, 8], [15, 622, 831, 7, 3]],
            ),
            pulse(
                3,
                [1, 1, 0, 1],
                &[[14, 1661, 1175, 3, 6], [15, 1175, 831, 6, 4]],
            ),
            &[
                [9, 0x29, 3, -3],
                [8, 0x1a, 6, 2],
                [8, 0x18, 3, -3],
                [7, 0x09, 6, 1],
            ],
        ),
        hit: cue(
            pulse(
                0,
                [0; 4],
                &[
                    [4, 1661, 166, 14, 7],
                    [4, 0, 0, 0, 0],
                    [6, 880, 209, 10, 0],
                    [7, 660, 155, 8, 0],
                ],
            ),
            pulse(
                0,
                [1; 4],
                &[
                    [2, 1568, 1479, 13, 7],
                    [12, 1245, 1210, 6, 0],
                    [7, 144, 370, 4, 0],
                ],
            ),
            &[
                [2, 0x02, 12, 1],
                [4, 0x19, 9, 1],
                [8, 0x44, 3, 2],
                [6, 0x41, 4, 1],
            ],
        ),
    }
}

fn paw_trail() -> Pair {
    // Alternating soft footfalls leave high sustained trails. Both paths
    // arrive on an octave, then resolve with a quiet answering fifth.
    Pair {
        cast: cue(
            pulse(
                0,
                [1; 4],
                &[
                    [8, 247, 165, 8, 0],
                    [8, 330, 220, 8, 0],
                    [8, 370, 247, 9, 0],
                    [8, 494, 330, 9, 0],
                ],
            ),
            pulse(
                3,
                [0; 4],
                &[
                    [8, 494, 494, 6, 1],
                    [8, 659, 659, 7, 2],
                    [8, 740, 740, 8, 2],
                    [5, 988, 988, 9, 3],
                ],
            ),
            &[
                [8, 0x33, 5, 1],
                [8, 0x24, 5, 1],
                [8, 0x23, 6, 1],
                [8, 0x14, 6, 1],
            ],
        ),
        hit: cue(
            pulse(0, [2; 4], &[[5, 262, 494, 8, 10], [17, 494, 494, 9, 0]]),
            pulse(
                0,
                [0; 4],
                &[
                    [5, 1568, 988, 8, 10],
                    [6, 988, 988, 8, 2],
                    [11, 740, 740, 7, 0],
                ],
            ),
            &[[4, 0x11, 7, 2], [12, 0x00, 4, 3]],
        ),
    }
}
