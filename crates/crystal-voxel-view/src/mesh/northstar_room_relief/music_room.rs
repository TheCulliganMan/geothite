use std::f32::consts::PI;

use super::trade_walls::{paint, prop, station, turned};
use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, plans};
use crate::mesh::housewares::Suite;

const RECTS: [([usize; 4], u16); 6] = [
    ([12, 2, 4, 2], 0),
    ([2, 4, 8, 1], 0x30),
    ([14, 6, 2, 2], 0),
    ([16, 6, 2, 2], 0),
    ([12, 10, 4, 2], 0),
    ([16, 10, 2, 2], 0),
];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisMusicRoom"
        && p.bank == "mn_home_traditional_house_minneapolismusicroom"
        && (p.width, p.height) == (20, 14)
        && RECTS.iter().all(|&([x, z, w, h], id)| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((id, b'D'))))
        })
}
#[cfg(test)]
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&([a, b, w, h], _)| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}

const EBONY: [f32; 3] = [0.013, 0.009, 0.027];
const BRASS: [f32; 3] = [0.84, 0.38, 0.041];
const ROSEWOOD: [f32; 3] = [0.22, 0.035, 0.023];

fn upright(k: &mut Kit<'_>) {
    paint(k, |k| {
        k.block([3., 61., 0., 23., 1., 10.], ROSEWOOD);
        k.block([2., 62., 23., 24., 0.8, 11.], EBONY);
        k.block([3., 61., 22.45, 23., 10., 10.7], BRASS);
        for x in [6., 24., 42.] {
            k.block([x, x + 16., 14., 21.5, 10., 10.4], EBONY);
            k.block([x + 0.7, x + 15.3, 14.7, 20.8, 10.4, 10.68], ROSEWOOD);
        }
        for x in [3., 59.] {
            k.block([x, x + 2., 0., 12., 10., 22.], ROSEWOOD);
            k.block([x, x + 2., 1., 1.75, 22., 22.5], BRASS);
        }
        for x in [29., 32., 35.] {
            k.block([x, x + 1.4, 1., 1.74, 10., 15.], BRASS);
        }
        k.block([5., 59., 10., 11., 10., 22.], EBONY);
        for i in 0..36 {
            let x = 5. + i as f32 * 1.5;
            k.block([x, x + 1.42, 11., 11.56, 10., 21.7], [1., 0.88, 0.70]);
            if !matches!(i % 7, 2 | 6) && i < 35 {
                k.block([x + 1.02, x + 1.83, 11.56, 12.2, 10., 16.7], EBONY);
            }
        }
    });
}

fn sound_box(k: &mut Kit<'_>, x: f32) {
    k.block([x - 8., x + 8., 0., 22., 1., 15.], EBONY);
    k.block([x - 7., x + 7., 1., 21., 15., 15.4], ROSEWOOD);
    for (y, radius) in [(8., 6.), (17., 2.9)] {
        for i in 0..20 {
            let polar = |j: i32, r: f32, z: f32| {
                let a = j as f32 * PI / 10.;
                [x + r * a.cos(), y + r * a.sin(), z]
            };
            for (a, b, color) in [(radius, radius - 0.68, BRASS), (radius - 0.68, 0., EBONY)] {
                let z = if b == 0. { 15.53 } else { 15.96 };
                k.face([polar(i, a, 15.96), polar(i + 1, a, 15.96),
                    polar(i + 1, b, z), polar(i, b, z)], color);
            }
        }
    }
}

fn furnish(k: &mut Kit<'_>, i: usize) {
    match i {
        0 => upright(k),
        1 => {
            for x in [48., 80.] {
                prop(k, Suite::Recital, "keys", [x, 0., 8.], 1.);
            }
            paint(k, |k| {
                for x in [9., 119.] {
                    sound_box(k, x);
                }
                for x in [24., 104.] {
                    k.block([x - 7., x + 7., 0., 1., 1., 15.], EBONY);
                    for j in 0..5 {
                        let offset = j as f32;
                        let u = x - 5. + offset * 2.5;
                        k.ring([u, 6.], &[(1., 1., BRASS), (1., 16. + 3. * offset, BRASS),
                            (0.69, 16. + 3. * offset, EBONY), (0., 15. + 3. * offset, EBONY)]);
                    }
                }
            });
        }
        2 => {
            prop(k, Suite::Pressroom, "PressTable", [16., 0., 16.], 1.);
            prop(k, Suite::Library, "book", [11., 10.26, 17.], 1.49);
            prop(k, Suite::Study, "lamp", [25., 10.26, 10.], 1.);
        }
        3 => {
            for (x, name) in [(8., "folders"), (24., "mixedBooks")] {
                prop(k, Suite::Library, name, [x, 0., 21.], 1.);
            }
        }
        _ => {
            let seats = if i == 4 { 2 } else { 1 };
            for n in 0..seats {
                turned(k, Suite::Parlor, "Seat", [16. + n as f32 * 32., 0., 15.], PI, 1.);
            }
        }
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|plot| &plans()[plot.plan]) else { return };
    if !source(p) {
        return;
    }
    for (i, &(rect, _)) in RECTS.iter().enumerate() {
        station(mesh, g, plots, b'D', rect, |k| furnish(k, i));
    }
    station(mesh, g, plots, b'W', [5, 6, 2, 1], |k| {
        turned(k, Suite::Recital, "bench", [16., 0., 8.], PI, 1.);
    });
    station(mesh, g, plots, b'W', [0, 4, 1, 1], |k| {
        prop(k, Suite::Study, "lantern", [8., 0., 8.], 1.);
    });
    for x in [3, 12] {
        station(mesh, g, plots, b'W', [x, 0, 6, 1], |k| {
            prop(k, Suite::Recital, "MUSIC", [48., 0., 9.], 1.);
            paint(k, |k| {
                for start in [1., 80.] {
                    for i in 0..7 {
                        let u = start + i as f32 * 2.;
                        let fold = i % 2 == 0;
                        let velvet = if fold { [0.46, 0.011, 0.047] } else { [0.21, 0.009, 0.032] };
                        let z = if fold { 10. } else { 8.5 };
                        k.block([u, u + 2., 2., 32., 5., z], velvet);
                        k.block([u, u + 2., 3., 4., z, z + 0.3], BRASS);
                    }
                }
            });
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn music_room_exact_stage_furniture_and_encore_passages() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisMusicRoom")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            36
        );
        assert!(owns(p, 12, 3));
        for (x, z) in [(4, 3), (4, 5), (12, 8), (13, 9), (5, 12), (5, 13), (6, 13)] {
            assert!(!owns(p, x, z));
        }
    }
}
