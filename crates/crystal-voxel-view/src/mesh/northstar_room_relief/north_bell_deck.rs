//! The North Bell is an exterior vessel using the house bank for its painted
//! source drawing. Interpret only its authenticated current deck plan as an
//! outdoor maritime silhouette; no other house room gets this treatment.
use super::*;
use super::super::SurfaceMeshData;
use bevy::prelude::IVec2;

const MAP: &str = "MnDuluthOreDeck";
const TOP: f32 = -0.09;
const WATER: f32 = -7.60;
const KEEL: f32 = -19.5;
const WATER_UV: [f32; 2] = [58000., -58000.];
const UPPER: Paint = [0.47, 0.115, 0.085];
const PLATE: Paint = [0.34, 0.075, 0.060];
const STRIPE: Paint = [0.57, 0.29, 0.19];
const BOOT: Paint = [0.072, 0.12, 0.15];
const KEEL_PAINT: Paint = [0.14, 0.075, 0.058];
const STEEL: Paint = [0.31, 0.40, 0.42];
const GALVANIZED: Paint = [0.66, 0.72, 0.70];

fn plan() -> &'static Plan {
    plans().iter().find(|p| p.map == MAP).expect("North Bell native plan")
}

fn matches_visible_source(
    frame: &VisualWorldFrame, cells: &[&VisualTile], g: &GridGeometry, mesh: &TerrainMeshData
) -> bool {
    let p = plan();
    if frame.map_id.as_ref() != MAP
        || frame.source_map_size_core_tiles.map(|s| s.to_array()) != Some([36, 14])
        || frame.source_regions.iter().any(|r| r.map_id.as_ref() != MAP)
        || cells.len() != g.width * g.height
        || mesh.authored_cells.len() != cells.len()
        || g.tile_width <= 0. || g.tile_height <= 0.
    {
        return false;
    }
    let mut sea = 0;
    let mut hull = 0;
    for (i, tile) in cells.iter().enumerate() {
        let at = frame.grid_origin + IVec2::new((i % g.width) as i32, (i / g.width) as i32);
        if at.x < 0 || at.y < 0 || at.x >= (p.width * 2) as i32 || at.y >= (p.height * 2) as i32 {
            // This is image-only padding, never proof of source ownership.
            continue;
        }
        let x = (at.x / 2) as usize;
        let z = (at.y / 2) as usize;
        let Some((block, role)) = p.cell(x, z) else { return false };
        let src = &tile.source;
        if src.tileset_id.as_ref() != p.bank
            || src.metatile_id != block
            || i32::from(src.subtile_column) != at.x.rem_euclid(4)
            || i32::from(src.subtile_row) != at.y.rem_euclid(4)
        {
            return false;
        }
        // Fully visible relief must already own the native blocked source.
        // A partial quarter may be clipped at the retained viewport edge.
        let c = x as i32 * 2 - frame.grid_origin.x;
        let r = z as i32 * 2 - frame.grid_origin.y;
        let whole = c >= 0 && r >= 0 && c + 1 < g.width as i32 && r + 1 < g.height as i32;
        if whole && matches!(role, b't' | b'z') {
            if mesh.authored_cells[i] != Some("northstar/room-relief") {
                return false;
            }
            if role == b't' { sea += 1; } else { hull += 1; }
        }
    }
    // Both a genuine lake plot and genuine hull must be witnessed. A cloned
    // map or a mismatched bank/palette never acquires an inferred ocean.
    sea >= 4 && hull >= 4
}

fn hull_cell(p: &Plan, x: i32, z: i32) -> bool {
    if x < 0 || z < 2 || x >= p.width as i32 || z >= p.height as i32 {
        return false;
    }
    // The stacks at y=0..1 are the original top-down projected funnel and
    // mast silhouettes. They do not broaden the underwater hull.
    p.cell(x as usize, z as usize)
        .is_some_and(|(_, r)| !matches!(r, b't' | b'f' | b'm'))
}

#[derive(Clone, Copy)]
struct Edge {
    a: [f32; 2],
    b: [f32; 2],
    rail: bool,
}

/// Each outward edge belongs to one authenticated source core square.
/// No deck squares are claimed, filled in the runtime, or raised.
fn outline(p: &Plan) -> Vec<Edge> {
    let mut edges = Vec::new();
    for z in 2..p.height as i32 {
        for x in 0..p.width as i32 {
            if !hull_cell(p, x, z) { continue; }
            let rail = p.role(x as usize, z as usize) == b'z';
            let (a, n) = (x as f32, z as f32);
            for (nx, nz, u, v) in [
                (x - 1, z, [a, n], [a, n + 1.]),
                (x, z + 1, [a, n + 1.], [a + 1., n + 1.]),
                (x + 1, z, [a + 1., n + 1.], [a + 1., n]),
                (x, z - 1, [a + 1., n], [a, n]),
            ] {
                if !hull_cell(p, nx, nz) { edges.push(Edge { a: u, b: v, rail }); }
            }
        }
    }
    edges
}

struct Basis {
    at: [f32; 2],
    scale: [f32; 3],
}
impl Basis {
    fn new(frame: &VisualWorldFrame, g: &GridGeometry) -> Self {
        Self {
            at: [
                g.origin_x - frame.grid_origin.x as f32 * g.tile_width,
                g.origin_z - frame.grid_origin.y as f32 * g.tile_height,
            ],
            scale: [2. * g.tile_width, g.tile_height / 8., 2. * g.tile_height],
        }
    }
    fn xyz(&self, p: [f32; 2], y: f32) -> [f32; 3] {
        [self.at[0] + p[0] * self.scale[0], y * self.scale[1], self.at[1] + p[1] * self.scale[2]]
    }
    fn box_at(&self, mesh: &mut SurfaceMeshData, a: [f32; 2], b: [f32; 2], y0: f32, y1: f32, paint: Paint) {
        let p = self.xyz(a, y0);
        let q = self.xyz(b, y1);
        architecture_box(mesh, [p[0], q[0], p[1], q[1], p[2], q[2]], paint);
    }
}

fn quad(mesh: &mut SurfaceMeshData, points: [[f32; 3]; 4], paint: Paint) {
    let p = points.map(Vec3::from_array);
    let Some(normal) = (p[1] - p[0]).cross(p[2] - p[0]).try_normalize() else { return; };
    append_solid_quad(mesh, points, normal.to_array(), [paint[0], paint[1], paint[2], 1.]);
}

/// Shapes below the deck are a continuous welded hull, following the source
/// outline and tapering inward toward the bilge and keel. Above-deck bars only
/// occur on native blocked hull cells, never on the original gangway.
fn hull(mesh: &mut SurfaceMeshData, frame: &VisualWorldFrame, g: &GridGeometry, p: &Plan) {
    let basis = Basis::new(frame, g);
    let edges = outline(p);
    // Cross section passes continuously through the actual water level. The
    // thin load-line boot surrounds red topsides without creating boxes.
    let contour = [
        (TOP, 1.0, 1.0, UPPER),
        (-0.70, 1.0, 1.0, STRIPE),
        (-1.05, 1.0, 1.0, UPPER),
        (-5.30, 0.997, 0.983, PLATE),
        (-6.85, 0.994, 0.966, BOOT),
        (-8.65, 0.987, 0.946, KEEL_PAINT),
        (-13.50, 0.973, 0.890, KEEL_PAINT),
        (KEEL, 0.925, 0.740, KEEL_PAINT),
    ];
    let ring = |at: [f32; 2], level: (f32, f32, f32, Paint)| {
        basis.xyz([18. + (at[0] - 18.) * level.1, 8. + (at[1] - 8.) * level.2], level.0)
    };
    for edge in edges {
        for band in contour.windows(2) {
            let (top, bottom) = (band[0], band[1]);
            quad(mesh, [ring(edge.a, top), ring(edge.a, bottom),
                ring(edge.b, bottom), ring(edge.b, top)], top.3);
        }

        if !edge.rail { continue; }
        // Inset the actual rail slightly toward its blocked source square.
        // The gangway at x=4..5 remains a two-square unobstructed opening.
        let inward = [edge.b[1] - edge.a[1], edge.a[0] - edge.b[0]];
        let offset = |at: [f32; 2], d: f32| [at[0] + inward[0] * d, at[1] + inward[1] * d];
        let a = offset(edge.a, 0.12);
        let b = offset(edge.b, 0.12);
        let rail_box = |mesh: &mut SurfaceMeshData, y0, y1, width: f32, paint| {
            let d = [inward[0].abs() * width, inward[1].abs() * width];
            basis.box_at(mesh, [a[0].min(b[0]) - d[0], a[1].min(b[1]) - d[1]],
                [a[0].max(b[0]) + d[0], a[1].max(b[1]) + d[1]], y0, y1, paint);
        };
        rail_box(mesh, 0.04, 0.58, 0.06, UPPER);
        rail_box(mesh, 2.1, 2.35, 0.025, STEEL);
        rail_box(mesh, 4.35, 4.72, 0.035, GALVANIZED);
        // One stanchion per source edge, avoiding coincident neighbor posts.
        // Move it a fraction along the segment so convex corners stay inside.
        let post = [a[0] + (b[0] - a[0]) * 0.08, a[1] + (b[1] - a[1]) * 0.08];
        basis.box_at(mesh, [post[0]-0.025, post[1]-0.025], [post[0]+0.025,post[1]+0.025],
            0.55, 4.35, GALVANIZED);
    }

    // Close the underside and cap immediately under the original floor. This
    // is submerged structural thickness, not a new walkable floor plane.
    let bottom = *contour.last().unwrap();
    for z in 2..p.height as i32 {
        for x in 0..p.width as i32 {
            if !hull_cell(p, x, z) { continue; }
            let (x,z) = (x as f32,z as f32);
            let v = [[x,z],[x,z+1.],[x+1.,z+1.],[x+1.,z]];
            quad(mesh, v.map(|p| ring(p, contour[0])), STEEL);
            let mut underside = v.map(|p| ring(p,bottom));
            underside.reverse();
            quad(mesh, underside, KEEL_PAINT);
        }
    }
    // Rear funnel/mast drawings project beyond the plan of the deckhouse.
    // Connect their authored bases to the real stern with steel foundation
    // brackets, without raising the adjacent sea or extending an aisle.
    for (x0, x1) in [(3.35, 5.65), (27.35, 30.65)] {
        basis.box_at(mesh, [x0, 0.55], [x1, 2.05], -4.75, -0.10, STEEL);
        for x in [x0 + 0.1, x1 - 0.18] {
            basis.box_at(mesh, [x, 0.68], [x+0.08, 2.05], -5.15, -3.8, BOOT);
        }
    }
    // Two real gangway stringers under the authored exit. They never rise
    // above its original painted 0-height walking surface.
    for x in [4.06, 5.84] {
        basis.box_at(mesh, [x, 12.0], [x+0.10, 14.0], -2.05, -0.10, STEEL);
    }
    for y in [12.16, 12.76, 13.36, 13.90] {
        basis.box_at(mesh, [4.06, y], [5.94, y+0.10], -1.8, -0.10, UPPER);
    }
}

/// One continuous open-water plane underneath the actual hull, in stable
/// native-map positions, even when the source viewport clips the bow/stern.
/// The shader uses the distinct North Bell water tag, not the house atlas or
/// inland frozen-lake mask. No water ownership/footing enters game state.
fn open_lake(mesh: &mut SurfaceMeshData, frame: &VisualWorldFrame, g: &GridGeometry, p: &Plan) {
    let basis = Basis::new(frame, g);
    let margin = 100.;
    let left = (frame.grid_origin.x as f32 * 0.5).min(0.) - margin;
    let top = (frame.grid_origin.y as f32 * 0.5).min(0.) - margin;
    let right = ((frame.grid_origin.x as f32 + g.width as f32)*0.5).max(p.width as f32)+margin;
    let south = ((frame.grid_origin.y as f32 + g.height as f32)*0.5).max(p.height as f32)+margin;
    let corners = [[left,top],[left,south],[right,south],[right,top]];
    append_quad(mesh, corners.map(|v| basis.xyz(v,WATER)), [0.,1.,0.],
        corners.map(|v| [WATER_UV[0] + v[0]*2., WATER_UV[1] + v[1]*2.]), [1.;4]);
}

pub(in crate::mesh) fn append_if_owned(
    mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, cells: &[&VisualTile], g: &GridGeometry
) -> bool {
    if !matches_visible_source(frame,cells,g,mesh) { return false; }
    let p = plan();
    // Water and steel hull are fixed scenery, not cutaway furniture; the
    // native boat deck and existing raised fittings retain their own masks.
    open_lake(&mut mesh.solid,frame,g,p);
    hull(&mut mesh.solid,frame,g,p);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::UVec2;
    use crystal_render_api::VisualTileSource;
    #[test]
    fn authenticated_deck_builds_open_superior_under_a_hull_without_new_footing() {
        let p = plan();
        let (w,h) = (p.width*2,p.height*2);
        let g = GridGeometry {width:w,height:h,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let mut tiles = (0..w*h).map(|i| {
            let (x,z) = (i%w,i/w);
            VisualTile {column:x as u32,row:z as u32,priority:false,texture:Default::default(),
                animation_frames:None,source:VisualTileSource {tileset_id:"house".into(),
                    metatile_id:p.cell(x/2,z/2).unwrap().0,
                    subtile_column:(x%4) as u8,subtile_row:(z%4) as u8,tile_index:0}}
        }).collect::<Vec<_>>();
        let mut frame = VisualWorldFrame {map_id:MAP.into(),
            source_map_size_core_tiles:Some(UVec2::new(36,14)),
            boundary_warps:[IVec2::new(4,13),IVec2::new(5,13)].into(),
            ..Default::default()};
        let mut mesh = TerrainMeshData {authored_cells:vec![None;w*h],footing_heights:vec![0.;w*h],..Default::default()};
        {
            let cells=tiles.iter().collect::<Vec<_>>();
            let plots=super::super::resolve(&frame,&cells,&g,&mut vec![false;w*h]);
            super::super::append(&mut mesh,&g,&plots,&mut vec![false;w*h]);
        }
        let source_mesh = mesh.clone();
        let start = mesh.solid.positions.len();
        assert!(append_if_owned(&mut mesh,&frame,&tiles.iter().collect::<Vec<_>>(),&g));
        assert_eq!(mesh.footing_heights,source_mesh.footing_heights);
        assert_eq!(mesh.authored_cells,source_mesh.authored_cells);
        assert_eq!(mesh.solid.cutaway_ranges,source_mesh.solid.cutaway_ranges);
        let v = &mesh.solid.positions[start..];
        assert_eq!(v[..4].iter().map(|p|p[1]).collect::<Vec<_>>(),vec![WATER;4]);
        assert!(v[0][0] < -100. && v[2][0] > w as f32*8.+100.);
        assert!(mesh.solid.uvs[start..start+4].iter().all(|u|(u[0]-WATER_UV[0]).abs()<800.));
        assert!(v.iter().any(|p|p[1] <= KEEL));
        assert!(v.iter().any(|p|p[1]>4.));
        // Gangway has structural support only; no rail, prop, footing or
        // invented step rises inside its original warp columns.
        assert!(!v.iter().any(|p|p[0]>4.*16. && p[0]<6.*16. && p[2]>=12.*16. && p[1]>0.));
        // Despite snow ground, this dedicated Superior water plane is exactly
        // the same open liquid source presentation, unlike inland ice.
        frame.snow_ground=Some(true);
        let mut snow=source_mesh.clone();
        assert!(append_if_owned(&mut snow,&frame,&tiles.iter().collect::<Vec<_>>(),&g));
        assert_eq!(snow,mesh);
        // An edited water bank or different map is not permission to invent
        // the ship and its ocean. Preserve the older fallback unchanged.
        tiles[0].source.metatile_id ^= 1;
        let mut wrong=source_mesh.clone();
        assert!(!append_if_owned(&mut wrong,&frame,&tiles.iter().collect::<Vec<_>>(),&g));
        assert_eq!(wrong,source_mesh);
    }
}
