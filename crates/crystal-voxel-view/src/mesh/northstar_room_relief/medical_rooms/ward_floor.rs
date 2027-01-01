//! Map-pixel coordinates keep the ward's four washable mats and central
//! emblem aligned with the 2D floor. Only authenticated floor quads reach here.
use super::super::{GridGeometry, Paint, TerrainMeshData, marked_decks};

const MINT: Paint = [0.15, 0.63, 0.54];
const SEA: Paint = [0.031, 0.27, 0.29];
const CREAM: Paint = [0.99, 0.89, 0.69];
const RED: Paint = [0.83, 0.095, 0.10];
const INK: Paint = [0.25, 0.08, 0.15];

pub(super) fn inlay(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    col: usize,
    row: usize,
    sx: usize,
    sz: usize,
) {
    let mut paint = |mark, layer: u8, color| {
        let height = (0.17 + f32::from(layer) * 0.025) * g.tile_height / 8.;
        marked_decks::rect(mesh, g, col, row, sx, sz, mark, height, color);
    };
    let (x, z) = (sx * 8, sz * 8);
    if matches!(x, 32..96 | 192..256) && matches!(z, 64..96 | 128..160) {
        let a = if x < 96 { 32. } else { 192. };
        let b = if z < 96 { 64. } else { 128. };
        for (i, color) in [SEA, CREAM, MINT].into_iter().enumerate() {
            let d = 0.8 + i as f32 * 0.85;
            paint([a + d, a + 64. - d, b + d, b + 32. - d], i as u8, color);
        }
        for dx in [12., 32., 52.] {
            let mid = a + dx;
            let color = if dx == 32. { CREAM } else { SEA };
            paint([mid - 2.6, mid + 2.6, b + 16., b + 19.5], 3, color);
            for toe in [-3.5_f32, 0., 3.5] {
                let top = b + 11. + toe.abs() * 0.46;
                paint([mid + toe - 1., mid + toe + 1., top, top + 2.], 3, color);
            }
        }
    }
    if !(112..176).contains(&x) || !(88..152).contains(&z) {
        return;
    }
    // Each chord is clipped to one eight-pixel tile, including at map joins.
    for line in z..z + 8 {
        let v = line as f32;
        let dy = v + 0.5 - 120.;
        for (layer, radius, color) in [
            (0, 26., RED),
            (1, 25., CREAM),
            (2, 21., INK),
            (
                3,
                19.,
                if dy.abs() < 1.5 {
                    INK
                } else if dy < 0. {
                    RED
                } else {
                    CREAM
                },
            ),
            (4, 7., INK),
            (5, 5.5, CREAM),
        ] {
            if dy.abs() < radius {
                let half = (radius * radius - dy * dy).sqrt();
                paint([144. - half, 144. + half, v, v + 1.], layer, color);
            }
        }
    }
    paint([143., 145., 116.5, 123.5], 6, RED);
    paint([140.5, 147.5, 119., 121.], 7, RED);
}
