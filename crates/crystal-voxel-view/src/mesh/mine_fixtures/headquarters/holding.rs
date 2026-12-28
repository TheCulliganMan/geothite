//! Cargo and holding equipment. Keep the walkable half of the relay switch clear.

use super::{CYAN, GOLD, PAPER};
use crate::mesh::mine_fixtures::{AMBER, COPPER, IRON, Machine, RED, RIM, STEEL};

pub(super) fn crate_stack(m: &mut Machine<'_>, sealed: bool) {
    // Original ICE cargo room art is amber freight with dark blue
    // structural framing and bright label, not pale unfinished lumber.
    let wood = if sealed {[0.57,0.29,0.12]} else {[0.61,0.34,0.16]};
    let trim = [0.18,0.28,0.37];
    let rib = [0.43,0.55,0.62];
    let height = if sealed { 15. } else { 10. };
    m.plate([0., height / 2., 0.], [30., height, 30.], wood);
    for x in [-14., 14.] {
        m.plate([x, height / 2., 0.], [3., height, 31.], trim);
    }
    for z in [-14., 14.] {
        m.plate([0., height, z], [31., 2., 3.], trim);
    }
    // Welded blue-gray base/crown and inset amber slats on both real
    // visible faces. Every piece remains inside the original 32px lot
    // and the previous crate height/support envelope.
    for z in [-15.35,15.35] {
        m.plate([0.,1.15,z],[29.5,1.7,0.7],trim);
        m.plate([0.,height-1.15,z],[29.5,1.7,0.7],trim);
        for x in [-10.,0.,10.] {
            m.plate([x,height/2.,z],[0.45,height-3.2,0.18],[0.28,0.17,0.11]);
        }
        for x in [-12.7,12.7] {
            for y in [1.15,height-1.15] {
                m.plate([x,y,z.signum()*15.82],[1.0,1.0,0.25],rib);
            }
        }
        if !sealed {
            m.plate([0.,height*0.53,z.signum()*15.6],[8.,4.,0.32],trim);
            m.plate([0.,height*0.53,z.signum()*15.81],[6.,2.8,0.22],PAPER);
            for x in [-1.5,0.,1.5] {
                m.plate([x,height*0.53,z.signum()*15.95],[0.35,1.8,0.10],IRON);
            }
        }
    }
    if sealed {
        for x in [-9., 9.] {
            m.plate([x, height + 0.65, 0.], [4., 1.5, 32.], RED);
            m.plate([x, height / 2., 15.5], [4., height, 1.], RED);
            for z in [-10., -4., 2., 8.] {
                m.pipe(
                    [x - 1.5, height + 1.5, z],
                    [x + 1.5, height + 1.5, z + 2.],
                    1.5,
                    GOLD,
                );
            }
        }
        m.plate([0., height + 0.4, 4.], [9., 0.8, 7.], PAPER);
        for z in [3., 5.] {
            m.plate([0., height + 1., z], [6., 0.4, 1.], IRON);
        }
    } else {
        for side in [-1., 1.] {
            m.pipe(
                [-12., height + 0.5, side * 12.],
                [12., height + 0.5, -side * 12.],
                2.,
                trim,
            );
        }
    }
}

pub(super) fn confiscated_gear(m: &mut Machine<'_>) {
    // An open bin of handsets with a single bright incoming call.
    m.plate([0., 10., -5.], [61., 2., 18.], IRON);
    for x in [-29., 29.] {
        m.plate([x, 12., -5.], [2., 6., 18.], COPPER);
    }
    m.plate([0., 13., -14.], [60., 8., 2.], COPPER);
    for x in [-22., -11., 0., 11., 22.] {
        m.plate([x, 12., -5.], [9., 2., 14.], STEEL);
        let screen = if x == -11. { CYAN } else { RIM };
        m.plate([x, 13.25, -7.], [7., 0.5, 7.], screen);
        for button in [-2., 2.] {
            m.plate([x + button, 13.25, -1.], [2., 0.5, 1.5], PAPER);
        }
    }
    for x in [-18., -4.] {
        m.pipe([x, 14., -7.], [x, 17., -9.], 1.5, AMBER);
    }
    m.plate([15., 9.7, 9.], [24., 1.4, 9.], COPPER);
    for x in [8., 17.] {
        m.plate([x, 10.6, 9.], [7., 0.4, 6.], PAPER);
    }
}

pub(super) fn call_box(m: &mut Machine<'_>) {
    m.plate([0., 4.5, 0.], [32., 9., 32.], STEEL);
    m.plate([0., 14., -7.], [31., 10., 17.], IRON);
    m.plate([0., 19.5, -7.], [31., 1., 17.], RED);
    for x in [-10., 0., 10.] {
        m.plate([x, 14., 2.], [8., 6., 1.], RIM);
        m.plate([x, 14., 3.], [6., 4., 1.], RED);
        m.pipe([x - 3., 13., 4.], [x + 3., 15., 4.], 2.5, IRON);
    }
    m.pipe([4., 10., 10.], [12., 10., 10.], 2.5, RED);
    for x in [4., 12.] {
        m.plate([x, 10.5, 9.], [3., 3., 5.], RED);
    }
}

pub(super) fn control(m: &mut Machine<'_>, relay: bool) {
    // The grip is stationary. The event script owns the actual power state.
    let z = if relay { -8. } else { 0. };
    let depth = if relay { 16. } else { 32. };
    m.plate([0., 6., z], [31., 12., depth], IRON);
    m.plate([0., 12.5, z], [31., 1., depth], AMBER);
    m.plate([0., 13.5, z], [20., 1., 14.], STEEL);
    for x in [-6., 6.] {
        m.pipe([x, 14., z - 4.], [x, 21., z + 1.], 3., RIM);
    }
    m.pipe([-10., 21., z + 1.], [10., 21., z + 1.], 4., RED);
    for x in [-11., -6., 6., 11.] {
        m.plate([x, 7., z + depth / 2. - 0.25], [3., 4., 0.5], AMBER);
    }
}
