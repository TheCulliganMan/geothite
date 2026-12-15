//! The service ladder where Finn climbs out and walks north to the player.

use super::{AMBER, IRON, Machine, RIM, STEEL};

pub(super) fn draw(hatch: &mut Machine<'_>) {
    // Preserve the continuous walking surface. The inset bed, ladder stiles
    // and treads all stay below one source pixel in the central lane.
    hatch.plate([0., 0.1, 0.], [15.8, 0.2, 15.8], IRON);
    hatch.plate([0., 0.21, 0.], [11., 0.08, 12.], [0.007, 0.012, 0.02]);
    for sign in [-1., 1.] {
        hatch.plate([0., 0.38, sign * 6.9], [11., 0.56, 1.8], STEEL);
        hatch.plate([0., 0.65, sign * 7.4], [11., 0.22, 0.5], RIM);
        // The lower end narrows and recedes into shadow under the south lip.
        hatch.pipe(
            [sign * 4.6, 0.66, -6.],
            [sign * 3.1, 0.46, 4.2],
            0.55,
            STEEL,
        );
        let x = sign * 6.6;
        hatch.plate([x, 0.43, 0.], [2.2, 0.7, 15.5], STEEL);
        for z in [-5., 2.] {
            hatch.plate([x, 0.88, z], [2., 0.5, 2.], IRON);
            hatch.pipe([x, 1., z], [x, 3.7, z], 1.3, AMBER);
        }
        hatch.pipe([x, 3.7, -5.6], [x, 3.7, 2.6], 1.35, AMBER);
        hatch.pipe([x, 3.7, -3.], [x, 3.7, 0.], 1.44, IRON);
    }
    for (z, half, height, light) in [
        (-4.6, 4.5, 0.69, 1.),
        (-1.4, 4., 0.61, 0.75),
        (1.3, 3.6, 0.54, 0.48),
        (3.5, 3.3, 0.47, 0.23),
    ] {
        hatch.plate(
            [0., height, z],
            [2. * half, 0.4, 1.1],
            RIM.map(|c| c * light),
        );
    }
    // Caged amber work light on the outer corner of the east rail.
    hatch.plate([6.6, 2.1, 5.7], [1.9, 2.7, 2.3], [1., 0.74, 0.18]);
    for y in [0.94, 3.5] {
        hatch.plate([6.6, y, 5.7], [2.6, 0.48, 3.], IRON);
    }
    for x in [5.6, 7.6] {
        hatch.plate([x, 2.2, 6.85], [0.32, 2.2, 0.32], STEEL);
    }
}
