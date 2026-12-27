/** Mankato bluff neighborhood, based on approved native 2D building art.
 *  Only the actual named doors with complete native 8x8 drawings reach this
 *  module. All additions remain inside their pre-existing model footprint.
 */
use super::{GridGeometry, modeled_interiors};
use crate::mesh::SurfaceMeshData;

// From crystal-assets::mankato_valley::ADDRESSES. Campus Hall is a different
// three-bay source, and the Prairie Lab retains its own greenhouse model.
pub(super) fn home_address(door: [i32; 2]) -> bool {
    matches!(
        door,
        [7, 5] | [13, 5] | [19, 5] | [21, 21] | [29, 21] | [41, 15] | [9, 27] | [21, 27] | [29, 31]
    )
}

pub(super) fn roof_variant(town: &str, door: [i32; 2]) -> Option<u8> {
    match (town, door) {
        ("MnMankato", [7, 5]) => Some(3),
        ("MnMankato", [13, 5]) => Some(4),
        ("MnMankato", [19, 5]) => Some(5),
        _ => None,
    }
}

pub(super) fn details(
    out: &mut SurfaceMeshData,
    grid: &GridGeometry,
    west: f32,
    south: f32,
    town: &str,
    door: [i32; 2],
) -> bool {
    let Some(variant) = roof_variant(town, door) else {
        return false;
    };
    // Same Blender-authored coordinate system as append_fitted: exact 8x8
    // lot, entrance at x=3, y is height and depth measures north from porch.
    let mut piece = |x: [f32; 2], y: [f32; 2], depth: [f32; 2], paint: [f32; 3]| {
        let u = grid.tile_width;
        let v = grid.tile_height;
        modeled_interiors::architecture_box(
            out,
            [
                west + x[0] * u,
                west + x[1] * u,
                y[0] * v,
                y[1] * v,
                south - depth[1] * v,
                south - depth[0] * v,
            ],
            paint,
        );
    };
    let gold = [0.77, 0.46, 0.10];
    let ivory = [0.72, 0.60, 0.43];
    match variant {
        3 => {
            // Mason's cottage: cut limestone corner quoins on the solid
            // wall corners, wrapping the return. Don't cover any casement
            // or the front door. Mineral colors are the original art's stone.
            let stone = [[0.62, 0.53, 0.43], [0.76, 0.65, 0.53], [0.50, 0.43, 0.36]];
            for row in 0..9 {
                let lo = 0.35 + 0.295 * row as f32;
                let y = [lo, lo + 0.267];
                let w = if row % 2 == 0 { 0.27 } else { 0.15 };
                let c = stone[row % stone.len()];
                piece([0.11, 0.11 + w], y, [1.075, 1.32], c);
                piece([7.89 - w, 7.89], y, [1.075, 1.32], c);
                piece([0.10, 0.24], y, [1.31, 1.31 + w], c);
                piece([7.76, 7.90], y, [1.31, 1.31 + w], c);
            }
        }
        4 => {
            // Music house's brass paired eighth-note crest, seated against
            // the porch fascia. Thick frame and raised stems are geometry,
            // not a pasted-on sprite.
            piece(
                [2.61, 3.39],
                [2.53, 3.07],
                [0.095, 0.22],
                [0.28, 0.07, 0.11],
            );
            piece([2.65, 3.35], [2.57, 3.03], [0.073, 0.097], ivory);
            let inset = [0.036, 0.073];
            piece([2.74, 2.89], [2.65, 2.76], inset, gold);
            piece([2.86, 2.91], [2.72, 2.95], inset, gold);
            piece([2.87, 3.17], [2.90, 2.95], inset, gold);
            piece([3.03, 3.18], [2.61, 2.72], inset, gold);
            piece([3.13, 3.18], [2.68, 2.95], inset, gold);
        }
        5 => {
            // Native violet/gold college pennant on the brick frontage.
            // Hang it between the two upper bays, never on ground entrances.
            let plum = [0.10, 0.04, 0.17];
            piece([3.9, 4.7], [3.24, 3.32], [0.49, 0.66], gold);
            for i in 0..5 {
                let w = 0.36 - 0.053 * i as f32;
                let y = 3.23 - 0.12 * i as f32;
                piece([4.3 - w, 4.3 + w], [y - 0.12, y], [0.50, 0.58], plum);
                piece([4.24, 4.36], [y - 0.095, y - 0.045], [0.476, 0.50], gold);
            }
        }
        _ => unreachable!(),
    }
    true
}
