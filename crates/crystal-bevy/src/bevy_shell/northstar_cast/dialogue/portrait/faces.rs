//! Facial landmarks are in the native 56-pixel trainer drawing. Each face
//! carries a cheek sample and an outline sample to protect custom pack art.
use super::{Ink, Panel, Reaction};

type Point = (usize, usize);
const LINE: Ink = [19, 14, 43];
const TEETH: Ink = [255, 250, 228];
const LIP: Ink = [148, 48, 64];

struct Face {
    eyes: (usize, usize, usize),
    mouth: Point,
    cheek: Point,
    outline: Point,
    skin: Ink,
    beard: Option<Ink>,
}

fn face(name: &str) -> Option<Face> {
    // Eye centers and common eye line, mouth center, two registration
    // points, then complexion. Avrin's profile shows only one eye.
    let (eyes, mouth, cheek, outline, skin) = match name {
        "RYAN" => ((21, 27, 15), (24, 19), (28, 17), (22, 19), [255, 190, 129]),
        "VAREL" => ((19, 25, 13), (21, 16), (20, 15), (21, 16), [255, 193, 141]),
        "TORVEN" => ((27, 33, 11), (31, 14), (29, 11), (29, 15), [255, 176, 122]),
        "AVRIN" => ((28, 28, 14), (27, 18), (26, 16), (25, 18), [212, 128, 74]),
        "BRANNIC" => ((26, 32, 7), (30, 11), (28, 9), (29, 11), [165, 95, 61]),
        "SAVEN" => ((21, 27, 11), (25, 14), (23, 13), (23, 14), [251, 199, 142]),
        "SIVREN" => ((22, 27, 11), (26, 14), (25, 13), (25, 14), [255, 171, 114]),
        "ORLIS" => ((25, 30, 7), (28, 11), (26, 9), (26, 11), [255, 178, 120]),
        "NOREK" => ((26, 31, 10), (28, 13), (27, 11), (28, 13), [253, 181, 128]),
        "FERN" => ((27, 31, 8), (29, 12), (28, 11), (27, 8), [254, 206, 156]),
        "FLINT" => ((26, 31, 9), (30, 12), (28, 11), (29, 12), [208, 127, 77]),
        "VEIL" => ((22, 28, 10), (24, 13), (24, 12), (23, 13), [252, 210, 166]),
        "HALDEN" => ((21, 27, 7), (25, 11), (24, 10), (23, 11), [253, 186, 126]),
        "CASEY" => ((25, 31, 13), (31, 16), (29, 15), (30, 16), [255, 193, 141]),
        "REED" => ((26, 32, 14), (31, 17), (29, 16), (30, 17), [255, 193, 141]),
        "JOSIE" => ((23, 29, 14), (29, 17), (27, 16), (29, 17), [255, 193, 141]),
        "OFFICER" => ((24, 29, 10), (27, 14), (24, 13), (27, 14), [254, 201, 148]),
        _ => return None,
    };
    let beard = match name {
        "TORVEN" => Some([172, 61, 35]),
        "BRANNIC" => Some([207, 196, 194]),
        "ORLIS" => Some([80, 48, 42]),
        "NOREK" => Some([226, 230, 242]),
        _ => None,
    };
    Some(Face {
        eyes,
        mouth,
        cheek,
        outline,
        skin,
        beard,
    })
}

fn smile_eyes(actor: &mut Panel, name: &str, face: &Face) {
    let (a, b, y) = face.eyes;
    // Some eyes have a second row of lashes or a fourth pixel of sclera.
    // Erase those in the local complexion before drawing the closed lids.
    match name {
        "JOSIE" => {
            actor.rect(23, 16, 2, 1, face.skin);
            actor.rect(28, 13, 4, 3, face.skin);
        }
        "VAREL" => actor.rect(23, 13, 4, 3, face.skin),
        "SIVREN" | "HALDEN" | "REED" | "CASEY" | "RYAN" => {
            actor.rect(b - 1, y, 4, 2, face.skin);
        }
        _ => {}
    }
    for x in [a, b] {
        actor.rect(x - 1, y, 3, 2, face.skin);
        actor.rect(x, y, 1, 1, LINE);
        actor.rect(x - 1, y + 1, 1, 1, LINE);
        actor.rect(x + 1, y + 1, 1, 1, LINE);
    }
}

fn expression(actor: &mut Panel, name: &str, face: &Face, reaction: Reaction) {
    if reaction == Reaction::Listening {
        return;
    }
    let (x, y) = face.mouth;
    let (left, right, eye) = face.eyes;
    let base = face.beard.unwrap_or(face.skin);
    if name == "RYAN" {
        // The battle pose has an upturned smile and heavy angled eyebrows.
        actor.rect(x + 3, y - 1, 1, 1, base);
        if reaction != Reaction::Resolve {
            actor.rect(left - 1, eye - 2, 3, 2, base);
            actor.rect(right, eye - 2, 3, 2, base);
        }
    }
    let lips = match reaction {
        Reaction::Warm => {
            smile_eyes(actor, name, face);
            ["#...#", ".###."]
        }
        Reaction::Concern => {
            actor.rect(left, eye - 2, 2, 1, LINE);
            actor.rect(right - 1, eye - 2, 2, 1, LINE);
            actor.rect(left - 1, eye - 1, 1, 1, LINE);
            actor.rect(right + 1, eye - 1, 1, 1, LINE);
            [".###.", "#...#"]
        }
        Reaction::Resolve => {
            actor.rect(left - 1, eye - 2, 2, 1, LINE);
            actor.rect(left + 1, eye - 1, 1, 1, LINE);
            actor.rect(right, eye - 2, 2, 1, LINE);
            actor.rect(right - 1, eye - 1, 1, 1, LINE);
            if name == "BRANNIC" {
                actor.rect(left, eye, 1, 1, TEETH);
                actor.rect(right, eye, 1, 1, TEETH);
            }
            ["####.", "....#"]
        }
        Reaction::Question => {
            actor.rect(right - 1, eye - 1, 3, 1, face.skin);
            actor.rect(right - 1, eye - 2, 3, 1, LINE);
            actor.rect(right + 2, eye - 1, 1, 1, LINE);
            [".###.", ".#r#."]
        }
        Reaction::Emphasis => ["#www#", ".#r#."],
        Reaction::Listening => return,
    };
    // Keep Varel's brass whistle and the collar below Veil's chin intact.
    let y = if name == "VAREL" { y - 1 } else { y };
    for (dy, row) in lips.iter().enumerate() {
        for (dx, c) in row.bytes().enumerate() {
            let ink = match c {
                b'#' => LINE,
                b'w' => TEETH,
                b'r' => LIP,
                _ => base,
            };
            actor.rect(x - 2 + dx, y + dy, 1, 1, ink);
        }
    }
    if matches!(name, "JOSIE" | "SIVREN") {
        actor.rect(x - 2, y + 2, 4, 1, face.skin);
    }
}

// Gestures overlap the near shoulder. Keep the finger tips just below the
// eyes and carry the sleeve through the lower edge of the photograph.
fn gesture(card: &mut Panel, face: &Face, reaction: Reaction, left: bool) {
    let hand = match reaction {
        Reaction::Question => [
            "..##......",
            ".#ll#.....",
            "..#ls#....",
            "...#ls#...",
            "..##ls##..",
            ".#llllss#.",
            ".#ss#lls#.",
            "..#sslss#.",
            "..#lllls#.",
            "...#sss#..",
            "..#wwwww#.",
            "..#ccccc#.",
        ],
        Reaction::Resolve => [
            "..........",
            "..........",
            "..######..",
            ".#llslls#.",
            "#lslslsls#",
            "#lslsssss#",
            ".#llllls#.",
            "..#slsss#.",
            "..#lllls#.",
            "...#sss#..",
            "..#wwwww#.",
            "..#ccccc#.",
        ],
        Reaction::Emphasis => [
            "...##.....",
            "..#ll#....",
            "..#ls#....",
            "..#ls#....",
            "..#ls###..",
            ".##lllls#.",
            "#llslsls#.",
            ".#lsssss#.",
            "..#lllls#.",
            "...#sss#..",
            "..#wwwww#.",
            "..#ccccc#.",
        ],
        _ => return,
    };
    let shadow = face.skin.map(|v| (u16::from(v) * 3 / 4) as u8);
    for (dy, row) in hand.iter().enumerate() {
        for (dx, ch) in row.bytes().enumerate() {
            let ink = match ch {
                b'#' => LINE,
                b'l' => face.skin,
                b's' => shadow,
                b'w' => TEETH,
                b'c' => [52, 78, 105],
                _ => continue,
            };
            let x = if left { 22 - 2 * dx } else { 38 + 2 * dx };
            card.rect(x, 35 + dy * 2, 2, 2, ink);
        }
    }
}

// Several field actors share a trainer class. Keep its native face and
// distinguish their jobs with headgear on the dialogue copy only.
fn story_crop(name: &str, pixels: &[u8]) -> Option<Point> {
    if name == "VOSS"
        && pixels.get((10 * 56 + 23) * 4..(10 * 56 + 23) * 4 + 3) == Some(&[242, 195, 166])
        && pixels.get((10 * 56 + 20) * 4..(10 * 56 + 20) * 4 + 3) == Some(&[19, 14, 43])
    {
        return Some((25, 9));
    }
    let (center, cheek, outline, skin) = match name {
        "IVY" | "JO" => ((22, 11), (21, 11), (18, 11), [255, 187, 139]),
        "VOSS" => ((25, 7), (24, 7), (21, 7), [254, 211, 172]),
        "HALE" => ((28, 10), (27, 10), (23, 10), [223, 147, 88]),
        "FINN" => ((26, 8), (22, 8), (21, 8), [255, 206, 156]),
        "COURIER" | "FOREMAN" => ((23, 11), (22, 11), (18, 11), [255, 199, 145]),
        "ELLIS" => ((35, 12), (33, 12), (30, 12), [255, 185, 122]),
        "MINA" | "SERA" | "NELL" => ((23, 11), (22, 11), (20, 11), [253, 200, 148]),
        "IVER" => ((24, 10), (23, 10), (20, 10), [182, 103, 47]),
        "GALE" => ((31, 10), (30, 11), (28, 10), [215, 135, 89]),
        "COUSIN" => ((24, 15), (24, 15), (20, 15), [219, 120, 66]),
        _ => return None,
    };
    let sample = |(x, y): Point| {
        let start = (56 * y + x) * 4;
        &pixels[start..start + 3]
    };
    (sample(cheek) == skin && sample(outline) == LINE).then_some(center)
}

// Match the residents' field swatches. The class art is shared with unrelated
// battles, so apply these colors only inside the registered dialogue crop.
fn field_ink(name: &str, ink: Ink) -> Ink {
    match (name, ink) {
        ("MINA" | "NELL" | "SERA", [182, 32, 122]) => [162, 81, 52],
        ("MINA" | "NELL" | "SERA", [104, 8, 86]) => [103, 46, 43],
        ("MINA" | "NELL" | "SERA", [211, 61, 150] | [239, 81, 161]) => [226, 138, 82],
        ("MINA" | "NELL" | "SERA", [76, 16, 95]) => [107, 51, 68],
        ("MINA", [114, 27, 123]) => [40, 55, 106],
        ("NELL" | "SERA", [114, 27, 123]) => [232, 134, 73],
        ("FOREMAN", [203, 76, 63] | [184, 64, 56]) => [126, 67, 47],
        ("JO", [87, 90, 81]) => [103, 55, 53],
        ("JO", [98, 100, 92] | [137, 121, 104]) => [156, 83, 58],
        ("ELLIS", [72, 159, 181]) => [195, 101, 49],
        ("ELLIS", [59, 139, 162]) => [150, 69, 37],
        ("ELLIS", [45, 77, 95]) => [121, 65, 44],
        ("ELLIS", [253, 232, 196]) => [152, 198, 180],
        ("FINN", [225, 59, 67] | [229, 71, 73]) => [33, 70, 83],
        ("FINN", [105, 25, 66] | [143, 32, 66]) => [26, 46, 66],
        ("FINN", [255, 206, 156] | [254, 196, 143]) => [230, 150, 99],
        ("COUSIN", [182, 95, 54]) => [152, 83, 56],
        ("COUSIN", [86, 32, 66]) => [49, 35, 55],
        ("COUSIN", [88, 40, 126] | [130, 57, 120]) => [247, 178, 64],
        _ => ink,
    }
}

// The profile, radio, scarf and cap live only in the dialogue inset.
fn details(card: &mut Panel, name: &str) {
    // Work in the same two-pixel grid as the close-up.
    let mut patch = |x: usize, y: usize, rows: &[&str], dark: Ink, light: Ink| {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, c) in row.bytes().enumerate() {
                let ink = match c {
                    b'#' => LINE,
                    b'+' => light,
                    b'-' => dark,
                    b'w' => TEETH,
                    b'g' => super::GOLD,
                    b's' => [253, 200, 148],
                    _ => continue,
                };
                card.rect(3 + 2 * (x + dx), 3 + 2 * (y + dy), 2, 2, ink);
            }
        }
    };
    match name {
        "COUSIN" => patch(
            5,
            0,
            &[
                "......########.......",
                "....##+++++---##.....",
                "...#+++++++-----#....",
                "..#+++++++-------#...",
                ".#+++++####-----##...",
                ".#----#....#--#######",
                ".#####ggg############",
            ],
            [48, 79, 110],
            [77, 115, 150],
        ),
        "ELLIS" => patch(
            2,
            13,
            &[
                "..#.....", "..#.....", "..#.....", "..#.....", ".######.", "#-++++-#", "#------#",
                "#-gggg-#", "#------#", "#-####-#", "#------#", "#-####-#", ".######.",
            ],
            [33, 70, 83],
            [152, 198, 180],
        ),
        "FINN" => {
            patch(
                8,
                0,
                &[
                    ".....#########....",
                    "....#+++++++--#...",
                    "...#+++++++++--#..",
                    "..#++#++#++#++--#.",
                    ".#################",
                    ".#--+--+--+--+--+#",
                    "..################",
                ],
                [121, 65, 44],
                [195, 101, 49],
            );
            patch(
                7,
                17,
                &[
                    "##............###",
                    "#-############+-#",
                    ".#++--------++-#.",
                    "..#-++++++++--#..",
                    "...###########...",
                ],
                [33, 70, 83],
                [152, 198, 180],
            );
        }
        "NELL" => {
            patch(12, 15, &["#ww#", "s##s"], LINE, TEETH);
            patch(
                12,
                10,
                &[
                    ".........##.",
                    "........#--#",
                    "........#+-#",
                    "........#--#",
                    ".........#..",
                    ".......##...",
                    "....###.....",
                    "..##........",
                ],
                [64, 62, 79],
                [176, 180, 193],
            );
        }
        "FOREMAN" => patch(
            10,
            16,
            &[".-..-..-.", "..----.-.", "...---..."],
            [111, 60, 52],
            TEETH,
        ),
        _ => {}
    }
}

fn headgear(card: &mut Panel, name: &str) {
    let (shade, lit) = match name {
        "MINA" => ([40, 55, 106], [83, 118, 178]),
        "NELL" => ([177, 78, 38], [255, 148, 65]),
        "FOREMAN" => ([183, 117, 36], [255, 210, 74]),
        _ => return,
    };
    let rows = if name == "MINA" {
        [
            "....###########.....",
            "..##+++++++++++##...",
            ".#++*********++++#..",
            "#+++++++++++++++##..",
            ".#-----ggg------#...",
            "..#----ggg------#...",
            ".###############....",
            "##########..........",
        ]
    } else {
        [
            "......######........",
            "....##**++*+##......",
            "...#**++++++*+#.....",
            "..#++####++++++#....",
            ".#++#*wwg#++++++#...",
            ".#--#wwgg#-------#..",
            "####-####-#########.",
            "#+++++++++++++++++#.",
        ]
    };
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            let color = match c {
                b'#' => LINE,
                b'-' => shade,
                b'+' => lit,
                b'*' => [255, 226, 176],
                b'g' => super::GOLD,
                b'w' => TEETH,
                _ => continue,
            };
            card.rect(13 + x * 2, 5 + y * 2, 2, 2, color);
        }
    }
}

pub(super) fn paint(card: &mut Panel, name: &str, reaction: Reaction, pixels: &[u8]) {
    let sample = |(x, y): Point| {
        let start = (56 * y + x) * 4;
        [pixels[start], pixels[start + 1], pixels[start + 2]]
    };
    if let Some((center, eye)) = story_crop(name, pixels) {
        if name == "IVY" {
            super::ivy::paint(card, reaction);
        } else if name == "VOSS" {
            super::voss::paint(card, reaction);
        } else {
            closeup(card, name, pixels, center - 14, eye.saturating_sub(11));
            headgear(card, name);
            details(card, name);
        }
        return;
    }
    let Some(face) = face(name).filter(|f| sample(f.cheek) == f.skin && sample(f.outline) == LINE)
    else {
        // Preserve a replacement portrait at its own size and framing.
        for (i, &[r, g, b, a]) in pixels.as_chunks::<4>().0.iter().enumerate() {
            if a != 0 {
                card.rect(i % 56 + 3, i / 56 + 3, 1, 1, [r, g, b]);
            }
        }
        return;
    };
    let mut actor = Panel {
        width: 56,
        pixels: pixels.to_vec(),
    };
    expression(&mut actor, name, &face, reaction);
    let (a, b, eye) = face.eyes;
    let left_hand = name == "REED" || name == "AVRIN" || name == "FLINT";
    let center = (a + b) / 2;
    let x0 = match reaction {
        Reaction::Question | Reaction::Resolve | Reaction::Emphasis => {
            if left_hand {
                center - 16
            } else {
                center - 12
            }
        }
        _ => center - 14,
    };
    let y0 = eye.saturating_sub(if reaction == Reaction::Concern {
        14
    } else {
        11
    });
    closeup(card, name, &actor.pixels, x0, y0);
    // Keep the native salute, camera, crossed arms and raised hands.
    if matches!(
        name,
        "REED" | "AVRIN" | "BRANNIC" | "TORVEN" | "CASEY" | "HALDEN"
    ) {
        gesture(card, &face, reaction, left_hand);
    }
}

fn closeup(card: &mut Panel, name: &str, pixels: &[u8], x0: usize, y0: usize) {
    // Double only whole pixels. This keeps the eye whites and mouth shapes
    // clean even on characters whose original pupils occupy a single pixel.
    let colors = pixels.as_chunks::<4>().0;
    for y in 0..28 {
        for x in 0..28 {
            let [r, g, b, alpha] =
                colors[(y + y0) * 56 + x0 + if name == "MINA" { 27 - x } else { x }];
            if alpha != 0 {
                card.rect(3 + x * 2, 3 + y * 2, 2, 2, field_ink(name, [r, g, b]));
            }
        }
    }
}
