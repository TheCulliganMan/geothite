//! Native 16px poses. Lift feet independently of heads and markings so an
//! asymmetrical tail, antler or carried object doesn't swap sides every step.
const FRAME_COUNT: usize = 6;
type Palette = [[u8; 3]; 4];

type Pose = [u8; 256];

#[derive(Clone, Copy)]
enum Gait {
    Stride,
    Wing,
    Swim,
    Bounce,
}

fn gait(token: &str) -> Gait {
    match token {
        "silksod" | "dakotaskip" | "rustlebee" | "patchebee" | "rivetqueen" | "mayquip"
        | "hatchrush" | "mothosaic" | "tesslarv" | "flossail" | "parafloss" | "vanechick"
        | "silohawk" | "crowscare" | "pipcorn" | "hushbat" | "deepulse" | "noctector"
        | "bankwing" | "rimefoil" | "skimnymph" | "rondive" | "midgebit" | "skeeterex"
        | "gloamowl" | "squallfin" | "whitewhirl" | "mosquitan" | "inverveil" | "sparkveil"
        | "aurorill" | "polarisma" => Gait::Wing,
        "hushiss" | "castanake" | "rillbow" | "torrout" | "siphlet" | "obelurk" | "pinglet"
        | "paddarray" | "mudnip" | "bankmaw" | "loobit" | "yodeloon" | "reverloon" | "leechimp"
        | "leechurge" | "clinklaw" | "trapnack" | "jiglet" | "trollure" | "crappeller"
        | "pikeling" | "pikeman" | "musketunge" | "keypout" | "latchusk" | "tugget"
        | "lakernaut" | "cinderfin" | "brinebraze" | "scutlet" | "barbelisk" | "wreckquiem"
        | "lutebrisk" | "knotlet" | "lasserp" | "knotitan" | "snugslug" | "mantlsnail"
        | "cloisterra" | "wrigglet" | "pupump" => Gait::Swim,
        "pinit" | "crispip" | "driptip" | "sinknook" | "trilume" | "panoplite" | "tussnip"
        | "podlet" | "pothollow" | "oatlet" | "flourgeist" | "berryboo" | "totlit" | "curdlet"
        | "squeakurd" | "chislet" | "jotlet" | "memofold" | "kensigard" | "riceling"
        | "burrbud" | "agatot" | "bandrake" | "mitwist" | "mispair" | "loomlet" | "cartick"
        | "haulgeist" | "pucklet" | "fencicle" => Gait::Bounce,
        _ => Gait::Stride,
    }
}

// One fit for all six poses, with a one-pixel allowance for the rim.
// Retain the shared foot line and authored difference between rest and lift.
fn fit(poses: &mut [Pose; FRAME_COUNT]) {
    let (mut left, mut top, mut right, mut bottom) = (16, 16, 0, 0);
    for pose in poses.iter() {
        for (i, &ink) in pose.iter().enumerate() {
            if ink != 0 {
                left = left.min(i % 16);
                top = top.min(i / 16);
                right = right.max(i % 16);
                bottom = bottom.max(i / 16);
            }
        }
    }
    let width = right + 1 - left;
    let height = bottom + 1 - top;
    let span = width.max(height);
    let w = ((14 * width + span / 2) / span).max(1);
    let h = ((14 * height + span / 2) / span).max(1);
    for pose in poses {
        let source = *pose;
        pose.fill(0);
        for y in 0..h {
            let sy = top + (y * 2 + 1) * height / (2 * h);
            for x in 0..w {
                let sx = left + (x * 2 + 1) * width / (2 * w);
                pose[(15 - h + y) * 16 + (16 - w) / 2 + x] = source[sy * 16 + sx];
            }
        }
    }
}

fn contact(source: &Pose, gait: Gait, profile: bool, second: bool) -> Pose {
    let mut result = [0; 256];
    let edge = source.iter().rposition(|&p| p != 0).unwrap_or(255) as i32 / 16;
    let swing = if second { 1 } else { -1 };
    for (i, &ink) in source.iter().enumerate() {
        if ink == 0 {
            continue;
        }
        let x = (i % 16) as i32;
        let y = (i / 16) as i32;
        let (mut u, mut v) = (x, y);
        match gait {
            Gait::Stride if y >= edge - 2 => {
                if profile && y >= edge - 1 {
                    u += if x < 8 { swing } else { -swing };
                }
                if (x < 8) == second {
                    v -= 1;
                }
            }
            Gait::Wing if !(5..11).contains(&x) => v += swing,
            Gait::Swim if profile && x >= 10 => v += swing,
            Gait::Swim if profile && x < 6 && second => v -= 1,
            Gait::Swim if !profile && !(6..10).contains(&x) && y > 6 => {
                v += if x < 8 { swing } else { -swing };
            }
            Gait::Swim if !profile && second && y >= 12 => u += 1,
            Gait::Wing | Gait::Bounce if second => v -= 1,
            _ => {}
        }
        result[(v.clamp(1, 14) * 16 + u.clamp(1, 14)) as usize] = ink;
    }
    result
}

type Color = [u8; 3];

fn mix(base: Color, light: Color, amount: u16) -> Color {
    std::array::from_fn(|i| {
        let a = u16::from(base[i]) * (255 - amount);
        ((a + u16::from(light[i]) * amount + 127) / 255) as u8
    })
}

// Preserve each bank's normal/shiny hue pair. The darker outline and a
// highlight on the upper edge keep the shape readable on grass and menus.
fn inks(palette: Palette) -> [Color; 8] {
    let mut colors = [[0; 3]; 8];
    let outline = mix([12, 10, 32], palette[2], 26);
    colors[1] = outline;
    for (ramp, &original) in colors[2..].chunks_exact_mut(3).zip(&palette[1..3]) {
        let [r, g, b] = original.map(u16::from);
        let light = (3 * r + 6 * g + b) / 10;
        let base = mix(
            original,
            [217, 219, 255],
            80u16.saturating_sub(light) * 2 / 3,
        );
        ramp[0] = mix(base, outline, 79);
        ramp[1] = base;
        ramp[2] = mix(base, [255, 255, 238], 98);
    }
    colors
}

fn shaded(pose: &Pose, i: usize, colors: &[Color; 8]) -> [u8; 4] {
    let ink = pose[i];
    // All original regional frames have an empty one-pixel margin.
    let top = if i >= 16 { pose[i - 16] } else { 0 };
    let bottom = if i < 240 { pose[i + 16] } else { 0 };
    let left = if i % 16 != 0 { pose[i - 1] } else { 0 };
    let right = if i % 16 != 15 { pose[i + 1] } else { 0 };
    let index = match ink {
        0 if ![top, left, right, bottom].iter().any(|&v| v == 1 || v == 2) => {
            return [0; 4];
        }
        0 | 3 => 1,
        _ => {
            let highlight =
                (top != ink && (left != ink || bottom == ink)) || (left == 0 && bottom == ink);
            let shadow = bottom != ink || (right != ink && top == ink);
            let value = if highlight {
                2
            } else if shadow {
                0
            } else {
                1
            };
            2 + 3 * usize::from(ink - 1) + value
        }
    };
    let [r, g, b] = colors[index];
    [r, g, b, 255]
}

/// Down-facing idle and step used in map, party and web Pokédex.
pub const FRONT_STEPS: [usize; 2] = [FieldPose::Rest.frame(0), FieldPose::First.frame(0)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldPose {
    Rest,
    First,
    Second,
}

impl FieldPose {
    pub const fn index(self) -> usize {
        match self {
            Self::Rest => 0,
            Self::First => 1,
            Self::Second => 2,
        }
    }

    /// Down, up and profile. Right mirrors the profile at the consumer.
    pub const fn frame(self, direction: usize) -> usize {
        direction + 3 * self.index()
    }

    /// An explicit scene animation clock: rest, first, rest, second.
    pub fn cycle(tick: i32) -> Self {
        [Self::Rest, Self::First, Self::Rest, Self::Second][tick.rem_euclid(4) as usize]
    }

    /// Keep the planted pose at both ends of every tile. A walk's translation
    /// advances independently, so turns and scene cuts never move the anchor.
    pub fn travel(progress: f32, second_contact: bool) -> Self {
        if !(0.16..0.78).contains(&progress) {
            Self::Rest
        } else if second_contact {
            Self::Second
        } else {
            Self::First
        }
    }
}

/// Runtime adds a second contact pose in each direction (right is mirrored).
pub const SHEET_HEIGHT: u32 = 9 * 16;

/// Render the shared 16×16 minisprite bank. Original regional banks use the
/// established fit/shading pass; redrawn and custom banks keep literal ink.
pub fn walking_rgba(
    token: &str,
    bank: &[u8],
    palettes: [u16; 4],
    shiny: bool,
    original: bool,
) -> anyhow::Result<Vec<u8>> {
    let art = crate::minnesota_mini_art::refinement(token, bank);
    let (bank, words) = art.map_or((bank, palettes), |art| {
        (
            art.bank.as_slice(),
            art.palette_override
                .map_or(palettes, |pair| pair[usize::from(shiny)]),
        )
    });
    let authored_motion = art.is_some();
    let frame_count = if authored_motion { 9 } else { FRAME_COUNT };
    // Retain existing lite shading for the older, registered stock art only.
    let regional = original && art.is_none();
    anyhow::ensure!(
        bank.len() == frame_count * 64,
        "walking bank must contain {frame_count} complete 16x16 frames"
    );
    anyhow::ensure!(
        bank.chunks_exact(64)
            .all(|frame| frame.iter().any(|&byte| byte != 0)),
        "blank frame in walking bank"
    );
    anyhow::ensure!(
        words.iter().all(|&word| word <= 0x7fff),
        "walking palette is not RGB555"
    );
    let palette: Palette = words.map(|word| {
        std::array::from_fn(|channel| {
            let val = ((word >> (channel * 5)) & 31) as u8;
            (val << 3) | (val >> 2)
        })
    });
    let decode = |frame| {
        std::array::from_fn(|i| {
            let (x, y) = (i % 16, i / 16);
            let offset = (frame * 4 + (y / 8) * 2 + x / 8) * 16 + (y % 8) * 2;
            let shift = 7 - x % 8;
            ((bank[offset] >> shift) & 1) | (((bank[offset + 1] >> shift) & 1) << 1)
        })
    };
    let mut poses: [Pose; FRAME_COUNT] = std::array::from_fn(|frame| {
        if authored_motion {
            [0; 256]
        } else {
            decode(frame)
        }
    });
    if regional {
        fit(&mut poses);
    }
    let colors = inks(palette);
    let gait = gait(token);
    let mut output = Vec::with_capacity(16 * SHEET_HEIGHT as usize * 4);
    for frame in 0..9 {
        let index = if frame < 6 { frame } else { frame - 3 };
        let pose = if authored_motion {
            decode(frame)
        } else if frame >= 6 || (regional && frame >= 3) {
            contact(&poses[index], gait, index % 3 == 2, frame >= 6)
        } else {
            poses[index]
        };
        for (i, &ink) in pose.iter().enumerate() {
            let pixel = if regional {
                shaded(&pose, i, &colors)
            } else {
                let [r, g, b] = palette[usize::from(ink)];
                [r, g, b, if ink == 0 { 0 } else { 255 }]
            };
            output.extend_from_slice(&pixel);
        }
    }
    Ok(output)
}
