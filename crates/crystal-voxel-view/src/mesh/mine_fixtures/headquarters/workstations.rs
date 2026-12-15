//! Workstations viewed from the south aisle. Each has a stamped
//! document on the left, directly over the square the player can examine.

use super::{CYAN, GOLD, PAPER, Room};
use crate::mesh::mine_fixtures::{AMBER, COPPER, IRON, Machine, Paint, RED, RIM, STEEL};

pub(super) fn draw(m: &mut Machine<'_>, room: Room) {
    let (body, trim) = room.paint();
    if !matches!(room, Room::Relay) {
        m.plate([0., 0.5, 0.], [64., 1., 32.], IRON);
    }
    if !matches!(room, Room::Transfer | Room::Relay) {
        worktop(m, body, trim);
    }
    match room {
        Room::Operations => terminals(m),
        Room::Maintenance => badge_press(m),
        Room::Records => shredder(m, body),
        Room::Transfer => cages(m, body),
        Room::Cargo => super::holding::confiscated_gear(m),
        Room::Relay => super::holding::call_box(m),
    }
    evidence(m);
}

fn worktop(m: &mut Machine<'_>, body: Paint, trim: Paint) {
    // Recess the toe kick. The worktop overhangs the cabinet fronts.
    m.plate([0., 1.5, 0.], [58., 1., 25.], STEEL);
    m.plate([0., 4.5, 0.], [61., 5., 26.], IRON);
    for x in [-22.5, -7.5, 7.5, 22.5] {
        m.plate([x, 4.5, 13.], [14., 4.5, 1.], body);
        m.plate([x, 5., 14.], [5., 0.9, 1.], RIM);
    }
    m.plate([0., 7.5, 0.], [63., 1., 30.], trim);
    m.plate([0., 8.5, 0.], [63., 1., 30.], body);
}

fn evidence(m: &mut Machine<'_>) {
    m.plate([-8., 9.25, 8.], [14., 0.5, 13.], IRON);
    m.plate([-8., 9.7, 8.], [12., 0.4, 12.], PAPER);
    for (x, z, width) in [(-8., 4., 9.), (-9., 6., 7.), (-10.5, 8., 4.)] {
        m.plate([x, 10., z], [width, 0.2, 0.8], STEEL);
    }
    m.pipe([-5.5, 9.9, 10.5], [-5.5, 10.4, 10.5], 5., RED);
}

fn terminals(m: &mut Machine<'_>) {
    // Two CRTs, one with a tabular readout and the other a stepped trace.
    let crt = [0.41, 0.58, 0.6];
    for x in [-17., 3.] {
        m.plate([x, 10., -6.], [13., 2., 10.], IRON);
        m.plate([x, 16., -8.], [15., 10., 10.], STEEL);
        m.plate([x, 16., -3.5], [18., 12., 5.], crt);
        m.plate([x, 16.5, -0.7], [15., 9., 0.8], IRON);
        m.plate([x, 16.5, -0.2], [13., 7.5, 0.4], [0.02, 0.37, 0.44]);
        m.plate([x + 6., 11., -0.7], [2., 1., 1.], CYAN);
        for offset in [-4., 0., 4.] {
            m.plate([x + offset, 21.15, -9.], [1.7, 0.3, 5.], IRON);
        }
    }
    for (y, width) in [(18.5, 10.), (16.5, 6.), (14.5, 8.)] {
        m.plate([-22. + width * 0.5, y, 0.2], [width, 1., 0.4], CYAN);
    }
    for (i, h) in [2., 4., 3., 6., 5.].into_iter().enumerate() {
        m.plate(
            [i as f32 * 2.5 - 2., 13.5 + h * 0.5, 0.2],
            [1.6, h, 0.4],
            CYAN,
        );
    }
    // Drive bays and the matching pair of compact keyboards.
    m.plate([22., 14., -6.], [14., 10., 15.], STEEL);
    for h in [11., 14., 17.] {
        m.plate([22., h, 2.], [12., 2., 1.], IRON);
        m.plate([26., h, 2.7], [2., 1., 0.5], AMBER);
    }
    for x in [-23., 8.] {
        m.plate([x, 9.5, 8.], [14., 1., 8.], IRON);
        for z in [6., 8., 10.] {
            m.plate([x, 10.4, z], [12., 0.8, 1.3], RIM);
        }
    }
    m.pipe([22., 9., 8.], [22., 10.5, 8.], 5., crt);
}

fn badge_press(m: &mut Machine<'_>) {
    // Steel dies suspended between two columns. A long red handgrip
    // projects over the right side of the bed.
    m.plate([10., 10., -1.], [22., 2., 21.], IRON);
    m.plate([10., 11.5, -1.], [19., 1., 18.], RIM);
    for x in [3., 17.] {
        m.pipe([x, 12., -4.], [x, 20., -4.], 3., RIM);
        m.pipe([x, 12., -4.], [x, 14., -4.], 5., COPPER);
    }
    m.plate([10., 20., -3.], [20., 3., 10.], AMBER);
    m.pipe([10., 16., 0.], [10., 23., 0.], 5., STEEL);
    m.pipe([10., 15., 0.], [10., 16.5, 0.], 8., IRON);
    m.pipe([10., 12., 0.], [10., 13.5, 0.], 8., COPPER);
    m.pipe([10., 13.5, 0.], [10., 14., 0.], 6., GOLD);
    m.pipe([19., 20., -4.], [27., 20., 6.], 1.9, RIM);
    m.pipe([27., 20., 5.], [27., 20., 12.], 3.5, RED);
    // Trays of brass blanks, with two finished striped cards at the front.
    m.plate([-16., 9.7, -7.], [25., 1.4, 11.], IRON);
    for (x, count) in [(-24., 3), (-16., 2), (-8., 4)] {
        for i in 0..count {
            let y = 10.4 + i as f32 * 1.4;
            m.pipe(
                [x, y, -7.],
                [x, y + 1.4, -7.],
                7.,
                if i % 2 == 0 { GOLD } else { AMBER },
            );
        }
    }
    for z in [5., 11.] {
        m.plate([-23., 9.5, z], [9., 1., 5.], GOLD);
        m.plate([-23., 10.2, z - 1.], [9., 0.4, 1.3], IRON);
    }
}

fn shredder(m: &mut Machine<'_>, body: Paint) {
    // Keep the files low with the agent to the north. The taller feed
    // and cutter sit at the far right of the workstation.
    for (x, z, layers) in [(-22., -3., 3), (-7., -7., 2)] {
        for i in 0..layers {
            let y = 9. + i as f32 * 2.;
            m.plate([x, y + 0.7, z], [12., 1.4, 10.], PAPER);
            m.plate([x, y + 1.7, z], [13., 0.6, 11.], GOLD);
            m.plate([x - 3., y + 1.7, z - 6.], [6., 0.6, 1.5], GOLD);
        }
    }
    m.plate([15., 13., -1.], [27., 8., 23.], STEEL);
    m.plate([15., 17.5, -1.], [28., 3., 24.], body);
    m.plate([15., 19.25, -3.], [22., 0.5, 5.], IRON);
    m.plate([15., 19.65, -3.], [17., 0.3, 2.], RIM);
    m.plate([15., 22., -3.], [14., 4.4, 0.8], PAPER);
    m.plate([14., 22., -2.5], [9., 0.8, 0.3], STEEL);
    m.pipe([25., 19., 6.], [25., 20., 6.], 3.5, RED);
    m.plate([15., 14., 11.], [22., 3., 1.5], IRON);
    for (i, len) in [4., 3., 5., 4., 2., 3., 5., 3.].into_iter().enumerate() {
        let x = 6. + i as f32 * 2.5;
        m.pipe([x, 15., 11.5], [x, 15. - len, 14.], 1.5, PAPER);
    }
}

fn cages(m: &mut Machine<'_>, body: Paint) {
    // Open sightlines through the paired cages, with a shared partition.
    m.plate([0., 1.5, -7.], [61., 1., 17.], body);
    for x in [-29., 0., 29.] {
        for z in [-14., 0.] {
            m.plate([x, 10., z], [3., 18., 3.], STEEL);
        }
        for z in [-10., -7., -4.] {
            m.plate([x, 10., z], [1., 16., 1.], RIM);
        }
        m.plate([x, 19., -7.], [3., 2., 17.], body);
    }
    for z in [-14., 0.] {
        for y in [3., 18.] {
            m.plate([0., y, z], [61., 2., 2.], IRON);
        }
        for i in 1..=5 {
            for side in [-1., 1.] {
                m.plate([side * i as f32 * 4.8, 10.5, z], [1.3, 13., 1.3], RIM);
            }
        }
        m.plate([0., 19.5, z], [60., 1., 2.], RED);
    }
    for x in [-14., 14.] {
        m.plate([x, 9., 1.5], [6., 6., 2.], IRON);
        m.plate([x, 10., 2.6], [4., 2., 0.6], RED);
        m.plate([x, 2.5, -6.], [17., 1., 9.], STEEL);
    }
    m.plate([-8., 5., 8.], [15., 8., 14.], body);
}
