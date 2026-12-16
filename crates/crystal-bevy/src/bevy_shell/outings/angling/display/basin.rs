//! The surface and the underwater cutaway use the same horizontal casting
//! scale. The lure, fish and strike ring are at simulation coordinates.
use super::super::super::super::northstar_lcd::Ink;
use super::super::super::canvas::{mix, wave};
use super::super::water::SURFACE;
use super::{
    Canvas, GOLD, Habitat, Line, MINT, NAVY, NIGHT, PAPER, RED, SKY, Stage, Tackle, Visit, WHITE,
};

struct Palette {
    glass: Ink,
    bottom: Ink,
    foam: Ink,
    kelp: Ink,
    trim: Ink,
}

impl Palette {
    fn new(habitat: Habitat, dark: bool) -> Self {
        let (glass, bottom, foam, kelp, trim) = match habitat {
            Habitat::Lake => (
                [42, 164, 184],
                [14, 40, 90],
                [172, 252, 237],
                [27, 92, 101],
                [108, 204, 130],
            ),
            Habitat::River => (
                [86, 179, 167],
                [22, 66, 89],
                [230, 249, 199],
                [52, 96, 73],
                [179, 206, 115],
            ),
            Habitat::Ice => (
                [90, 189, 228],
                [29, 41, 104],
                [218, 250, 255],
                [57, 91, 152],
                [138, 183, 255],
            ),
            Habitat::Reeds => (
                [96, 180, 122],
                [27, 69, 85],
                [248, 227, 136],
                [27, 92, 80],
                [182, 217, 99],
            ),
            Habitat::Superior => (
                [56, 133, 204],
                [30, 29, 79],
                [144, 221, 247],
                [62, 63, 124],
                [201, 119, 106],
            ),
            Habitat::Cavern => (
                [57, 74, 153],
                [24, 17, 61],
                [131, 237, 255],
                [74, 57, 130],
                [193, 111, 164],
            ),
        };
        let shade = |color| if dark { mix(color, NIGHT, 2, 5) } else { color };
        Self {
            glass: shade(glass),
            bottom: shade(bottom),
            foam,
            kelp: shade(kelp),
            trim,
        }
    }
}

mod current;
mod ice;
mod rig;
mod schools;
#[cfg(test)]
pub(in crate::bevy_shell::outings::angling) use schools::comparison;
mod skyline;

const BED: i32 = 102;

impl Palette {
    fn depth(&self, y: i32) -> Ink {
        mix(self.glass, self.bottom, y - SURFACE, BED - SURFACE)
    }
}

pub(super) fn water(c: &mut Canvas, v: &Visit, line: &Line, t: i32) {
    if c.0.pixels.is_empty() {
        return;
    }
    // The visit clock drives only scenery. The parent holds it on pause.
    // Movement that affects a catch is always at the active simulation step.
    let air = if v.reduced {
        0
    } else if line.paused {
        t
    } else {
        v.time()
    };
    let water = if v.reduced { 0 } else { line.total };
    let p = Palette::new(line.water, v.sky.night());
    current::depths(c, line, &p, air);
    skyline::paint(c, v, line, &p, air);
    if line.water == Habitat::Ice {
        ice::shelf(c, line, &p, air, water);
    } else {
        current::surface(c, line, &p, air);
        skyline::dock(c);
    }
    let hooked = schools::draw(c, v, line, &p, water);
    rig::draw(c, v, line, &p, water, hooked.as_ref());
}

pub(super) fn lure(c: &mut Canvas, x: i32, y: i32, kind: Tackle, size: i32) {
    rig::lure(c, x, y, kind, size);
}

pub(super) fn hut(c: &mut Canvas, x: i32, y: i32, t: i32) {
    ice::hut(c, x, y, t);
}

// A short broken ellipse around the waterline. Use an integer profile so
// consecutive radii grow from their own center and never jitter vertically.
fn ripple(c: &mut Canvas, x: i32, r: i32, ink: Ink) {
    for dx in -r..=r {
        let dy = (r * r - dx * dx).isqrt() / 6;
        if dx.abs() > r / 3 || dx > 0 && dx < r / 6 {
            c.dot(x + dx, SURFACE + dy + 1, ink);
        }
        if dx.abs() > r * 2 / 3 {
            c.dot(x + dx, SURFACE - dy, ink);
        }
    }
}

fn bubble(c: &mut Canvas, p: &Palette, x: i32, y: i32, large: bool) {
    if !(SURFACE + 5..=BED - 1).contains(&y) {
        return;
    }
    let color = mix(p.depth(y), p.foam, 2, 5);
    if large {
        c.dot(x - 1, y, color);
        c.dot(x, y + 1, color);
        c.dot(x + 1, y, color);
        c.dot(x, y - 1, p.foam);
    } else {
        c.dot(x, y, color);
    }
}
