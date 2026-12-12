//! Small trade emblems on the local house sheets. A dormer covers the
//! lower pitch of a short roof, and the porch covers the upper courses
//! on taller streets. Carry the original art on the face of the joinery.

use super::{Home, IRON, Structure};
use crate::mesh::SurfaceMeshData;

impl Home {
    pub(super) fn sign(
        self,
        house: &mut Structure<'_>,
        site: super::Facade,
        town: &str,
        door: [i32; 2],
        paint: &mut SurfaceMeshData,
    ) {
        // Rows from the bottom of the matched drawing, after trimming lawn.
        let rows = match (town, door) {
            ("MnBemidji", [33, 17]) | ("MnBrainerd", [23, 15]) => 6,
            ("MnDetroitLakes", [33, 27] | [41, 27])
            | ("MnDuluth", [39, 51] | [39, 7] | [9, 19] | [111, 9] | [81, 71] | [117, 85])
            | ("MnMinneapolis", [53, 17] | [5, 57] | [17, 29] | [7, 45] | [74, 17] | [60, 17])
            | ("MnLeechLake", [11, 13] | [9, 35]) => 4,
            _ => return,
        };
        if site.height < rows || site.west_sign {
            return;
        }
        let x = site.door as f32 + 1.;
        let high = self.opening > 3.;
        let lo = if high { self.eave + 0.04 } else { 2.74 };
        let half = if high { 0.65 } else { 0.70 };
        let hi = lo + half * 2.;
        let (a, b) = (x - half, x + half);
        house.block(
            [a - 0.08, b + 0.08],
            [lo - 0.08, hi + 0.08],
            [0.017, 0.26],
            IRON,
        );
        for y in [lo - 0.09, hi] {
            house.block(
                [a - 0.115, b + 0.115],
                [y, y + 0.09],
                [0.006, 0.29],
                self.trim,
            );
        }
        let offset = site.left + site.door;
        let row = site.top + site.height - rows;
        house.trade_sign(paint, [offset, row], [a, b], [lo, hi], 0.008);
    }
}
