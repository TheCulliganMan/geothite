//! Physical Fair exhibit wing furniture, anchored to exact blocked native
//! cells. The original activity lobby and staff passages stay unclaimed.
use super::*;
const WOOD: Paint = [0.52, 0.28, 0.12];
const OAK: Paint = [0.77, 0.48, 0.22];
const DARK: Paint = [0.20, 0.10, 0.06];
const STRAW: Paint = [0.82, 0.59, 0.19];
const RED: Paint = [0.53, 0.085, 0.07];
const BRASS: Paint = [0.79, 0.54, 0.16];
const CREAM: Paint = [0.90, 0.83, 0.62];
const STEEL: Paint = [0.40, 0.55, 0.60];
const METAL: Paint = [0.67, 0.75, 0.76];
const TEAL: Paint = [0.055, 0.30, 0.33];
const GLASS: Paint = [0.13, 0.46, 0.61];
const BUTTER: Paint = [0.96, 0.73, 0.24];

pub(super) fn fixture(k: &mut Kit<'_>, role: u8) -> bool {
    let style = plans()[k.plot.plan].style.as_str();
    if !matches!(style, "fairBarnWing" | "fairDairyWing") {
        return false;
    }
    if role == b'g' {
        k.top(0.018);
        return true;
    }
    if !matches!(role, b'1'..=b'7') {
        return false;
    }
    let dairy = style == "fairDairyWing";
    let y = k.plot.z % 2;
    let x = (k.plot.x + if dairy { 2 } else { 0 }) % 4;
    // The rear and front quarters of each exhibit are a distinct piece of one
    // display, not cloned 2D decals. All dimensions are 16px source-local.
    if dairy {
        dairy_case(k, role, x, y);
    } else {
        barn_case(k, role, x, y);
    }
    true
}
fn timber_table(k: &mut Kit<'_>, h: f32) {
    for x in [1.4, 12.4] {
        for z in [1.7, 12.0] {
            k.block([x, x + 2.1, 0., h, z, z + 2.1], DARK);
        }
    }
    k.block([0.6, 15.4, h - 1.4, h, 1., 15.], WOOD);
    k.block([0.5, 15.5, h, h + 0.5, 0.7, 15.3], OAK);
}
fn steel_cabinet(k: &mut Kit<'_>) {
    k.block([1., 15., 0., 0.8, 1., 15.], TEAL);
    k.block([1.3, 14.7, 0.8, 7.5, 1.5, 14.5], STEEL);
    k.block([0.5, 15.5, 7.5, 8.2, 0.8, 15.2], METAL);
    k.block([2., 14., 2.1, 6.7, 14.55, 15.0], TEAL);
    k.block([6., 10., 5.3, 5.9, 15.0, 15.4], METAL);
}
fn barn_case(k: &mut Kit<'_>, role: u8, x: usize, y: usize) {
    match role {
        b'1' => {
            // grooming trough with actual shallow hollow, brush/tool table
            timber_table(k, 5.9);
            if y == 0 && x < 2 {
                k.block([1.0, 15., 6.4, 7.2, 1.4, 14.5], DARK);
                for z in [1.4, 13.6] {
                    k.block([1., 15., 7.2, 9.3, z, z + 0.9], WOOD);
                }
                for x in [1., 14.1] {
                    k.block([x, x + 0.9, 7.2, 9.3, 2.3, 13.6], WOOD);
                }
                k.block([2.1, 13.9, 7.2, 7.8, 2.4, 13.5], STRAW);
            } else {
                k.block([2., 8.4, 6.4, 7.9, 2., 7.2], OAK);
                for j in 0..5 {
                    let q = 2.3 + j as f32 * 1.1;
                    k.block([q, q + 0.55, 7.9, 9., 2.4, 6.7], STRAW);
                }
                k.block([8.4, 13.8, 6.4, 7.3, 4.2, 5.9], DARK);
                k.block([2., 12., 6.4, 7.1, 10., 12.], CREAM);
            }
        }
        b'2' => {
            // real standing ribbons on wooden raised tiers
            timber_table(k, 6.);
            if y == 0 && x != 3 {
                k.block([0.9, 15.1, 6.5, 17.2, 1.4, 3.4], DARK);
                k.block([1.5, 14.5, 7.4, 16.7, 3.4, 3.9], RED);
                k.ring(
                    [8., 5.0],
                    &[
                        (3., 12., BRASS),
                        (2.9, 14.6, BRASS),
                        (2.4, 15.2, CREAM),
                        (0.1, 15.2, BRASS),
                    ],
                );
                for xx in [5.8, 8.6] {
                    k.block([xx, xx + 1.6, 8.1, 13.1, 3.8, 4.4], RED);
                }
            } else {
                k.block([1.4, 14.6, 6.5, 7.2, 3., 14.], RED);
                k.block([3., 13., 7.2, 8.1, 4., 13.], BRASS);
                k.block([5., 11., 8.1, 11., 6., 11.], OAK);
            }
        }
        b'3' => {
            // examination bench and assorted tools/bottles
            timber_table(k, 6.6);
            if y == 0 {
                k.block([1.1, 14.9, 7.1, 8.3, 2., 14.], CREAM);
                k.block([3., 13., 8.3, 9.3, 3., 7.], TEAL);
                k.block([3., 5., 9.3, 9.8, 4., 6.], CREAM);
            } else {
                for i in 0..3 {
                    let c = 3.5 + i as f32 * 4.;
                    k.ring(
                        [c, 5.],
                        &[
                            (1.2, 7.1, GLASS),
                            (1.2, 10. + i as f32, GLASS),
                            (0.7, 10.5 + i as f32, CREAM),
                            (0., 10.5 + i as f32, CREAM),
                        ],
                    );
                }
                k.block([3., 13., 7.1, 7.5, 10., 12.], METAL);
                k.block([8., 9., 7.5, 8.1, 8., 13.], BRASS);
            }
        }
        b'4' => {
            // layered bound hay bales, alternating orientations
            let base = if x == 0 { 0.8 } else { 2.0 };
            k.block([base, 15. - base, 0., 5.8, 1.4, 14.6], STRAW);
            if y == 0 {
                k.block([2.2, 13.8, 5.8, 10.3, 2.6, 13.4], STRAW);
            }
            for x in [4.6, 10.4] {
                k.block([x, x + 0.55, 0.2, 5.9, 1.21, 1.44], DARK);
                k.block([x, x + 0.55, 5.8, 6.0, 1.4, 14.6], DARK);
            }
            for i in 0..9 {
                let a = 2. + i as f32 * 1.4;
                k.block(
                    [
                        a,
                        a + 0.43,
                        1.8 + (i % 3) as f32,
                        2.1 + (i % 3) as f32,
                        1.2,
                        1.4,
                    ],
                    OAK,
                );
            }
        }
        b'5' => {
            // tall harness rack / grain-feed bin pair
            if y == 0 {
                timber_table(k, 4.7);
                for x in [1.2, 12.4] {
                    k.block([x, x + 1.7, 5.1, 16.6, 2.1, 3.6], WOOD);
                }
                k.block([1.2, 14.1, 15.2, 16.6, 1.8, 3.8], OAK);
                for x in [5., 10.8] {
                    k.block([x, x + 0.8, 7.2, 14.5, 4.0, 4.9], DARK);
                }
                k.block([5., 11.6, 7.0, 8.0, 4.0, 5.2], DARK);
                k.block([7.1, 9.4, 10.2, 11.8, 4.7, 5.3], BRASS);
            } else {
                k.block([1., 15., 0., 1.1, 1., 15.], DARK);
                k.block([2., 14., 1.1, 8.3, 2., 14.], WOOD);
                k.block([2.1, 13.9, 8.3, 8.7, 2., 14.], OAK);
                k.block([3., 13., 8.7, 9.1, 2.5, 13.5], STRAW);
                for x in [4., 11.] {
                    k.block([x, x + 0.6, 1.1, 8.3, 14., 14.5], DARK);
                }
            }
        }
        b'6' => {
            // timber display board, miniature artifact shelf
            timber_table(k, 5.8);
            if y == 0 {
                k.block([1., 15., 6.3, 17., 2., 4.], WOOD);
                k.block([2., 14., 7.5, 16., 4., 4.4], CREAM);
                k.block([3., 7.8, 9.4, 15., 4.42, 4.7], GLASS);
                for y in [10., 12., 14.] {
                    k.block([9., 13., y, y + 0.5, 4.42, 4.62], DARK);
                }
            } else {
                k.block([2., 14., 6.3, 7.2, 2., 14.], CREAM);
                k.block([3., 7.5, 7.2, 8.2, 4., 12.], TEAL);
                k.block([8.5, 13., 7.2, 8.3, 4., 12.], OAK);
            }
        }
        _ => {
            // low feed stores, not another wall
            k.block([1.3, 14.7, 0., 5.4, 1.3, 14.7], WOOD);
            k.block([1., 15., 5.4, 6.1, 1., 15.], OAK);
            for x in [4., 11.] {
                k.block([x, x + 0.8, 0.2, 5.3, 14.7, 15.1], DARK);
            }
        }
    }
}
fn dairy_case(k: &mut Kit<'_>, role: u8, x: usize, y: usize) {
    steel_cabinet(k);
    match role {
        b'1' => {
            // milk cooling vat / control unit
            if y == 0 && x == 0 {
                k.ring(
                    [8., 8.],
                    &[
                        (5.8, 8.2, TEAL),
                        (5.8, 10., STEEL),
                        (5.5, 17., METAL),
                        (4.9, 18.0, METAL),
                        (4.7, 18.0, TEAL),
                        (0., 18.0, TEAL),
                    ],
                );
                k.block([7.4, 8.6, 17.8, 20.2, 7.4, 8.6], BRASS);
            } else {
                k.block([1.8, 14.2, 8.2, 13.5, 2., 7.8], TEAL);
                k.block([3., 13., 9.2, 12.8, 7.9, 8.3], GLASS);
                for x in [4., 7., 10.] {
                    k.block([x, x + 1., 8.2, 9., 9., 10.], CREAM);
                }
                k.block([11.8, 13.1, 8.2, 12.6, 11., 12.3], BRASS);
            }
        }
        b'2' => {
            // original buttery animal sculpture on a display plinth
            k.block([2., 14., 8.2, 9.1, 2., 14.], TEAL);
            k.block([3., 13., 9.1, 10.3, 3., 13.], CREAM);
            if y == 0 && x == 0 {
                k.ring(
                    [8., 8.],
                    &[
                        (3.6, 10.3, BUTTER),
                        (3.9, 12.8, BUTTER),
                        (3.0, 15.5, CREAM),
                        (2.0, 16.3, BUTTER),
                        (0., 16.3, BUTTER),
                    ],
                );
                for x in [4., 10.8] {
                    k.block([x, x + 1.4, 14.6, 17.2, 7., 8.6], BUTTER);
                }
                k.block([6.2, 9.8, 12.8, 14.1, 11.2, 12.8], CREAM);
            } else {
                k.block([2.5, 13.5, 10.3, 11.2, 3., 13.], BUTTER);
                if y == 0 {
                    k.block([3., 13., 11.2, 15.1, 3., 4.2], TEAL);
                    k.block([4., 12., 12., 14.4, 4.2, 4.5], CREAM);
                } else {
                    k.block([4., 12., 11.2, 11.7, 4., 12.], CREAM);
                }
            }
        }
        b'3' => {
            // upright separator bowl and separate transfer hose
            if y == 0 && x == 0 {
                k.ring(
                    [8., 8.],
                    &[
                        (3.8, 8.2, STEEL),
                        (4., 10., METAL),
                        (2., 13.0, STEEL),
                        (5.7, 14., METAL),
                        (5.3, 15.3, METAL),
                        (0., 15.3, TEAL),
                    ],
                );
                k.block([7.4, 8.6, 15.2, 17., 7.4, 8.6], BRASS);
            } else {
                k.block([3., 13., 8.2, 9.3, 4., 12.], TEAL);
                k.block([5.5, 10.5, 9.3, 12.8, 6., 10.], METAL);
                k.block([7., 8.5, 12.8, 14.8, 7., 8.5], BRASS);
            }
        }
        b'4' => {
            // chill trays on glazed refrigerated display
            k.block([0.9, 15.1, 8.2, 9.1, 1.3, 14.7], TEAL);
            for x in [1., 14.1] {
                k.block([x, x + 0.9, 9.1, 11.0, 1.3, 14.7], METAL);
            }
            for z in [1.3, 13.8] {
                k.block([1.9, 14.1, 9.1, 10.6, z, z + 0.9], METAL);
            }
            for x in [3., 8.4] {
                for z in [3.6, 8.2] {
                    k.block([x, x + 4., 9.1, 10.4, z, z + 3.1], BUTTER);
                    k.block([x + 0.3, x + 3.7, 10.4, 10.6, z + 0.3, z + 2.8], CREAM);
                }
            }
        }
        b'5' => {
            // bottle cartons with real necks / packaging
            for z in [4., 10.8] {
                for x in [4., 10.5] {
                    k.ring(
                        [x, z],
                        &[
                            (1.8, 8.2, CREAM),
                            (1.8, 12.2, CREAM),
                            (0.95, 13.2, CREAM),
                            (0.95, 14.1, TEAL),
                            (0., 14.1, TEAL),
                        ],
                    );
                }
            }
        }
        b'6' => {
            // hollow wash basin with ledge and physical plumbing
            if x == 1 || y == 1 {
                k.block([1.5, 14.5, 8.2, 9.0, 1.5, 14.5], METAL);
                for i in 0..5 {
                    let z = 2. + i as f32 * 2.4;
                    k.block([3., 13., 9., 9.3, z, z + 0.55], TEAL);
                }
                return;
            }
            k.block([1.1, 15., 8.2, 8.7, 1.1, 14.9], TEAL);
            for z in [1.1, 13.8] {
                k.block([1.1, 15., 8.7, 10.1, z, z + 1.1], METAL);
            }
            for x in [1.1, 13.9] {
                k.block([x, x + 1.1, 8.7, 10.1, 2.2, 13.8], METAL);
            }
            k.block([2.2, 13.9, 8.7, 8.9, 2.2, 13.8], GLASS);
            k.block([7.3, 8.7, 9.7, 13.8, 2., 3.5], METAL);
            k.block([7.3, 8.7, 13.2, 14.1, 3.5, 6.7], METAL);
        }
        _ => {
            let a = if x == 0 { 0.6 } else { 1.4 };
            k.block([a, 16. - a, 8.2, 15.7, 2., 14.], METAL);
            k.block([a + 0.8, 15. - a, 9.1, 14.8, 14.05, 14.5], CREAM);
            k.block([10.6, 11.3, 11.6, 13.8, 14.5, 14.9], TEAL);
        }
    }
}
