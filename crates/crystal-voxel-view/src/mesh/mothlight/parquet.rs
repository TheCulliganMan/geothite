//! Residential floors share the same material coordinates from the edge
//! of the sill to the doorway. Preserve live motifs on top of the weave.

use crystal_render_api::VisualTile;
use crystal_render_api::timber::{self, Binding, Finish, Flooring};

use super::{Joinery, WALNUT, Wood};
use crate::mesh::append_quad_colors;

#[derive(Clone, Copy)]
pub(super) struct Deck {
    pub(super) finish: Finish,
    origin: [i32; 2],
}

/// Pick up the principal flooring for the unpainted area underneath a
/// cabinet. A later oak return lane can wrap three sides of a tiled room.
pub(super) fn underlay(cells: &[&VisualTile], origin: [i32; 2]) -> Option<Deck> {
    let mut count = [0usize; 5];
    for tile in cells {
        let s = &tile.source;
        if matches!(s.tileset_id.as_ref(), "mn_mothlight" | "mn_mothlight_loft") {
            return Some(Deck { finish: Finish::Pine, origin });
        }
        if !s.subtile_column.is_multiple_of(2) || !s.subtile_row.is_multiple_of(2)
            || !(s.tileset_id.starts_with("mn_home_") || s.tileset_id.starts_with("mn_shop_"))
        {
            continue;
        }
        if let Some(floor) = timber::flooring(s.tile_index) {
            count[floor.finish as usize] += 1;
        }
    }
    [Finish::Oak, Finish::Ash, Finish::Pine, Finish::Herringbone, Finish::Pavers]
        .into_iter()
        .filter(|&f| count[f as usize] != 0)
        .max_by_key(|&f| (matches!(f, Finish::Pavers | Finish::Herringbone), count[f as usize]))
        .map(|finish| Deck { finish, origin })
}

// 27..29 share ns_floor_color with the larger authored halls.
fn stain(finish: Finish) -> (f32, Wood) {
    match finish {
        Finish::Oak => (27., [0.57, 0.255, 0.106]),
        Finish::Pine => (27., [0.636, 0.317, 0.139]),
        Finish::Ash => (27., [0.542, 0.287, 0.163]),
        Finish::Herringbone => (28., [0.525, 0.228, 0.102]),
        Finish::Pavers => (29., [0.667, 0.615, 0.488]),
    }
}

impl Joinery<'_> {
    pub(super) fn boards(&mut self, w: f32, d: f32, finish: Finish, light: [f32; 4]) {
        let (kind, base) = stain(finish);
        let corners = [[0., 0.], [0., d], [w, d], [w, 0.]];
        let points = corners.map(|[x, z]| self.point([x, 0., z]));
        let [west, north] = self.underlay.map_or([0, 0], |deck| deck.origin);
        let chart = corners.map(|[x, z]| {
            [
                84050. + ((west + self.x as i32) as f32 + x) * 8.,
                10000. + 1024. * kind + ((north + self.z as i32) as f32 + z) * 8.,
            ]
        });
        let tint = light.map(|v| [base[0] * v, base[1] * v, base[2] * v, 1.]);
        append_quad_colors(&mut self.mesh.solid, points, [0., 1., 0.], chart, tint);
    }

    pub(super) fn walkway(&mut self, floor: Flooring) {
        let light = if floor.shade {
            [0.686, 1., 1., 0.686]
        } else if floor.light {
            [1.21, 1.014, 1.006, 1.174]
        } else {
            [1.; 4]
        };
        self.boards(2., 2., floor.finish, light);
        if floor.west {
            self.inlay(true, 0., 1., 0., 2.);
        }
        if floor.east {
            self.inlay(true, 2., -1., 0., 2.);
        }
        if floor.south {
            let start = if floor.west { 0.259 } else { 0. };
            let end = if floor.east { 1.741 } else { 2. };
            self.inlay(false, 2., -1., start, end);
        }
    }

    fn inlay(&mut self, vertical: bool, origin: f32, side: f32, start: f32, end: f32) {
        let band = |a: f32, mid: f32, h: f32| if vertical { [a, h, mid] } else { [mid, h, a] };
        for (offset, width, color) in [
            (0.103, 0.206, [0.271, 0.088, 0.044]),
            (0.217, 0.022, [0.91, 0.488, 0.139]),
            (0.244, 0.032, WALNUT),
        ] {
            let p = band(origin + offset * side, (start + end) * 0.5, 0.002);
            let span = band(width, end - start, 0.005);
            self.timber(p, span, color);
        }
    }

    pub(super) fn rug(&mut self, edges: Binding) {
        self.floor(2, 2);
        // The illustration includes its own variations in border colour,
        // embroidery and central medallion. Keep all the source pixels.
        let west = if edges.inset && edges.west { 1. } else { 0. };
        let east = if edges.inset && edges.east { 1. } else { 2. };
        let cloth = [west, 0., east, 2.];
        self.mat(cloth, 0.036, cloth);
        for (on, vertical, boundary, inside) in [
            (edges.west, true, west, 1.),
            (edges.east, true, east, -1.),
            (edges.north, false, 0., 1.),
            (edges.south, false, 2., -1.),
        ] {
            if !on {
                continue;
            }
            let pos = |a: f32, b: f32, h: f32| if vertical { [a, h, b] } else { [b, h, a] };
            let (start, span) = if vertical { (0., 2.) } else { (west, east - west) };
            let cord = pos(boundary + 0.026 * inside, start + span * 0.5, 0.023);
            self.timber(cord, pos(0.053, span - 0.003, 0.046), [0.113, 0.043, 0.035]);
            for j in 0..(span * 4.) as usize {
                let along = start + 0.126 + j as f32 * 0.25;
                let p = pos(boundary + 0.049 * inside, along, 0.045);
                self.timber(p, pos(0.089, 0.046, 0.012), [0.773, 0.418, 0.177]);
            }
        }
    }
}
