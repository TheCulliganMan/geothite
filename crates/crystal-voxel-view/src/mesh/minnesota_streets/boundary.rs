//! Shore landmarks sit on impassable pines and bench squares. Claim their soil
//! before ordinary groves are queued, then place the silhouettes at the final
//! terrace elevation alongside the notice boards.

mod camp;

use std::f32::consts::TAU;

use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, append_polygon, append_solid_quad, append_top,
    minnesota_gardens,
};

pub(in crate::mesh) const PLOT: &str = "northstar/boundary-camp";

// The bench retains its native drawing. Only its SE walking square is blocked.
const BENCH: [u16; 16] = [6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 0x35, 0x5b, 6, 6, 0x9d, 0x9e];

#[derive(Clone, Copy)]
enum Landmark {
    Bench,
    Tent,
    Portage,
    JackPine,
    Palisade,
    Crag,
    Landing,
    DryingLine,
    Outfitter,
}

fn landmark(frame: &VisualWorldFrame, tile: &VisualTile) -> Option<Landmark> {
    let map = frame.source_map_at(tile.column, tile.row);
    let local = frame.source_grid_origin_at(tile.column, tile.row)
        + IVec2::new(tile.column as i32, tile.row as i32);
    // One walking square is two source cells. These are the NW corners
    // of the complete 2x2 wall plots on the original map, even across seams.
    Some(match (map, local.to_array()) {
        ("MnBoundarySafariC00R02", [68, 12]) => Landmark::Portage,
        ("MnBoundarySafariC00R00", [68, 52]) => Landmark::JackPine,
        ("MnBoundarySafariC01R00", [104, 72]) => Landmark::Palisade,
        ("MnBoundarySafariC01R00", [108, 72]) => Landmark::Crag,
        ("MnBoundarySafariC01R01", [80, 88]) => Landmark::Landing,
        ("MnBoundarySafariC01R01", [84, 88]) | ("MnBoundaryWaters", [100, 68]) => {
            Landmark::DryingLine
        }
        ("MnBoundaryWaters", [52, 16]) => Landmark::Outfitter,
        _ if crystal_render_api::minnesota_places::boundary_camp(map)
            .is_some_and(|(at, _)| local == IVec2::from_array(at) * 2) =>
        {
            Landmark::Tent
        }
        _ => return None,
    })
}

pub(in crate::mesh) fn reserve(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
) {
    if !frame.map_id.starts_with("MnBoundary")
        && !frame
            .source_regions
            .iter()
            .any(|region| region.map_id.starts_with("MnBoundary"))
    {
        return;
    }
    for (index, tile) in cells.iter().enumerate() {
        let source = &tile.source;
        if source.subtile_column != 0 || source.subtile_row != 0 {
            continue;
        }
        let (x, z) = (index % grid.width, index / grid.width);
        if x + 4 > grid.width || z + 4 > grid.height {
            continue;
        }
        let map = frame.source_map_at(tile.column, tile.row);
        let bench = source.metatile_id == 0x83
            && source.tileset_id.as_ref() == "mn_boundary_safari"
            && (map == "MnBoundaryWaters" || map.starts_with("MnBoundarySafari"));
        if !bench
            && (source.metatile_id != 5
                || source.tileset_id.as_ref() != "johto"
                || landmark(frame, tile).is_none())
        {
            continue;
        }
        let plot = (0..16).map(|n| (index + n / 4 * grid.width + n % 4, n % 4, n / 4));
        if plot.clone().any(|(i, dx, dz)| {
            let cell = cells[i];
            let s = &cell.source;
            let expected = if bench {
                BENCH[dz * 4 + dx]
            } else {
                [0x1e, 0x2e, 0x2e, 0x3e][dz] + (dx % 2) as u16
            };
            claimed[i]
                || mesh.authored_cells[i].is_some()
                || frame.source_map_at(cell.column, cell.row) != map
                || s.tileset_id != source.tileset_id
                || s.metatile_id != source.metatile_id
                || usize::from(s.subtile_column) != dx
                || usize::from(s.subtile_row) != dz
                || s.tile_index != expected
        }) {
            continue;
        }
        let Some(soil) = cells.iter().position(|t| {
            t.source.tileset_id.as_ref() == "johto"
                && t.source.tile_index == 5
                && t.source.metatile_id == 2
                && frame.source_map_at(t.column, t.row) == map
        }) else {
            continue;
        };
        let uv = grid.uv(soil % grid.width, soil / grid.width);
        for (i, dx, dz) in plot {
            claimed[i] = true;
            mesh.authored_cells[i] = Some(PLOT);
            append_top(
                &mut mesh.textured,
                grid.bounds(x + dx, z + dz).into(),
                0.,
                uv,
            );
        }
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    tile: &VisualTile,
    grid: &GridGeometry,
    index: usize,
) {
    let (site, offset, footing) = if tile.source.metatile_id == 0x83 {
        (Landmark::Bench, 2, index + 2 * grid.width + 2)
    } else if let Some(site) = landmark(frame, tile) {
        (site, 1, index)
    } else {
        return;
    };
    let (_, east, _, south) = grid.bounds(index % grid.width + offset, index / grid.width + offset);
    let first = mesh.solid.positions.len();
    let owner=frame.source_map_at(tile.column,tile.row);
    let local=frame.source_grid_origin_at(tile.column,tile.row)+IVec2::new(tile.column as i32,tile.row as i32);
    let snow=crate::minnesota::frame_snow_cover(frame,owner,[local.x as f32,local.y as f32])>=0.5;
    let mut model = Model {
        mesh: &mut mesh.solid,
        origin: Vec3::new(east, mesh.footing_heights[footing], south),
        scale: Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height),
        snow,
    };
    match site {
        Landmark::Bench => model.bench(),
        Landmark::Tent => model.camp(),
        Landmark::Portage => model.portage(),
        Landmark::JackPine => model.pine(),
        Landmark::Palisade => model.palisade(),
        Landmark::Crag => model.crag(),
        Landmark::Landing => model.rack(false),
        Landmark::Outfitter => model.rack(true),
        Landmark::DryingLine => model.drying_line(),
    }
    let range = first..mesh.solid.positions.len();
    mesh.solid.cutaway_ranges.push(range.clone());
    mesh.depth_coverage_solid_ranges.push(range);
}

/// The fire scar is inset into one walkable square between four existing
/// stones. It doesn't take ownership of the floor or affect actor footing.
pub(super) fn hearth(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    index: usize,
) {
    let tile = cells[index];
    let map = frame.source_map_at(tile.column, tile.row);
    if !map.starts_with("MnBoundarySafari") {
        return;
    }
    let local = frame.source_grid_origin_at(tile.column, tile.row)
        + IVec2::new(tile.column as i32, tile.row as i32);
    if !matches!(
        (map, local.to_array()),
        ("MnBoundarySafariC00R02", [54, 12])
            | ("MnBoundarySafariC00R00", [58, 54])
            | ("MnBoundarySafariC01R00", [102, 80])
            | ("MnBoundarySafariC01R02", [74, 0])
    ) {
        return;
    }
    let (x, z) = (index % grid.width, index / grid.width);
    if x + 2 > grid.width
        || z + 2 > grid.height
        || (0..4).any(|i| {
            let j = index + i % 2 + i / 2 * grid.width;
            let t = cells[j];
            mesh.authored_cells[j].is_some()
                || frame.source_map_at(t.column, t.row) != map
                || t.source.tileset_id.as_ref() != "johto"
                || t.source.metatile_id != 2
                || t.source.tile_index != 5
                || mesh.footing_heights[j] != mesh.footing_heights[index]
        })
    {
        return;
    }
    let (_, east, _, south) = grid.bounds(x, z);
    let mut model = Model {
        mesh: &mut mesh.solid,
        origin: Vec3::new(east, mesh.footing_heights[index], south),
        scale: Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height),
        snow:false, // the active fire scar has no snow on burning coals
    };
    let ash = [0.043, 0.023, 0.018];
    model.mass(
        &[[0., 0., 0., 0.79, 0.76], [0., 0.043, 0., 0.68, 0.66]],
        ash,
    );
    for i in 0..10 {
        let (s, c) = (TAU * i as f32 / 10.).sin_cos();
        let h = 0.108 + 0.029 * (i % 3) as f32;
        model.stone(
            [c * 0.70, 0., s * 0.69],
            [0.214, h, 0.195],
            shade(GRANITE, 0.7 + h * 2.),
        );
    }
    for s in [-1., 1.] {
        model.stave(
            [-0.35, 0.082, s * 0.21],
            [0.38, 0.082, s * 0.13],
            [0.061; 2],
            ash,
        );
    }
    let first = model.mesh.positions.len();
    for (x, z, paint) in [
        (-0.27, -0.09, OXIDE),
        (0.23, 0.13, OXIDE),
        (0., 0., [1., 0.405, 0.019]),
    ] {
        model.mass(
            &[[x, 0.047, z, 0.188, 0.173], [x, 0.137, z, 0.131, 0.095]],
            paint,
        );
    }
    let end = model.mesh.positions.len();
    crate::city_lights::mark_window(model.mesh, first..end, first, false);
}

type Paint = [f32; 3];
const CEDAR: Paint = [0.41, 0.135, 0.038];
const BARK: Paint = [0.145, 0.049, 0.021];
const BIRCH: Paint = [0.94, 0.641, 0.29];
const IVORY: Paint = [1., 0.899, 0.673];
const OXIDE: Paint = [0.86, 0.068, 0.019];
const LAKE: Paint = [0.014, 0.339, 0.363];
const NEEDLES: Paint = [0.022, 0.191, 0.105];
const GRANITE: Paint = [0.324, 0.261, 0.302];
const LICHEN: Paint = [0.429, 0.52, 0.151];

fn shade(color: Paint, amount: f32) -> Paint {
    color.map(|value| (value * amount).min(1.))
}

struct Model<'a> {
    mesh: &'a mut SurfaceMeshData,
    origin: Vec3,
    scale: Vec3,
    snow: bool,
}

impl Model<'_> {
    fn bench(&mut self) {
        let snow=self.snow;
        let mut timber = |center: [f32; 3], size: [f32; 3], color: Paint| {
            let p = self.origin + Vec3::from_array(center) * self.scale;
            let half = Vec3::from_array(size) * self.scale * 0.5;
            let lo = p - half;
            let hi = p + half;
            super::super::modeled_interiors::architecture_box(
                self.mesh,
                [lo.x, hi.x, lo.y, hi.y, lo.z, hi.z],
                color,
            );
        };
        for x in [-0.69, 0.69] {
            timber([x, 0.68, -0.37], [0.15, 1.36, 0.15], BARK);
            timber([x, 0.23, 0.32], [0.15, 0.46, 0.15], BARK);
            timber([x, 0.46, 0.08], [0.16, 0.13, 0.82], CEDAR);
            for y in [0.95, 1.22] {
                timber([x, y, -0.186], [0.06, 0.06, 0.035], BARK);
            }
        }
        for (z, light) in [(-0.15, 1.31), (0.12, 1.1), (0.39, 1.49)] {
            timber([0., 0.58, z], [1.94, 0.12, 0.23], shade(CEDAR, light));
            if snow {timber([0.,0.655,z],[1.89,0.03,0.20],[0.91,0.96,0.99]);}
        }
        timber([0., 0.95, -0.25], [1.86, 0.2, 0.11], CEDAR);
        timber([0., 1.22, -0.25], [1.94, 0.24, 0.11], shade(CEDAR, 1.45));
        if snow {timber([0.,1.355,-0.25],[1.89,0.03,0.089],[0.91,0.96,0.99]);}
    }

    fn face(&mut self, corners: [Vec3; 4], [r, g, b]: Paint) {
        let points = corners.map(|v| self.origin + v * self.scale);
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize();
        append_solid_quad(
            self.mesh,
            points.map(|p| p.to_array()),
            normal.to_array(),
            [r, g, b, 1.],
        );
    }

    // A tapered stave, stem or limb. The end sections stay perpendicular
    // to the axis, even for a nearly horizontal branch.
    fn stave(&mut self, a: [f32; 3], b: [f32; 3], widths: [f32; 2], paint: Paint) {
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        let axis = (b - a).normalize();
        let right = axis.any_orthonormal_vector();
        let side = axis.cross(right);
        let rim = [right + side, side - right, -right - side, right - side];
        let lo = rim.map(|v| a + v * widths[0]);
        let hi = rim.map(|v| b + v * widths[1]);
        self.face(hi, paint);
        self.face([lo[0], lo[3], lo[2], lo[1]], shade(paint, 0.65));
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.face(
                [lo[i], lo[j], hi[j], hi[i]],
                shade(paint, if i % 2 == 0 { 0.84 } else { 1. }),
            );
        }
    }

    // Clockwise contours with a broad shoulder and a tilted, offset crown.
    // Each section is [x, height, z, x radius, z radius].
    fn mass(&mut self, sections: &[[f32; 5]], paint: Paint) {
        let rim = |[x, y, z, w, d]: [f32; 5]| {
            std::array::from_fn::<_, 8, _>(|i| {
                let (s, c) = (TAU * (i as f32 + 0.34) / 8.).sin_cos();
                Vec3::new(x + w * c, y, z + d * s)
            })
        };
        let mut low = rim(sections[0]);
        for (k, section) in sections[1..].iter().enumerate() {
            let high = rim(*section);
            for i in 0..8 {
                let j = (i + 1) % 8;
                let facet = 0.69 + 0.09 * ((i * 3 % 4) as f32) + k as f32 * 0.10;
                self.face([low[i], high[i], high[j], low[j]], shade(paint, facet));
            }
            low = high;
        }
        low.reverse();
        let cap = low.map(|v| ((self.origin + v * self.scale).to_array(), [0.; 2]));
        let [r, g, b] = shade(paint, 1.25);
        append_polygon(self.mesh, &cap, [0., 1., 0.], [r, g, b, 1.]);
    }

    fn stone(&mut self, [x, y, z]: [f32; 3], [w, h, d]: [f32; 3], paint: Paint) {
        self.mass(
            &[
                [x, y, z, w * 0.85, d * 0.77],
                [x, y + h * 0.34, z, w, d],
                [x - w * 0.12, y + h * 0.83, z + d * 0.07, w * 0.81, d * 0.76],
                [x - w * 0.18, y + h, z, w * 0.58, d * 0.57],
            ],
            paint,
        );
        if self.snow {
            // Existing dry granite shoulder, same outline and mineral side.
            // The real thin cap fits the final tilted cross-section rather
            // than painting its wet base or the entire vertical rock face.
            self.mass(&[
                [x-w*0.12,y+h*0.87,z+d*0.04,w*0.74,d*0.70],
                [x-w*0.18,y+h+0.014,z,w*0.55,d*0.54],
                [x-w*0.20,y+h+0.042,z-d*0.01,w*0.49,d*0.48],
            ],[0.84,0.91,0.96]);
        }
    }

    fn flowers(&mut self, x: f32, z: f32, tone: Paint) {
        if self.snow {
            for (dx,dz,h) in [(-0.11,-0.08,0.25),(0.03,0.06,0.36),(0.12,-0.019,0.21)] {
                self.stave([x+dx,0.,z+dz],[x+dx+0.025,h,z+dz],[0.025,0.012],[0.46,0.33,0.17]);
            }
            return;
        }
        let [r, g, b] = tone;
        minnesota_gardens::perennial(
            self.mesh,
            self.origin + Vec3::new(x, 0., z) * self.scale,
            self.scale.min_element() * 0.98,
            x + z,
            [r, g, b, 1.],
        );
    }

    // A pair of varnished paddles lashed to the granite cairn. The orange
    // bands pick up the flag on the nearby camp journal.
    fn portage(&mut self) {
        self.stone([0., 0., 0.], [1.41, 0.88, 1.09], GRANITE);
        self.stone([-0.98, 0., 0.79], [0.57, 0.37, 0.51], LICHEN);
        self.stone([0., 0.79, -0.11], [1.16, 0.66, 0.88], [0.49, 0.33, 0.25]);
        self.stone([0.05, 1.36, -0.17], [0.83, 0.53, 0.69], GRANITE);
        self.stone([0., 1.83, -0.11], [0.54, 0.31, 0.45], LICHEN);
        self.stave([0., 1.93, 0.], [0., 2.98, 0.], [0.214, 0.19], BARK);
        for side in [-1., 1.] {
            let shaft = Vec3::new(0.6 * side, 0.8, 0.);
            let across = Vec3::new(0.8, -0.6 * side, 0.);
            let center = Vec3::new(0., 2.59, 0.43 + side * 0.092);
            let grip = center - shaft * 1.62;
            self.stave(
                grip.to_array(),
                (center + shaft * 0.88).to_array(),
                [0.073, 0.093],
                BIRCH,
            );
            self.stave(
                (grip - across * 0.19).to_array(),
                (grip + across * 0.19).to_array(),
                [0.103; 2],
                CEDAR,
            );
            // Four facets around the raised spine close the edges on both
            // faces of the blade. Adjacent bands share their section.
            let section = |distance: f32, width: f32| {
                let p = center + distance * shaft;
                let rib = across * width;
                let seam = Vec3::Z * 0.087;
                [p - rib, p + seam, p + rib, p - seam]
            };
            let mut lower = section(0.76, 0.083);
            for (distance, width, paint) in [
                (1.19, 0.31, CEDAR),
                (1.87, 0.34, LAKE),
                (1.97, 0.33, IVORY),
                (2.17, 0.28, [0.91, 0.37, 0.035]),
                (2.29, 0.14, CEDAR),
            ] {
                let upper = section(distance, width);
                for i in 0..4 {
                    let j = (i + 1) % 4;
                    self.face(
                        [lower[i], lower[j], upper[j], upper[i]],
                        shade(paint, [1.19, 0.85, 0.71, 0.96][i]),
                    );
                }
                lower = upper;
            }
            self.face(lower, BIRCH);
        }
        for height in [2.49, 2.65] {
            self.stave(
                [-0.23, height, 0.62],
                [0.23, height + 0.03, 0.62],
                [0.057; 2],
                IVORY,
            );
            self.stave(
                [-0.23, height, -0.2],
                [0.23, height, -0.2],
                [0.057; 2],
                IVORY,
            );
            for x in [-0.21, 0.21] {
                self.stave([x, height, -0.16], [x, height, 0.62], [0.057; 2], IVORY);
            }
        }
        for x in [-1.42, -1.05, 1., 1.43] {
            let z = if x > 0. { -0.27 } else { -0.91 };
            for i in -2..=2 {
                let tip = [
                    x + i as f32 * 0.19,
                    1.26 + 0.24 * (i + 2) as f32,
                    z + i as f32 * 0.12,
                ];
                self.stave([x, 0., z], tip, [0.076, 0.016], LICHEN);
                if i == 0 || i == 2 {
                    self.stave(
                        tip,
                        [tip[0] + 0.06, tip[1] + 0.59, tip[2]],
                        [0.087, 0.073],
                        CEDAR,
                    );
                }
            }
        }
        self.flowers(1.26, 1.15, [0.46, 0.18, 0.96]);
        self.flowers(-0.33, 1.43, IVORY);
    }

    fn crown(&mut self, [x, y, z]: [f32; 3], radius: f32, h: f32) {
        self.mass(
            &[
                [x, y, z, radius * 0.41, radius * 0.49],
                [x, y + h * 0.20, z, radius, radius * 0.79],
                [
                    x + radius * 0.20,
                    y + h * 0.72,
                    z,
                    radius * 0.64,
                    radius * 0.57,
                ],
                [x + radius * 0.35, y + h, z, 0.052, 0.048],
            ],
            NEEDLES,
        );
        if self.snow {
            // Same Jack Pine branch tier, original needles still visible
            // below the gentle snow saddle. Cap is inside its exact crown.
            self.mass(&[
                [x+radius*0.15,y+h*0.57,z,radius*0.70,radius*0.57],
                [x+radius*0.2,y+h*0.73,z,radius*0.59,radius*0.53],
                [x+radius*0.35,y+h+0.025,z,0.047,0.043],
            ],[0.81,0.90,0.96]);
        }
    }

    fn pine(&mut self) {
        self.stone([-0.3, 0., 0.], [1.49, 1.34, 1.25], GRANITE);
        self.stone([0.99, 0., 0.9], [0.82, 0.71, 0.67], LICHEN);
        let trunk = [
            [-0.66, 0.54, 0.],
            [-0.93, 2.24, 0.12],
            [-0.17, 3.64, 0.],
            [-0.28, 4.68, -0.21],
            [0.47, 6.16, -0.13],
            [0.39, 6.85, 0.],
        ];
        for (i, pair) in trunk.windows(2).enumerate() {
            let r = 0.233 - 0.031 * i as f32;
            self.stave(pair[0], pair[1], [r, r - 0.012], CEDAR);
        }
        for (joint, tip, radius) in [
            (1, [0.98, 2.84, 0.32], 0.91),
            (2, [-1.14, 3.92, -0.14], 0.72),
            (2, [0.48, 4.16, 0.86], 0.88),
            (3, [0.87, 4.85, -0.45], 1.03),
            (3, [-0.62, 5.32, -0.18], 0.97),
            (4, [0.88, 5.98, 0.19], 0.94),
            (4, [0.05, 6.60, 0.], 0.72),
        ] {
            self.stave(trunk[joint], tip, [0.112, 0.05], BARK);
            self.crown(tip, radius, 1.11);
        }
        self.stave(trunk[1], [-1.66, 3.04, -0.42], [0.09, 0.025], BIRCH);
        self.flowers(-1.17, 1.17, [0.99, 0.58, 0.10]);
    }

    // Sheared granite masses with pink feldspar, quartz ribbons and lichen.
    fn palisade(&mut self) {
        for ([x, z], w, h, color) in [
            ([-0.75, -0.37], 1.17, 4.96, [0.53, 0.286, 0.26]),
            ([0.86, -0.46], 1.06, 6.09, GRANITE),
            ([0.24, 0.76], 1.21, 3.29, [0.42, 0.33, 0.315]),
            ([-1.27, 0.96], 0.69, 1.84, GRANITE),
        ] {
            self.mass(
                &[
                    [x, 0., z, w, w * 0.89],
                    [x, h * 0.49, z, w * 0.93, w * 0.79],
                    [x - 0.12, h * 0.67, z, w * 0.83, w * 0.77],
                    [x - 0.17, h, z, w * 0.78, w * 0.6],
                ],
                color,
            );
            self.mass(
                &[
                    [x - 0.07, h * 0.60, z, w * 0.91, w * 0.81],
                    [x - 0.10, h * 0.636, z, w * 0.89, w * 0.80],
                ],
                [0.85, 0.71, 0.612],
            );
            if self.snow {
                // The high flat ledge is a separate, precise upper surface.
                // Leave its pink feldspar face and quartz ribbon uncovered.
                self.mass(&[
                    [x-0.17,h,z,w*0.73,w*0.56],
                    [x-0.19,h+0.035,z,w*0.70,w*0.54],
                ],[0.88,0.94,0.98]);
            }
            self.stone([x - 0.24, h - 0.03, z], [w * 0.46, 0.126, w * 0.43], LICHEN);
        }
        self.flowers(1.34, 1.34, [0.98, 0.21, 0.17]);
    }

    fn crag(&mut self) {
        self.stone([-0.16, 0., -0.08], [1.76, 3.23, 1.72], GRANITE);
        self.stone([0.89, 0., 0.99], [1.04, 1.09, 0.83], [0.555, 0.311, 0.269]);
        self.stave([-0.43, 2.56, 0.], [0.53, 4.81, 0.], [0.14, 0.064], BARK);
        self.crown([0., 3.66, 0.], 1.23, 1.09);
        self.crown([0.48, 4.42, 0.], 0.88, 1.55);
        self.flowers(-1.15, 1.25, [0.97, 0.45, 0.07]);
    }

    // Sweep the gunwales upward at the stems. The open hull has a pale
    // interior, two seats and a raised birch rim on both sides.
    fn canoe(&mut self, y: f32, paint: Paint,exposed:bool) {
        for side in [-1., 1.] {
            let rib = |i: i32| {
                let t = i as f32 / 5.;
                let w = 0.57 * (1. - t * t) + 0.022;
                let x = 1.89 * t;
                let h = y + 0.56 * t.powi(4);
                [
                    Vec3::new(x * 0.94, h, 0.),
                    Vec3::new(x * 0.98, h + 0.19, w * side),
                    Vec3::new(x, h + 0.48, w * 0.87 * side),
                    Vec3::new(x, h + 0.57, w * 0.87 * side),
                    Vec3::new(x * 0.97, h + 0.57, w * 0.71 * side),
                    Vec3::new(x * 0.94, h + 0.18, 0.),
                ]
            };
            for i in -5..5 {
                let a = rib(i);
                let b = rib(i + 1);
                for (j, color) in [shade(paint, 0.63), paint, IVORY, BIRCH, CEDAR]
                    .into_iter()
                    .enumerate()
                {
                    let mut panel = [a[j], b[j], b[j + 1], a[j + 1]];
                    if side < 0. {
                        panel.reverse();
                    }
                    self.face(panel, color);
                    if self.snow&&exposed&&j==3 {
                        // Existing gunwale upper face, limited to the dry
                        // stored outer canoe. No thickness added inside hull.
                        self.face(panel.map(|p|p+Vec3::Y*0.023),[0.90,0.95,0.98]);
                    }
                }
            }
        }
        for x in [-0.76, 0.76] {
            self.stave(
                [x, y + 0.47, -0.394],
                [x, y + 0.47, 0.394],
                [0.078; 2],
                BIRCH,
            );
        }
    }

    fn rack(&mut self, stacked: bool) {
        let height = if stacked { 2.91 } else { 1.61 };
        for x in [-1.02, 1.02] {
            for z in [-0.59, 0.59] {
                self.stave([x, 0., z], [x, height + 0.28, z], [0.13, 0.109], BARK);
            }
            for y in [1.35, height] {
                self.stave([x, y, -0.76], [x, y, 0.76], [0.11; 2], CEDAR);
            }
        }
        if stacked {
            self.canoe(1.47, LAKE,false);
        }
        self.canoe(height + 0.12, OXIDE,true);
        for s in [-1., 1.] {
            let h = if stacked { 2.32 } else { 3.15 };
            let z = 1.12 + s * 0.15;
            self.stave([-s * 0.82, 0., z], [s * 0.54, h, z], [0.058; 2], BIRCH);
            self.stave(
                [s * 0.5, h - 0.05, z],
                [s * 0.87, h + 0.68, z],
                [0.128, 0.197],
                BIRCH,
            );
            self.stave(
                [s * 0.85, h + 0.64, z],
                [s * 0.97, h + 0.85, z],
                [0.197, 0.131],
                LAKE,
            );
        }
        self.flowers(-1.42, 1.34, [1., 0.66, 0.07]);
    }

    fn drying_line(&mut self) {
        let line = |x: f32| Vec3::new(x, 2.75 + 0.21 * x * x - 0.17 * x, 0.12 * x);
        for x in [-1.68, 1.68] {
            self.stave(
                [x * 0.9, 0., 0.],
                (line(x) + Vec3::Y * 0.29).to_array(),
                [0.13, 0.074],
                CEDAR,
            );
        }
        let mut left = line(-1.68);
        for i in 1..=16 {
            let right = line(-1.68 + i as f32 * 0.21);
            self.stave(left.to_array(), right.to_array(), [0.026; 2], BIRCH);
            left = right;
        }
        for (offset, length, paint) in [
            (-1.09, 1.29, OXIDE),
            (-0.11, 1.89, LAKE),
            (0.96, 1.05, BIRCH),
        ] {
            let point = |i: f32, t: f32| {
                let x = offset + (i - 2.) * 0.197;
                line(x)
                    + Vec3::new(
                        0.18 * t * t,
                        -length * t,
                        t * (0.31 + 0.128 * (i * 2.31).sin()),
                    )
            };
            for i in 0..4 {
                let i = i as f32;
                for (a, b, color) in [(0., 0.68, paint), (0.68, 0.79, IVORY), (0.79, 1., paint)] {
                    let mut fold = [point(i, a), point(i, b), point(i + 1., b), point(i + 1., a)];
                    self.face(fold, color);
                    fold.reverse();
                    self.face(fold, shade(color, 0.74));
                }
            }
        }
        for y in [0.17, 0.49] {
            self.stave([-1.33, y, 1.09], [0.84, y, 1.09], [0.154; 2], BARK);
        }
        self.flowers(1.16, 1.19, [0.813, 0.196, 0.401]);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{IVec2, UVec2};
    use crystal_render_api::{VisualSourceRegion, VisualWorldFrame};

    use super::{BENCH, GridGeometry, PLOT, TerrainMeshData};
    use crate::mesh::minnesota_streets;
    use crate::mesh::tests::{frame, source_with_tile};

    const GRID: GridGeometry = GridGeometry {
        width: 5,
        height: 4,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };

    fn plot(map: &str, x: i32, y: i32) -> VisualWorldFrame {
        let sources = (0..20)
            .map(|i| {
                let (col, row) = (i % 5, i / 5);
                if col == 4 {
                    return source_with_tile(2, 0, row as u8, 5);
                }
                let glyph = [0x1e, 0x2e, 0x2e, 0x3e][row] + (col % 2) as u16;
                source_with_tile(5, col as u8, row as u8, glyph)
            })
            .collect();
        let mut view = frame(5, 4, sources);
        view.map_id = map.into();
        view.grid_origin = IVec2::new(x, y) * 2;
        view
    }

    fn scene(view: &VisualWorldFrame) -> TerrainMeshData {
        let cells = view.tiles.iter().collect::<Vec<_>>();
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 20],
            footing_heights: vec![11.; 20],
            ..Default::default()
        };
        let mut claims = [false; 20];
        super::reserve(&mut mesh, view, &cells, &GRID, &mut claims);
        minnesota_streets::append(&mut mesh, view, &cells, &GRID);
        for (i, claimed) in claims.into_iter().enumerate() {
            assert_eq!(claimed, mesh.authored_cells[i] == Some(PLOT));
            if i % 5 == 4 {
                assert!(!claimed, "walkable approach");
            }
        }
        mesh
    }

    #[test]
    fn boundary_bench_replaces_the_drawing_but_only_occupies_the_wall_square() {
        let mut view = plot("MnBoundarySafariC00R00", 32, 26);
        for tile in &mut view.tiles {
            if tile.column < 4 {
                tile.source.metatile_id = 0x83;
                tile.source.tileset_id = "mn_boundary_safari".into();
                tile.source.tile_index = BENCH[(tile.row * 4 + tile.column) as usize];
            }
        }
        let mut mesh = scene(&view);
        assert_eq!(mesh.textured.positions.len(), 16 * 4);
        assert_eq!(mesh.solid.cutaway_ranges.len(), 1);
        assert!(!mesh.solid.positions.is_empty());
        for &[x, y, z] in &mesh.solid.positions {
            assert!((16.0..32.).contains(&x) && (16.0..32.).contains(&z) && y >= 11.);
        }
        let cells = view.tiles.iter().collect::<Vec<_>>();
        crate::mesh::new_bark::polish_world_surfaces_from_frame(
            &mut mesh,
            &view,
            &cells,
            &GRID,
            &[],
        );
        assert!(mesh.textured.positions.is_empty(), "unpainted bench floor");
        view.tiles[18].source.tile_index ^= 1;
        assert!(scene(&view).textured.positions.is_empty());
    }

    #[test]
    fn boundary_granite_portage_and_palisade_caps_keep_lower_mineral_and_exact_plots(){
        // Actual pack native 0x91, all four WALL, 16 original f0..fe glyphs:
        // [68,12] portage and [104,72] palisade normalized to Johto stock05.
        for (map,x,y) in [("MnBoundarySafariC00R02",34,6),("MnBoundarySafariC01R00",52,36)] {
            let mut view=plot(map,x,y);view.snow_ground=Some(false);let clear=scene(&view);
            view.snow_ground=Some(true);let snow=scene(&view);
            assert_eq!(clear.authored_cells,snow.authored_cells);assert_eq!(clear.footing_heights,snow.footing_heights);
            assert_eq!(clear.textured,snow.textured);
            assert_eq!(&clear.solid.positions[..32],&snow.solid.positions[..32]);
            assert_eq!(&clear.solid.colors[..32],&snow.solid.colors[..32]);
            assert!(snow.solid.positions.iter().zip(&snow.solid.colors).any(|(p,c)|p[1]>12.&&c[0]>0.8&&c[1]>0.9&&c[2]>0.95));
            assert!(snow.solid.positions.iter().all(|p|(0.0..32.).contains(&p[0])&&(0.0..32.).contains(&p[2])));
            assert_eq!(snow.solid.cutaway_ranges,[0..snow.solid.positions.len()]);
        }
    }
    #[test]
    fn native_boundary_jack_pine_and_stored_canoe_preserve_exact_plots_when_snowing(){
        for (map,x,y) in [("MnBoundarySafariC00R00",34,26),("MnBoundarySafariC01R01",40,44),("MnBoundaryWaters",26,8)] {
            let mut view=plot(map,x,y);view.snow_ground=Some(false);let clear=scene(&view);
            view.snow_ground=Some(true);let snow=scene(&view);
            assert_eq!(clear.authored_cells,snow.authored_cells);
            assert_eq!(clear.footing_heights,snow.footing_heights);
            assert_eq!(clear.textured,snow.textured);
            assert_ne!(clear.solid,snow.solid,"{map} must have a genuine seasonal form");
            assert!(snow.solid.colors.iter().any(|c|c[0]>=0.8&&c[1]>=0.9&&c[2]>=0.95));
            assert!(snow.solid.positions.iter().all(|p|(0.0..32.).contains(&p[0])&&(0.0..32.).contains(&p[2])));
            assert_eq!(snow.solid.cutaway_ranges,[0..snow.solid.positions.len()]);
            assert_eq!(snow.depth_coverage_solid_ranges,snow.solid.cutaway_ranges);
        }
    }
    #[test]
    fn boundary_landmarks_stay_on_their_plot_and_fade_together() {
        for (map, x, y) in [
            ("MnBoundarySafariC00R02", 34, 6),
            ("MnBoundarySafariC00R00", 34, 26),
            ("MnBoundarySafariC01R00", 52, 36),
            ("MnBoundarySafariC01R00", 54, 36),
            ("MnBoundarySafariC01R01", 40, 44),
            ("MnBoundarySafariC01R01", 42, 44),
            ("MnBoundaryWaters", 26, 8),
            ("MnBoundaryWaters", 50, 34),
        ] {
            let mesh = scene(&plot(map, x, y));
            assert_eq!(mesh.textured.positions.len(), 16 * 4, "{map}");
            assert_eq!(mesh.solid.cutaway_ranges.len(), 1, "{map}");
            assert_eq!(mesh.depth_coverage_solid_ranges, mesh.solid.cutaway_ranges);
            assert_eq!(mesh.solid.cutaway_ranges[0], 0..mesh.solid.positions.len());
            assert!(mesh.solid.normals.iter().flatten().all(|c| c.is_finite()));
            assert!(mesh.solid.positions.iter().any(|v| v[1] > 11. + 8. * 3.));
            for &[px, py, pz] in &mesh.solid.positions {
                assert!(
                    (0.0..32.).contains(&px) && (0.0..32.).contains(&pz) && py > 9.,
                    "spill at {map} {x},{y}: {px},{py},{pz}"
                );
            }
        }
    }

    #[test]
    fn portage_marker_keeps_both_paddles_above_the_cairn() {
        let mesh = scene(&plot("MnBoundarySafariC00R02", 34, 6));
        assert_eq!(mesh.footing_heights, [11.; 20]);
        assert!(mesh.solid.quad_count() <= 540);
        for side in [-1., 1.] {
            let tip = mesh
                .solid
                .positions
                .iter()
                .any(|&[x, y, z]| (x - 16.) * side > 9. && y > 11. + 4.3 * 8. && z > 16.);
            assert!(tip, "missing paddle at side {side}");
        }
    }

    #[test]
    fn boundary_embers_stay_low_and_keep_the_passable_square() {
        for (map, x, y) in [
            ("MnBoundarySafariC00R02", 27, 6),
            ("MnBoundarySafariC00R00", 29, 27),
            ("MnBoundarySafariC01R00", 51, 40),
            ("MnBoundarySafariC01R02", 37, 0),
        ] {
            let mut view = plot(map, x, y);
            for tile in &mut view.tiles {
                tile.source = source_with_tile(2, ((tile.column + 2) % 4) as u8, tile.row as u8, 5);
            }
            let mesh = scene(&view);
            assert!(mesh.authored_cells.iter().all(Option::is_none));
            assert!(mesh.footing_heights.iter().all(|&h| h == 11.));
            assert!(mesh.solid.cutaway_ranges.is_empty());
            assert!(
                mesh.solid
                    .uvs
                    .iter()
                    .any(|uv| uv[1] >= crate::city_lights::UV_BASE)
            );
            for &[px, py, pz] in &mesh.solid.positions {
                assert!(
                    (0.0..16.).contains(&px)
                        && (0.0..16.).contains(&pz)
                        && (11.0..12.5).contains(&py)
                );
            }
            view.tiles[1].source.tile_index = 0x14;
            assert!(scene(&view).solid.positions.is_empty());
        }
    }

    #[test]
    fn boundary_plot_requires_its_own_complete_pine_drawing() {
        let mut view = plot("MnBoundarySafariC00R02", 34, 6);
        view.grid_origin.x += 128;
        assert!(scene(&view).solid.positions.is_empty());
        view.map_id = "MnBoundarySafariC01R02".into();
        view.source_regions = [VisualSourceRegion {
            map_id: "MnBoundarySafariC00R02".into(),
            origin: IVec2::new(128, 0),
            size: UVec2::new(128, 32),
        }]
        .into();
        assert!(!scene(&view).solid.positions.is_empty());
        view.tiles[17].source.tile_index ^= 1;
        assert!(scene(&view).solid.positions.is_empty());
    }
}
