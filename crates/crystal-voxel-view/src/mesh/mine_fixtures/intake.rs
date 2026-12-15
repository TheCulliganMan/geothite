//! Boundary Waters pump house. The switch faces look south onto the service
//! walk. Live metatiles drive the physical controls, including after Continue.

use std::f32::consts::FRAC_PI_4;

use bevy::math::{Quat, Vec3};

use super::{AMBER, COPPER, ENAMEL, IRON, Machine, Paint, RED, RIM, STEEL};

const TURQUOISE: Paint = [0.025, 0.82, 0.78];
const IVORY: Paint = [1., 0.96, 0.8];
const BLUE: Paint = [0.04, 0.42, 0.9];

#[derive(Clone, Copy)]
enum Station {
    Drive,
    Sump,
    Bypass,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    RightOnly,
    Both,
    Complete,
}

impl Station {
    fn color(self) -> Paint {
        match self {
            Self::Drive => RED,
            Self::Sump => AMBER,
            Self::Bypass => TURQUOISE,
        }
    }

    fn numeral(self) -> [u8; 5] {
        match self {
            Self::Drive => [0b010, 0b110, 0b010, 0b010, 0b111],
            Self::Sump => [0b111, 0b001, 0b111, 0b100, 0b111],
            Self::Bypass => [0b111, 0b001, 0b111, 0b001, 0b111],
        }
    }
}

// Coordinates are the NW corner of a complete 32px drawing, in player steps.
// Older sheets used the same cabinet for all three initial states.
pub(super) fn draw(m: &mut Machine<'_>, position: [i32; 2], block: u16) {
    match (position, block) {
        ([16, 10], 0x16 | 0x4d | 0x44) => station(m, Station::Drive, block),
        ([20, 18], 0x16 | 0x4e | 0x44) => station(m, Station::Sump, block),
        ([12, 10], 0x16 | 0x4f | 0x45) => station(m, Station::Bypass, block),
        ([4, 4 | 12], 0x12) => pump(m, -1.),
        ([6, 4 | 12], 0x13) => pump(m, 1.),
        // The return path enters the chamber from the west.
        ([20, 8], 0x19) => m.shutter(false),
        ([22, 8], 0x42) => hatch(m),
        ([22, 10], 0x46) => rupture(m),
        ([20..=26, 4 | 10] | [20..=28, 16], 0x02 | 0x4b | 0x4c) => {
            header(m, position);
        }
        ([20 | 26, 6] | [26, 8], 0x02 | 0x4b | 0x4c) => riser(m),
        _ => {}
    }
}

// The west half is Iver's climb from (10, 17) to (10, 15). Keep the treads
// flush with the same walkable floor and bend the handrail toward the drain.
pub(super) fn rescue_steps(m: &mut Machine<'_>) {
    m.plate([0., 0.08, 0.], [31.7, 0.16, 31.7], IRON);
    for step in 0..5 {
        let z = -12. + 6. * step as f32;
        let shade = 1. - step as f32 * 0.1;
        m.plate([-1., 0.21, z], [27., 0.2, 5.4], STEEL.map(|c| c * shade));
        for dz in [-1.5, 0.] {
            m.plate([-1., 0.34, z + dz], [25., 0.1, 0.7], IRON);
        }
        m.plate(
            [-1., 0.39, z + 2.],
            [27., 0.22, 0.8],
            RIM.map(|c| c * shade),
        );
        m.plate([-15., 0.3, z], [1.4, 0.36, 4.], AMBER);
    }
    for z in [-12., 12.] {
        m.plate([13., 0.58, z], [4., 0.92, 4.], STEEL);
        m.pipe([13., 1., z], [13., 5.4, z], 1.6, RIM);
        m.pipe([13., 1., z], [13., 2.5, z], 2.3, ENAMEL);
    }
    m.pipe([13., 5.4, -12.6], [13., 5.4, 12.6], 1.8, ENAMEL);
    // The line itself follows the crew's hands. Leave the cleat and steel
    // eye here when the crew takes the rope away.
    let ring = |i| {
        let (sin, cos) = (i as f32 * FRAC_PI_4).sin_cos();
        [-1., 1. + 2. * sin, 10. + 2. * cos]
    };
    for i in 0..4 {
        m.pipe(ring(i), ring(i + 1), 0.9, RIM);
    }
    m.plate([-1., 0.64, 10.], [3., 0.76, 6.], COPPER);
    for z in [-12., 12.] {
        m.plate([13., 6.1, z], [2.6, 1.1, 2.6], AMBER);
    }
}

fn station(m: &mut Machine<'_>, kind: Station, block: u16) {
    let panel = match block {
        0x16 => Panel::RightOnly,
        0x44 | 0x45 => Panel::Complete,
        _ => Panel::Both,
    };
    let done = panel == Panel::Complete;
    m.plate([0., 2., 0.], [32., 4., 31.5], IRON);
    m.plate([0., 4., 0.], [31., 1., 31.], STEEL);
    m.plate([0., 6., 4.], [29., 7., 6.], IRON);
    m.plate([0., 2.8, 15.5], [28., 1.4, 1.], kind.color());
    for x in [-13., 13.] {
        m.plate([x, 5., -4.], [3., 2., 19.], kind.color());
    }
    match kind {
        Station::Drive => drive(m, done),
        Station::Sump => sump(m, done),
        Station::Bypass => bypass(m, done),
    }
    switchboard(m, kind, panel);
}

// Tilt the enamel face toward the approach so the same number can be read
// at a low camera angle and from overhead. Each usable square has a chevron.
fn switchboard(m: &mut Machine<'_>, kind: Station, panel: Panel) {
    let first = m.out.positions.len();
    m.plate([0.; 3], [30., 1.8, 10.], IRON);
    for (row, bits) in kind.numeral().into_iter().enumerate() {
        for column in 0..3 {
            if bits & (4 >> column) != 0 {
                let x = (column as f32 - 1.) * 1.65;
                let z = (row as f32 - 2.) * 1.65;
                m.plate([x, 1., z], [1.65, 0.4, 1.65], IVORY);
            }
        }
    }
    for x in [-9., 9.] {
        if panel == Panel::Complete {
            m.pipe([x - 3., 1., 0.], [x - 1., 1., 2.], 1.65, TURQUOISE);
            m.pipe([x - 1., 1., 2.], [x + 3., 1., -2.], 1.65, TURQUOISE);
        } else if x > 0. || panel == Panel::Both {
            for dx in [-3.6, 3.6] {
                m.pipe([x + dx, 1., 2.], [x, 1., -2.], 2.4, kind.color());
            }
        }
    }
    let tilt = Quat::from_rotation_x(0.66);
    let offset = Vec3::new(0., 8., 10.2) * m.scale;
    for (position, normal) in m.out.positions[first..]
        .iter_mut()
        .zip(&mut m.out.normals[first..])
    {
        let local = Vec3::from_array(*position) - m.center;
        *position = (m.center + offset + tilt * local).to_array();
        *normal = (tilt * Vec3::from_array(*normal)).to_array();
    }
}

fn drive(m: &mut Machine<'_>, stopped: bool) {
    // Finned electric motor with a red cutout handle. The handle lies down
    // across the jacket when the drive is isolated.
    let paint = if stopped { STEEL } else { RED };
    m.pipe([-15., 12., -5.], [15., 12., -5.], 8., RIM);
    m.pipe([-11., 12., -5.], [11., 12., -5.], 15., paint);
    for side in [-1., 1.] {
        let x = 10.5 * side;
        m.plate([x, 8., -5.], [5., 8., 15.], STEEL);
        m.pipe([x - 1.5, 12., -5.], [x + 1.5, 12., -5.], 17., IRON);
        for rib in [3., 6.] {
            let x = rib * side;
            m.pipe([x - 0.7, 12., -5.], [x + 0.7, 12., -5.], 17., paint);
        }
    }
    let (y, z) = if stopped { (20., -8.) } else { (24., 1.) };
    for x in [-5., 5.] {
        m.pipe([x, 15., 1.], [x, y, z], 2., RIM);
    }
    m.pipe([-8., y, z], [8., y, z], 4.5, paint);
    m.pipe([-2., y, z], [2., y, z], 4.8, IVORY);
}

fn sump(m: &mut Machine<'_>, closed: bool) {
    m.pipe([-15., 9., -5.], [15., 9., -5.], 9., COPPER);
    for x in [-11., 11.] {
        m.pipe([x - 1., 9., -5.], [x + 1., 9., -5.], 13., STEEL);
    }
    // Lower the spindle and rotate the four spokes as the valve seats.
    let (y, paint) = if closed { (15., STEEL) } else { (20., AMBER) };
    let rim = |i| {
        let (s, c) = (i as f32 * FRAC_PI_4).sin_cos();
        [9. * s, y - 3. * c, -4. + 8.5 * c]
    };
    m.pipe([0., 8., -5.], [0., y, -4.], 6., RIM);
    for i in 0..8 {
        m.pipe(rim(i), rim(i + 1), 3.2, paint);
        if (i % 2 == 1) == closed {
            m.pipe([0., y, -4.], rim(i), 2.2, paint);
        }
    }
    m.pipe([0., y, -4.], [0., y + 2., -4.], 5., IRON);
}

fn bypass(m: &mut Machine<'_>, open: bool) {
    // A twin-post sluice. Raising the slide uncovers the clean blue throat.
    m.plate(
        [0., 11., -9.],
        [20., 13., 5.],
        if open { BLUE } else { IRON },
    );
    for x in [-11., 11.] {
        m.plate([x, 13., -3.], [5., 18., 10.], ENAMEL);
        m.plate([x, 13., 2.], [2., 17., 1.], RIM);
        m.plate([x, 22., -3.], [6., 2., 11.], STEEL);
    }
    m.plate([0., 20., -4.], [20., 3., 6.], STEEL);
    let y = if open { 19. } else { 11. };
    m.plate([0., y, -2.], [17., 12., 6.], ENAMEL);
    for h in [-4., 0., 4.] {
        m.plate([0., y + h, 1.], [17., 1.8, 2.], TURQUOISE);
    }
    m.plate([0., y, 2.], [3., 11., 2.], RIM);
}

// Matching halves make one horizontal compressor, with its couplers at
// the block seam. The inlet drums have no handles or panel markings.
fn pump(m: &mut Machine<'_>, side: f32) {
    m.plate([0., 2., 0.], [32., 4., 31.], IRON);
    m.plate([0., 6., 0.], [17., 6., 23.], STEEL);
    m.pipe([-16., 13., -1.], [16., 13., -1.], 10., COPPER);
    m.pipe([-11., 13., -1.], [11., 13., -1.], 19., ENAMEL);
    for x in [-10., 10.] {
        m.pipe([x - 1., 13., -1.], [x + 1., 13., -1.], 21., IRON);
    }
    for x in [-5., 0., 5.] {
        m.pipe([x, 7., 11.], [x, 19., 7.], 2.6, STEEL);
    }
    let x = side * 13.;
    m.pipe([x - 1., 13., -1.], [x + 1., 13., -1.], 13., RIM);
}

fn hatch(m: &mut Machine<'_>) {
    m.plate([0., 3., 0.], [32., 6., 32.], IRON);
    m.pipe([0., 6., 0.], [0., 9., 0.], 29., COPPER);
    m.pipe([0., 9., 0.], [0., 10., 0.], 21., STEEL);
    for x in [-8., -4., 0., 4., 8.] {
        m.plate([x, 10., 0.], [2., 1., 14.], IRON);
    }
}

fn rupture(m: &mut Machine<'_>) {
    // The landing on the SE quadrant belongs to the stranded wolf.
    m.plate([0., 2., -8.], [32., 4., 16.], STEEL);
    m.plate([-8., 2., 8.], [16., 4., 16.], STEEL);
    m.pipe([-16., 8., -8.], [16., 8., -8.], 7., COPPER);
    m.pipe([-8., 8., -8.], [-8., 8., 13.], 10., COPPER);
    m.pipe([-8., 8., 11.], [-8., 8., 14.], 13., RIM);
    m.pipe([-8., 8., 14.], [-8., 8., 15.], 8., IRON);
}

fn header(m: &mut Machine<'_>, [x, z]: [i32; 2]) {
    // A low sill keeps the rescue and the water visible across the flume.
    let h = if z == 4 { 18. } else { 7. };
    m.plate([0., h * 0.5, 0.], [32., h, 32.], IRON);
    m.plate([0., h, 0.], [32., 1., 29.], STEEL);
    for (offset, paint) in [(-8., COPPER), (8., ENAMEL)] {
        m.pipe([-16., h + 2., offset], [16., h + 2., offset], 5., paint);
        let clamp = if x % 4 == 0 { -8. } else { 8. };
        m.pipe(
            [clamp - 1., h + 2., offset],
            [clamp + 1., h + 2., offset],
            7.,
            RIM,
        );
    }
}

fn riser(m: &mut Machine<'_>) {
    m.plate([0., 4., 0.], [32., 8., 32.], IRON);
    for (x, paint) in [(-8., COPPER), (8., ENAMEL)] {
        m.pipe([x, 9., -16.], [x, 9., 16.], 8., paint);
        for z in [-11., 11.] {
            m.pipe([x, 9., z - 1.], [x, 9., z + 1.], 10., STEEL);
        }
    }
}
