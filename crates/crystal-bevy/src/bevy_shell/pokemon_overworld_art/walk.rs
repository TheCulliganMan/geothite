//! Native 16px poses. Lift feet independently of heads and markings so an
//! asymmetrical tail, antler or carried object doesn't swap sides every step.
use image::{Rgba, RgbaImage, imageops};

use super::{FRAME_COUNT, Palette};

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
        "silksod" | "dakotaskip" | "rustlebee" | "patchebee" | "rivetqueen"
        | "mayquip" | "hatchrush" | "mothosaic" | "tesslarv" | "flossail"
        | "parafloss" | "vanechick" | "silohawk" | "crowscare" | "pipcorn"
        | "hushbat" | "deepulse" | "noctector" | "bankwing" | "rimefoil"
        | "skimnymph" | "rondive" | "midgebit" | "skeeterex" | "gloamowl"
        | "squallfin" | "whitewhirl" | "mosquitan" | "inverveil" | "sparkveil"
        | "aurorill" | "polarisma" => Gait::Wing,
        "hushiss" | "castanake" | "rillbow" | "torrout" | "siphlet"
        | "obelurk" | "pinglet" | "paddarray" | "mudnip" | "bankmaw"
        | "loobit" | "yodeloon" | "reverloon" | "leechimp" | "leechurge"
        | "clinklaw" | "trapnack" | "jiglet" | "trollure" | "crappeller"
        | "pikeling" | "pikeman" | "musketunge" | "keypout" | "latchusk"
        | "tugget" | "lakernaut" | "cinderfin" | "brinebraze" | "scutlet"
        | "barbelisk" | "wreckquiem" | "lutebrisk" | "knotlet" | "lasserp"
        | "knotitan" | "snugslug" | "mantlsnail" | "cloisterra" | "wrigglet"
        | "pupump" => Gait::Swim,
        "pinit" | "crispip" | "driptip" | "sinknook" | "trilume"
        | "panoplite" | "tussnip" | "podlet" | "pothollow" | "oatlet"
        | "flourgeist" | "berryboo" | "totlit" | "curdlet" | "squeakurd"
        | "chislet" | "jotlet" | "memofold" | "kensigard" | "riceling"
        | "burrbud" | "agatot" | "bandrake" | "mitwist" | "mispair"
        | "loomlet" | "cartick" | "haulgeist" | "pucklet" | "fencicle" => Gait::Bounce,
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
        let base = mix(original, [217, 219, 255], 80u16.saturating_sub(light) * 2 / 3);
        ramp[0] = mix(base, outline, 79);
        ramp[1] = base;
        ramp[2] = mix(base, [255, 255, 238], 98);
    }
    colors
}

fn shaded(pose: &Pose, i: usize, colors: &[Color; 8]) -> Rgba<u8> {
    let ink = pose[i];
    // All original regional frames have an empty one-pixel margin.
    let top = if i >= 16 { pose[i - 16] } else { 0 };
    let bottom = if i < 240 { pose[i + 16] } else { 0 };
    let left = if i % 16 != 0 { pose[i - 1] } else { 0 };
    let right = if i % 16 != 15 { pose[i + 1] } else { 0 };
    let index = match ink {
        0 if ![top, left, right, bottom].iter().any(|&v| v == 1 || v == 2) => {
            return Rgba([0; 4]);
        }
        0 | 3 => 1,
        _ => {
            let highlight = (top != ink && (left != ink || bottom == ink))
                || (left == 0 && bottom == ink);
            let shadow = bottom != ink || (right != ink && top == ink);
            let value = if highlight { 2 } else if shadow { 0 } else { 1 };
            2 + 3 * usize::from(ink - 1) + value
        }
    };
    let [r, g, b] = colors[index];
    Rgba([r, g, b, 255])
}

/// Use the clearer of the two steps and one shared crop for both poses.
/// A wide tail in profile shouldn't shrink the face in the party list.
pub(super) fn menu_pair(sheet: &RgbaImage) -> RgbaImage {
    let front = |y| imageops::crop_imm(sheet, 0, y, 16, 16).to_image();
    let rest = front(0);
    let mut step = front(48);
    let other = front(96);
    let changed = |pose: &RgbaImage| {
        rest.pixels().zip(pose.pixels()).filter(|(a, b)| a != b).count()
    };
    if changed(&other) > changed(&step) {
        step = other;
    }
    let mut left = 15;
    let mut top = 15;
    let mut right = 0;
    let mut bottom = 0;
    for (x, y, pixel) in rest.enumerate_pixels().chain(step.enumerate_pixels()) {
        if pixel[3] != 0 {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x);
            bottom = bottom.max(y);
        }
    }
    let width = right + 1 - left;
    let height = bottom + 1 - top;
    let span = width.max(height);
    let w = ((16 * width + span / 2) / span).max(1);
    let h = ((16 * height + span / 2) / span).max(1);
    let mut pair = RgbaImage::new(16, 32);
    for (offset, pose) in [(0, rest), (16, step)] {
        for y in 0..h {
            for x in 0..w {
                let sx = left + (2 * x + 1) * width / (2 * w);
                let sy = top + (2 * y + 1) * height / (2 * h);
                let pixel = *pose.get_pixel(sx, sy);
                pair.put_pixel((16 - w) / 2 + x, offset + (16 - h) / 2 + y, pixel);
            }
        }
    }
    pair
}

/// The first six poses retain native ordering. The third row of three is
/// the other footfall. Right-facing art is mirrored only at upload time.
pub(super) fn sheet(
    token: &str,
    source: &RgbaImage,
    palette: Palette,
    regional: bool,
) -> RgbaImage {
    let mut poses: [Pose; FRAME_COUNT] = std::array::from_fn(|frame| {
        std::array::from_fn(|i| {
            let pixel = source.get_pixel(i as u32 % 16, (16 * frame + i / 16) as u32);
            3 - pixel[0] / 85
        })
    });
    if regional {
        fit(&mut poses);
    }
    let colors = inks(palette);
    let gait = gait(token);
    let mut output = RgbaImage::new(16, 9 * 16);
    for frame in 0..9 {
        let index = if frame < 6 { frame } else { frame - 3 };
        let pose = if frame >= 6 || (regional && frame >= 3) {
            contact(&poses[index], gait, index % 3 == 2, frame >= 6)
        } else {
            poses[index]
        };
        for (i, &ink) in pose.iter().enumerate() {
            let pixel = if regional {
                shaded(&pose, i, &colors)
            } else {
                let [r, g, b] = palette[usize::from(ink)];
                Rgba([r, g, b, if ink == 0 { 0 } else { 255 }])
            };
            output.put_pixel(i as u32 % 16, (frame * 16 + i / 16) as u32, pixel);
        }
    }
    output
}
