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

pub(super) fn paint(card: &mut Panel, name: &str, reaction: Reaction, pixels: &[u8]) {
    let sample = |(x, y): Point| {
        let start = (56 * y + x) * 4;
        [pixels[start], pixels[start + 1], pixels[start + 2]]
    };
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
    // Double only whole pixels. This keeps the eye whites and mouth shapes
    // clean even on characters whose original pupils occupy a single pixel.
    let colors = actor.pixels.as_chunks::<4>().0;
    for y in 0..28 {
        for x in 0..28 {
            let [r, g, b, alpha] = colors[(y + y0) * 56 + x + x0];
            if alpha != 0 {
                card.rect(3 + x * 2, 3 + y * 2, 2, 2, [r, g, b]);
            }
        }
    }
    // Keep the native salute, camera, crossed arms and raised hands.
    if matches!(
        name,
        "REED" | "AVRIN" | "BRANNIC" | "TORVEN" | "CASEY" | "HALDEN"
    ) {
        gesture(card, &face, reaction, left_hand);
    }
}
