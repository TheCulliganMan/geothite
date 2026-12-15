//! The mill's two clues occupy one blocked square apiece. In particular
//! the snow just east stays clear for Finn and Oatlet.
use super::{Model, Paint, Site};

pub(super) const ATLAS: &str = "mn_winter_grand_rapids";
const TIMBER: Paint = [0.24, 0.086, 0.035];
const OAK: Paint = [0.56, 0.25, 0.073];
const BRASS: Paint = [0.93, 0.53, 0.088];
const IRON: Paint = [0.041, 0.063, 0.114];
const ROPE: Paint = [0.84, 0.53, 0.22];
const FLOUR: Paint = [1., 0.94, 0.75];
const SNOW: Paint = [0.80, 0.93, 1.];

pub(super) fn build(model: &mut Model, site: Site) {
    match (site.id, site.q, site.x, site.z) {
        (0x91, 0, 4, 10) => bell(model),
        (0x92, 0, 42, 10) => sack(model),
        _ => {}
    }
}

fn bell(m: &mut Model) {
    for x in [2., 14.] {
        m.block([x, 8.8, 7.], [1.9, 17.6, 2.3], TIMBER);
        m.block([x, 1., 7.], [3., 2., 10.], IRON);
        for z in [3.1, 10.9] {
            m.rod([x, 1.6, z], [x, 7.2, 7.], 0.68, OAK);
        }
        m.rod([x, 2., 7.], [x, 2.4, 7.], 1.41, BRASS);
        m.rod([x, 16., 8.], [x, 16., 8.9], 0.39, BRASS);
    }
    m.block([8., 16., 7.], [15.6, 2., 3.], OAK);
    m.block([8., 17.6, 7.], [15.7, 1.2, 3.2], SNOW);
    m.block([8., 14.6, 7.], [1.58, 2.2, 1.58], IRON);
    m.taper([8., 12.9, 7.], 2.46, 1.18, 1.22, 12, BRASS);
    m.taper([8., 9.4, 7.], 3.15, 2.46, 3.5, 12, [0.84, 0.34, 0.046]);
    m.taper([8., 8.1, 7.], 4.14, 3.15, 1.3, 12, BRASS);
    m.taper([8., 7.5, 7.], 4.19, 4.19, 0.6, 12, [1., 0.82, 0.29]);
    m.taper([8., 6.38, 7.], 0.85, 0.96, 1.38, 8, IRON);
    m.rod([8., 6.42, 7.], [8.38, 3.42, 11.1], 0.32, ROPE);
    m.rod([8.38, 3.42, 11.1], [8.55, 2.58, 12.1], 0.67, FLOUR);
}

fn sack(m: &mut Model) {
    let canvas = [0.86, 0.67, 0.35];
    let stripe = [0.57, 0.042, 0.054];
    for (base, bottom, top, height, tint) in [
        (0., 4.16, 5.07, 1.7, ROPE),
        (1.7, 5.07, 5.04, 0.63, stripe),
        (2.33, 5.04, 4.64, 4.37, canvas),
        (6.7, 4.64, 4.44, 0.65, stripe),
        (7.35, 4.44, 1.46, 2.58, canvas),
        (9.93, 1.75, 1.75, 0.9, TIMBER),
        (10.83, 1.42, 2.9, 1.72, canvas),
        (12.55, 2.9, 2.3, 0.31, FLOUR),
    ] {
        m.taper([7., base, 7.], bottom, top, height, 12, tint);
    }
    for z in [6.1, 7.9] {
        m.rod([8.34, 10.4, 7.], [11.4, 9.3, z], 0.29, OAK);
    }
    // A torn seam leads to the dusting beneath the tiny tracks.
    m.rod([9.5, 4.7, 11.3], [10.4, 3.7, 10.82], 0.44, TIMBER);
    m.rod([10.25, 3.78, 11.02], [11.71, 0.63, 12.3], 0.32, FLOUR);
    m.taper([12., 0., 12.3], 3.16, 1.03, 1.02, 10, FLOUR);
    for (x, z) in [(8.5, 13.4), (6.1, 14.7), (3.7, 13.7), (1.53, 14.42)] {
        m.taper([x, 0., z], 0.56, 0.48, 0.15, 8, FLOUR);
        for dz in [-0.3, 0.3] {
            m.taper([x - 0.71, 0., z + dz], 0.2, 0.19, 0.13, 8, FLOUR);
        }
    }
}
