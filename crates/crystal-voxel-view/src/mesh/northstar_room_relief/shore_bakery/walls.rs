//! The bakery's built-in cabinets form the north wall. Join their cornice
//! to the two side walls, with separate camera cutaways around the door.
use super::{
    BLUE, BUTTER, CEDAR, CREAM, DARK, GridGeometry, HONEY, IRON, JAM, Kit, LAKE, MAPLE, MINT, Paint,
    Plot, SKY, TEAL, TerrainMeshData, finish, link, plans, rim,
};
use crate::scenery_finish::ATLAS_PAINT_UV;

const SPAN: f32 = 128.;
const FIR: Paint = [0.155, 0.065, 0.033];
const PLASTER: Paint = [0.9, 0.71, 0.45];
const ENAMEL: Paint = [0.026, 0.135, 0.147];

/// Replace the sampled perimeter only for the complete authored bakery.
/// The room resolver has already checked bank, phase, size and warp exclusions.
pub(in crate::mesh) fn append(mesh: &mut TerrainMeshData, grid: &GridGeometry, plots: &[Plot]) -> bool {
    let Some(anchor) = plots.first() else {
        return false;
    };
    let plan = &plans()[anchor.plan];
    if plan.style != "shore-bakery" || (anchor.x, anchor.z) != (0, 0) {
        return false;
    }
    // Two of the 28 perimeter squares are the unclaimed exit carpet at (2..=3, 7).
    let owned = plots
        .iter()
        .filter(|p| p.x == 0 || p.x == 7 || p.z == 0 || p.z == 7)
        .filter(|p| {
            p.indices(grid.width)
                .iter()
                .all(|&i| mesh.authored_cells[i] == Some("northstar/room-relief"))
        })
        .count();
    if owned != 26 {
        return false;
    }
    let mut k = link::model(mesh, grid, &[anchor], finish(&plan.style));
    let start = k.mesh.solid.positions.len();
    let [west, _, north] = k.point([0., 0., 0.]);
    let [east, _, south] = k.point([SPAN, 0., SPAN]);
    // A slim exposed edge under the boards remains when the front is cut away.
    k.block([-4., 132., -3., -0.1, 125., 128.], FIR);
    k.block([-4., 132., -1.15, -0.1, 128., 128.35], MAPLE);
    k.block([32., 64., -2., -0.1, 128.35, 129.], HONEY);

    for (wall, plane) in [
        (Wall::West, [1., 0., west]),
        (Wall::East, [-1., 0., -east]),
        (Wall::South, [0., -1., -south]),
    ] {
        let first = k.mesh.solid.positions.len();
        wall.build(&mut k);
        let range = first..k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(range.clone());
        k.mesh.camera_wall_solid_ranges.push((range, plane));
    }

    let first = k.mesh.solid.positions.len();
    cornice(&mut k);
    let range = first..k.mesh.solid.positions.len();
    k.mesh.solid.cutaway_ranges.push(range.clone());
    k.mesh.camera_wall_solid_ranges.push((range, [0., 1., north]));
    k.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
    true
}

// A single crown across the pantry, window and striped awning. Its projecting
// brackets land on the window mullions, clear of the two pendant cords.
fn cornice(k: &mut Kit<'_>) {
    k.block([0., SPAN, 30.7, 31.25, 1., 10.45], CEDAR);
    k.block([0., SPAN, 31.25, 31.65, 1., 10.95], MAPLE);
    k.block([0., SPAN, 30.75, 31.22, 10.45, 10.82], HONEY);
    k.block([0., SPAN, 28.4, 30.7, 10.4, 10.65], FIR);
    k.block([0., SPAN, 28.4, 28.85, 10.65, 10.92], MAPLE);
    for x in [1.5, 32., 48., 64., 80., 96., 126.5] {
        k.block([x - 1.45, x + 1.45, 29., 31.25, 10.65, 11.55], CEDAR);
        k.block([x - 0.65, x + 0.65, 29.35, 30.65, 11.55, 11.8], HONEY);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wall {
    West,
    East,
    South,
}

impl Wall {
    // Local axes run along the wall, up, then inward. Recess the panels
    // outside the shop footprint so even the one-tile clerk aisle stays open.
    fn block(self, k: &mut Kit<'_>, b: [f32; 6], paint: Paint) {
        let [a, b, y0, y1, back, front] = b;
        let bounds = match self {
            Self::West => [back, front, y0, y1, a, b],
            Self::East => [SPAN - front, SPAN - back, y0, y1, a, b],
            Self::South => [a, b, y0, y1, SPAN - front, SPAN - back],
        };
        k.block(bounds, paint);
    }

    fn build(self, k: &mut Kit<'_>) {
        for i in 0..4 {
            if self == Self::South && i == 1 {
                continue;
            }
            let a = if i == 0 && self != Self::South {
                1.
            } else {
                i as f32 * 32.
            };
            let b = (i + 1) as f32 * 32.;
            let left = a + 1.65;
            let right = b - 1.65;
            self.panel(k, a, b);
            match (self, i) {
                (Self::West, 1) => self.hearth(k, left, right),
                (Self::West, 2) | (Self::East, 1 | 3) | (Self::South, 0 | 3) => {
                    self.window(k, left, right);
                }
                _ => self.plaster(k, left, right),
            }
        }
        // Set the door jambs against the carpet, outside the opening.
        let posts = match self {
            Self::South => [1.5, 30.5, 65.5, 96., 126.5],
            _ => [2.5, 32., 64., 96., 126.5],
        };
        for u in posts {
            self.post(k, u);
        }
        match self {
            Self::West => self.print(k, 111.5, CREAM, &BLUEBERRIES),
            Self::East => self.print(k, 80., ENAMEL, &PIE_BOARD),
            Self::South => {}
        }
        if self != Self::South {
            self.sconce(k, 64.);
            self.sconce(k, 96.);
        }
    }

    fn panel(self, k: &mut Kit<'_>, a: f32, b: f32) {
        self.block(k, [a, b, 0., 28.6, -4., -2.], FIR);
        self.block(k, [a, b, 0., 1.75, -2., 0.], DARK);
        self.block(k, [a, b, 1.75, 9., -2., -0.85], ENAMEL);
        for i in 0..4 {
            let step = (b - a) / 4.;
            let u = a + step * i as f32;
            self.block(k, [u + 0.2, u + step - 0.2, 2., 8.7, -0.85, -0.5], TEAL);
            self.block(k, [u + 0.3, u + 0.7, 2., 8.7, -0.5, -0.4], MINT);
        }
        self.block(k, [a, b, 9., 10.4, -2., 0.], MAPLE);
        self.block(k, [a, b, 10.4, 10.8, -2., 0.2], HONEY);
        self.block(k, [a, b, 27.4, 28.6, -2., 0.1], CEDAR);
        self.block(k, [a, b, 28.6, 30.7, -4., 0.45], FIR);
        self.block(k, [a, b, 30.7, 31.25, -4.2, 0.55], HONEY);
        self.block(k, [a, b, 31.25, 31.65, -4.35, 0.8], MAPLE);
    }

    fn post(self, k: &mut Kit<'_>, u: f32) {
        self.block(k, [u - 1.5, u + 1.5, 0., 28.5, -1.9, 0.45], CEDAR);
        self.block(k, [u - 1., u + 1., 2., 27., 0.45, 0.68], MAPLE);
        self.block(k, [u - 1.5, u + 1.5, 0., 2., 0.45, 0.81], FIR);
        self.block(k, [u - 1.5, u + 1.5, 2., 2.6, 0.68, 0.88], HONEY);
        self.block(k, [u - 1.5, u + 1.5, 27., 30.65, 0.45, 1.12], MAPLE);
        self.block(k, [u - 1.5, u + 1.5, 31.65, 32.1, -4.4, 0.85], CEDAR);
        self.block(k, [u - 0.6, u + 0.6, 32.1, 32.26, -2.4, -1.15], HONEY);
    }

    fn plaster(self, k: &mut Kit<'_>, a: f32, b: f32) {
        self.block(k, [a, b, 10.8, 27.4, -2., -1.42], PLASTER);
        self.block(k, [a, b, 25.6, 26.2, -1.42, -1.2], HONEY);
        self.block(k, [a, b, 24.9, 25.6, -1.42, -1.2], JAM);
    }

    // Small relief prints on the plaster. Use the same chunky shapes and
    // limited paint palette as the berry and pie icons at the counter.
    fn print(self, k: &mut Kit<'_>, u: f32, paper: Paint, art: &[&str; 9]) {
        self.block(k, [u - 9., u + 9., 12., 24., -1.42, -0.68], FIR);
        self.block(k, [u - 8.5, u + 8.5, 12.5, 23.5, -0.68, -0.52], HONEY);
        self.block(k, [u - 8., u + 8., 13., 23., -0.52, -0.42], paper);
        for (row, line) in art.iter().enumerate() {
            let y = 21.5 - row as f32;
            let mut x = u - 7.5;
            for run in line.as_bytes().chunk_by(|a, b| a == b) {
                let end = x + run.len() as f32;
                let color = match run[0] {
                    b'b' => Some(BLUE),
                    b's' => Some(SKY),
                    b'm' => Some(MINT),
                    b't' => Some(TEAL),
                    b'w' => Some(CREAM),
                    b'g' => Some(BUTTER),
                    _ => None,
                };
                if let Some(color) = color {
                    self.block(k, [x, end, y, y + 1., -0.42, -0.32], color);
                }
                x = end;
            }
        }
    }

    fn hearth(self, k: &mut Kit<'_>, a: f32, b: f32) {
        self.block(k, [a, b, 10.8, 27.4, -2., -1.48], PLASTER);
        let brick = [CEDAR, [0.49, 0.13, 0.064], [0.57, 0.19, 0.09]];
        for row in 0..6 {
            let y = 10.9 + row as f32 * 2.75;
            for col in 0..5 {
                let x = a + (col as f32 - (row % 2) as f32 * 0.5) * 7.25;
                if x < b {
                    self.block(
                        k,
                        [x.max(a) + 0.1, (x + 7.25).min(b) - 0.1, y, y + 2.48, -1.48, -0.5],
                        brick[(row + col) % 3],
                    );
                }
            }
        }
    }

    fn window(self, k: &mut Kit<'_>, a: f32, b: f32) {
        // Lake, sky and small reflected waves sit behind projecting sashes.
        self.block(k, [a, b, 11., 18., -2., -1.65], LAKE);
        self.block(k, [a, b, 18., 19.25, -2., -1.65], BUTTER);
        self.block(k, [a, b, 19.25, 27., -2., -1.65], SKY);
        for i in 0..6 {
            let u = a + 1.5 + 4.5 * i as f32;
            let y = 13.4 + ((i + 1) % 3) as f32 * 1.25;
            self.block(k, [u, u + 2.75, y, y + 0.38, -1.65, -1.52], SKY);
        }
        self.block(k, [a, b, 10.8, 12., -2., 0.6], FIR);
        self.block(k, [a, b, 12., 12.5, -1.5, 0.85], MAPLE);
        self.block(k, [a, b, 22., 22.65, -1.65, -0.74], FIR);
        for u in [a, (a + b) * 0.5 - 0.6, b - 1.2] {
            self.block(k, [u, u + 1.2, 12.5, 26.6, -1.65, -0.15], FIR);
            self.block(k, [u, u + 0.5, 12.5, 26.6, -0.15, 0.06], MAPLE);
        }
        // A short scalloped shade echoes the striped pie case at the back.
        for i in 0..8 {
            let step = (b - a) / 8.;
            let u = a + step * i as f32;
            let color = if i % 2 == 0 { JAM } else { CREAM };
            self.block(k, [u, u + step, 24.5, 27.35, -0.12, 0.69], color);
            self.block(k, [u + 0.4, u + step - 0.4, 23.7, 24.5, 0.12, 0.69], color);
        }
    }

    fn sconce(self, k: &mut Kit<'_>, u: f32) {
        let x = if self == Self::West { 3.1 } else { SPAN - 3.1 };
        self.block(k, [u - 0.7, u + 0.7, 21., 26., 0.68, 1.34], IRON);
        self.block(k, [u - 0.4, u + 0.4, 24.5, 25.4, 1.34, 3.5], HONEY);
        k.ring(
            [x, u],
            &[
                (0.1, 17.8, FIR),
                (1.7, 18.5, HONEY),
                (1.7, 19., BUTTER),
                (1.94, 21.7, CREAM),
                (1.8, 22.4, HONEY),
                (2.55, 22.9, TEAL),
                (2.55, 23.45, TEAL),
                (0.6, 24.5, IRON),
                (0., 24.5, IRON),
            ],
        );
        rim(k, x, 24.5, u, 0.63, 1.2, HONEY);
    }
}

const BLUEBERRIES: [&str; 9] = [
    "         mmmtt ",
    "  mmmm  mmttt  ",
    "   ttttttt     ",
    "    bb t bbb   ",
    "   bsbb bssbb  ",
    "   bbbb bbbbb  ",
    "    bbsbbb b   ",
    "     bbsbb     ",
    "      bbb      ",
];

const PIE_BOARD: [&str; 9] = [
    "  w  w         ",
    " w  w    www  g",
    "  w  w         ",
    "  gggg   wwww g",
    " gwggwg        ",
    "gggggggg ww   g",
    " w    w        ",
    "  wwww   wwww g",
    "               ",
];
