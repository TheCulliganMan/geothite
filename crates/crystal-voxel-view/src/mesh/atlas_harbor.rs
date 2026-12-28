//! Lake Superior's harbor skyline. Permanent boats stay beyond the buoy
//! courses. The animated fleet handles navigable water and actor clearance.

mod canal;

use bevy::prelude::{IVec2, UVec2};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, atlas_art, outdoor_water};

const DULUTH: &str = "MnDuluth";
const MARAIS: &str = "MnGrandMarais";
const NORTH_SHORE: UVec2 = UVec2::new(40, 38);
// The extended city's published source extent, in 16px movement squares.
const CITY: UVec2 = UVec2::new(128, 92);

fn city(frame: &VisualWorldFrame) -> bool {
    frame.map_id.as_ref() == DULUTH && frame.source_map_size_core_tiles == Some(CITY)
}

fn marais(frame: &VisualWorldFrame) -> bool {
    frame.map_id.as_ref() == MARAIS && frame.source_map_size_core_tiles == Some(NORTH_SHORE)
}

// The western side of the Grand Marais basin belongs to Route 11. Its
// water crosses the camera crop and the town boundary as one lake.
pub(super) fn superior(map: &str) -> bool {
    matches!(map, DULUTH | MARAIS) || crate::minnesota::chunk(map) == Some("MnR11")
}

fn lake_view(frame: &VisualWorldFrame) -> bool {
    city(frame) || marais(frame) || crate::minnesota::chunk(&frame.map_id) == Some("MnR11")
}

// Four 8px float glyphs occupy each blocked square of the course. Mark
// the centre line at intervals while leaving the bed and support of every
// original glyph in the buoy mesher. Match the outer boundaries only.
pub(super) fn channel_marker(
    mesh: &mut super::SurfaceMeshData,
    map: &str,
    cell: IVec2,
    corner: [f32; 3],
    grid: &GridGeometry,
) -> bool {
    let [x, z] = (cell / 2).to_array();
    let along = match (map, x, z) {
        (MARAIS, 0..=39, 37) | (MARAIS, 0, 36) | (DULUTH, 0..=127, 91) => x,
        (MARAIS, 39, 14..=36) | (DULUTH, 127, 16..=90) | (DULUTH, 0, 66..=90) => z,
        _ => return false,
    };
    if cell.x % 2 != 0 || cell.y % 2 != 0 || along % 7 != 5 {
        return true;
    }
    let [west, water, north] = corner;
    atlas_art::append(
        mesh,
        "buoy",
        [west + grid.tile_width, water, north + grid.tile_height],
        [
            1.58 * grid.tile_width,
            1.58 * grid.tile_height,
            1.58 * grid.tile_height,
        ],
        0.,
    )
}

fn point(frame: &VisualWorldFrame, tile: &VisualTile) -> IVec2 {
    frame.grid_origin + IVec2::new(tile.column as i32, tile.row as i32)
}

// The south buoy line spans the whole city. The eastern one starts at
// movement row 16 below the hill. Keep the forest above it and west of town.
fn offshore(x: i32, z: i32) -> bool {
    (x >= 0 && z >= 184) || (x >= 256 && z >= 32)
}

fn donor(frame: &VisualWorldFrame) -> Option<&VisualTile> {
    let size = frame.source_map_size_core_tiles?;
    frame.tiles.iter().find(|tile| {
        let p = point(frame, tile);
        p.x >= 0
            && p.x < size.x as i32 * 2
            && p.y >= 0
            && p.y < size.y as i32 * 2
            && !tile.priority
            && crate::cave_water::live_outdoor_water(tile, &frame.map_id)
    })
}

// A painted 16px water detail can supply its own static image to the
// compositor. Keep the exact native $14 geometry and borrow the lake's
// authenticated animation family only for those recessed water cells.
fn painted_water(tile: &VisualTile, map: &str) -> bool {
    tile.source.tile_index == 0x14
        && crate::cave_water::standing_water_source(&tile.source)
        && !crate::cave_water::live_outdoor_water(tile, map)
}

/// The original border metatile repeats a forest on all four sides. Continue
/// the live lake only on synthetic padding beyond the two marine boundaries.
/// This private mesher frame leaves collision, actor support and atlas slots
/// on the host frame intact.
pub(crate) fn expand_lake(frame: &VisualWorldFrame) -> Option<VisualWorldFrame> {
    let duluth = city(frame);
    if !lake_view(frame) {
        return None;
    }
    let water = donor(frame)?;
    let mut lake = None;
    for (i, tile) in frame.tiles.iter().enumerate() {
        let p = point(frame, tile);
        let forest = duluth
            && offshore(p.x, p.y)
            && tile.source.metatile_id == 0x05
            && matches!(
                tile.source.tileset_id.as_ref(),
                "johto_modern" | "mn_duluth_expanded"
            );
        if !forest && !painted_water(tile, &frame.map_id) {
            continue;
        }
        let owner = frame.scenery_map_at(tile.column, tile.row);
        if !superior(owner) || (forest && owner != DULUTH) {
            continue;
        }
        let target = &mut lake.get_or_insert_with(|| frame.clone()).tiles[i];
        if forest {
            target.source = water.source.clone();
            target.source.subtile_column = tile.source.subtile_column;
            target.source.subtile_row = tile.source.subtile_row;
            target.priority = water.priority;
        }
        target.texture = water.texture.clone();
        target.animation_frames = water.animation_frames.clone();
    }
    lake
}

/// Use the donor's *real* host atlas swatch in both the padding and the
/// horizon apron. The water shader phases the ripples in world space.
fn sample_lake(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    water: &VisualTile,
    grid: &GridGeometry,
    level: f32,
) {
    let (u0, u1, v0, v1) = grid.uv(water.column as usize, water.row as usize);
    let center = [(u0 + u1) * 0.5, (v0 + v1) * 0.5];
    let mut lake = vec![false; grid.width * grid.height];
    for tile in &frame.tiles {
        if crate::cave_water::live_outdoor_water(tile, &frame.map_id)
            && superior(frame.source_map_at(tile.column, tile.row))
        {
            lake[tile.row as usize * grid.width + tile.column as usize] = true;
        }
    }
    if !lake.contains(&true) {
        return;
    }
    // Select whole faces by their atlas centre. The buoy line shares its
    // last pair of vertices with the first row of the synthetic lake.
    let surface = &mut mesh.textured;
    for (face, uv) in surface
        .positions
        .chunks_exact(4)
        .zip(surface.uvs.chunks_exact_mut(4))
    {
        if face.iter().any(|p| (p[1] - level).abs() > 0.001) {
            continue;
        }
        let u = (uv[0][0] + uv[2][0]) * 0.5;
        let v = (uv[0][1] + uv[2][1]) * 0.5;
        if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
            continue;
        }
        let x = (u * grid.width as f32) as usize;
        let z = (v * grid.height as f32) as usize;
        if lake[z * grid.width + x] {
            uv.fill(center);
        }
    }
}

// Source-space centres and uniform sizes in movement squares. The approach
// piers leave a channel for the tender. The ore carrier runs north along the
// outer breakwater so the whole bow clears the eastern playable edge.
#[derive(Clone, Copy)]
struct Landmark {
    key: &'static str,
    x: f32,
    z: f32,
    size: f32,
    yaw: f32,
}

impl Landmark {
    fn append(self, surface: &mut SurfaceMeshData, base: [f32; 3], scale: [f32; 3]) -> bool {
        // Sample the wind direction once at the mooring in movement squares.
        // A cropped terrain rebuild changes the local base, never this phase.
        // Only these two hulls are entirely pigment, including the rigging.
        let phase = if matches!(self.key, "skiff" | "sailboat") {
            1. + (self.x * 0.58 - self.z * 0.46).rem_euclid(std::f32::consts::TAU)
        } else {
            0.
        };
        atlas_art::append_with_phase(surface, self.key, base, scale, self.yaw, phase)
    }
}

const fn berth(key: &'static str, x: f32, z: f32, size: f32, yaw: f32) -> Landmark {
    Landmark {
        key,
        x,
        z,
        size,
        yaw,
    }
}

// The southern fishing dock faces the town from its own granite breakwater.
// Leave the centre of the channel open below the keeper's porch. Creature
// sightings belong to the regional roster, never the static scenery.
const GRAND_MARAIS: &[Landmark] = &[
    berth("sailboat", 7.4, 40.7, 1.26, 0.4),
    berth("cutter", 24.4, 40.84, 0.93, 1.57),
    berth("pier", 26.35, 40.71, 1., 0.),
    berth("skiff", 28.07, 40.62, 1.09, -1.39),
    berth("boulders", 25.74, 43.08, 1.11, 0.16),
    berth("boulders", 27.21, 43.25, 1.47, -0.21),
    berth("boulders", 28.95, 43.02, 1.42, 0.39),
    berth("boulders", 30.43, 42.44, 1.16, 0.61),
    berth("boulders", 31.57, 41.69, 0.94, 0.28),
    berth("boulders", 32.43, 41.27, 0.58, 0.5),
    // A second small landing along the east-facing boardwalk.
    berth("sailboat", 42.15, 19.56, 1.09, -0.29),
    berth("pier", 42.58, 21.76, 0.97, std::f32::consts::FRAC_PI_2),
    berth("skiff", 42.42, 23.27, 0.99, 0.14),
    berth("boulders", 44.98, 21.58, 1.29, 1.14),
    berth("boulders", 45.19, 23.1, 1.25, 1.31),
    berth("boulders", 44.88, 24.82, 1.06, 1.58),
    berth("boulders", 44.26, 25.94, 0.79, 0.86),
    berth("sailboat", 42.35, 32.47, 1.26, 1.21),
];

const BRIDGE: Landmark = berth("liftBridge", 119., 98., 1.03, 0.);
const HARBOR: &[Landmark] = &[
    BRIDGE,
    Landmark {
        key: "lighthouse",
        x: 111.2,
        z: 94.,
        size: 0.76,
        yaw: 2.5,
    },
    Landmark {
        key: "cutter",
        x: 120.5,
        z: 94.3,
        size: 0.82,
        yaw: 1.18,
    },
    Landmark {
        key: "laker",
        x: 131.,
        z: 87.5,
        size: 1.45,
        yaw: 1.36,
    },
    Landmark {
        key: "sailboat",
        x: 130.8,
        z: 39.4,
        size: 1.28,
        yaw: 1.03,
    },
    Landmark {
        key: "cutter",
        x: 18.,
        z: 94.2,
        size: 1.08,
        yaw: -0.24,
    },
    Landmark {
        key: "sailboat",
        x: 95.,
        z: 94.5,
        size: 1.12,
        yaw: -0.45,
    },
];

// Give the beacon a granite point which continues along the western approach.
// Each cluster extends below the waterline. The eastern spur ends well before
// the ore carrier's northern transit.
const BREAKWATERS: &[[f32; 4]] = &[
    [109.5, 93.9, 1.34, 0.43],
    [108.9, 95.2, 1.52, -0.67],
    [109.4, 96.4, 0.95, 0.14],
    [109.2, 97.6, 1.76, 1.24],
    [109.4, 99., 2.31, -0.16],
    [109.8, 100.8, 1.17, 0.61],
    [127.6, 97.2, 1.56, 0.46],
    [128.6, 98.1, 2.17, 0.29],
    [129.3, 99.3, 1.29, -0.32],
];

fn landmarks() -> impl Iterator<Item = Landmark> {
    let rocks = BREAKWATERS.iter().map(|&[x, z, size, yaw]| Landmark {
        key: "boulders",
        x,
        z,
        size,
        yaw,
    });
    HARBOR.iter().copied().chain(rocks)
}

pub(super) fn append(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, grid: &GridGeometry) {
    if !lake_view(frame) {
        return;
    }
    let Some(water) = donor(frame) else {
        return;
    };
    let level = outdoor_water::level(grid.tile_height);
    sample_lake(mesh, frame, water, grid, level);
    if marais(frame) {
        append_fleet(mesh, frame, grid, GRAND_MARAIS.iter().copied());
        granite_sill(mesh, frame, grid, level);
    } else if city(frame) {
        append_fleet(mesh, frame, grid, landmarks());
    }
}

// The first half of each shore metatile is a sloping bank. Seat the
// boulders at its toe, one movement square out from the dry paving.
// Keep the launch west of the light and the timber quay clear.
// A survey-fixed breakwater stone or pier acquires a thin powder shelf
// only on its existing dry upward faces. No additional shoreline collision,
// water or floating vessel is covered. Inset the edge for a natural melt lip.
fn fixed_powder(surface:&mut SurfaceMeshData,first:usize,key:&str,water:f32,unit:f32){
    let min_normal=match key {"boulders"=>0.55,"pier"=>0.82,_=>return};
    let end=surface.positions.len();
    for i in (first..end).step_by(4){
        if i+4>end||surface.normals[i][1]<min_normal
            ||surface.positions[i..i+4].iter().any(|p|p[1]<water+0.12*unit)
            ||surface.uvs[i..i+4].iter().any(|uv|*uv!=crate::scenery_finish::ATLAS_PAINT_UV){continue;}
        let mut points:[[f32;3];4]=surface.positions[i..i+4].try_into().unwrap();
        let normal=surface.normals[i];
        let center=[points.iter().map(|p|p[0]).sum::<f32>()*0.25,points.iter().map(|p|p[1]).sum::<f32>()*0.25,points.iter().map(|p|p[2]).sum::<f32>()*0.25];
        let inset=if key=="boulders"{0.94}else{0.98};
        for p in &mut points {for axis in 0..3{p[axis]=center[axis]+(p[axis]-center[axis])*inset;}
            p[1]+=0.018*unit;}
        let grain=((center[0]/unit*0.37+center[2]/unit*0.61).sin()+1.)*0.5;
        let snow=[0.86+grain*0.06,0.92+grain*0.045,0.97,1.];
        super::append_quad_colors(surface,points,normal,[crate::scenery_finish::ATLAS_PAINT_UV;4],[snow;4]);
    }
}

// The imported Duluth beacon's actual lantern roof is the authored
// Pigment geometry in local Y 6.62..7.40. Glow glazing ends at 6.446
// and its finial begins above 7.50. Only these sloped roof faces acquire
// snow: neither the glass, signal light, white/red tower nor wet base.
fn lighthouse_powder(surface:&mut SurfaceMeshData,first:usize,base:f32,scale:f32){
    let end=surface.positions.len();
    for i in (first..end).step_by(4){
        if i+4>end||surface.normals[i][1]<0.45
            ||surface.positions[i..i+4].iter().any(|p|!(6.60..=7.43).contains(&((p[1]-base)/scale)))
            ||surface.uvs[i..i+4].iter().any(|uv|*uv!=crate::scenery_finish::ATLAS_PAINT_UV){continue;}
        let mut points:[[f32;3];4]=surface.positions[i..i+4].try_into().unwrap();
        let normal=surface.normals[i];
        for p in &mut points{p[1]+=0.016*scale;}
        let ripple=((points[0][0]/scale*2.1+points[0][2]/scale*3.2).sin()+1.)*0.5;
        let snow=[0.87+ripple*0.07,0.93+ripple*0.04,0.98,1.];
        super::append_quad_colors(surface,points,normal,[crate::scenery_finish::ATLAS_PAINT_UV;4],[snow;4]);
    }
}

fn granite_sill(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    grid: &GridGeometry,
    level: f32,
) {
    let groups = [
        (14.05, 30.0, 0.90, 1.17, 0.03),
        (15.43, 30.0, 0.97, 1.32, -0.09),
        (16.77, 30.0, 0.81, 1.02, 0.09),
        (17.78, 30.0, 0.68, 0.74, -0.07),
        (24.66, 30.0, 0.78, 0.85, 0.08),
        (25.66, 30.0, 0.69, 1.03, -0.12),
        (26.48, 32.0, 0.77, 0.82, 0.11),
        (27.84, 32.0, 0.85, 0.62, -0.16),
        (29.28, 32.0, 0.97, 0.94, 0.04),
        (30.63, 32.0, 0.75, 0.66, 0.13),
        (32.11, 32.0, 0.99, 0.72, -0.09),
        (33.39, 32.0, 0.72, 0.84, 0.07),
    ];
    for (x, z, width, rise, yaw) in groups {
        let u = x * 2. - frame.grid_origin.x as f32;
        let v = (z + 1.) * 2. - frame.grid_origin.y as f32;
        if u < 0. || v < 1. || u >= grid.width as f32 || v >= grid.height as f32 {
            continue;
        }
        if frame.source_map_at(u as u32, v as u32 - 1) != MARAIS {
            continue;
        }
        let base = [
            grid.origin_x + u * grid.tile_width,
            level,
            grid.origin_z + (v - 0.08) * grid.tile_height,
        ];
        let first=mesh.solid.positions.len();
        atlas_art::append(
            &mut mesh.solid,
            "boulders",
            base,
            [
                2. * width * grid.tile_width,
                2. * rise * grid.tile_height,
                1.18 * grid.tile_height,
            ],
            yaw,
        );
        if crate::minnesota::frame_snow_cover(frame,MARAIS,[x*2.,(z+1.)*2.])>=0.5 {
            fixed_powder(&mut mesh.solid,first,"boulders",level,grid.tile_height);
        }
    }
}

fn append_fleet(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    grid: &GridGeometry,
    sites: impl Iterator<Item = Landmark>,
) {
    let level = outdoor_water::level(grid.tile_height);
    let mut quay = false;
    for site in sites {
        let x = site.x * 2. - frame.grid_origin.x as f32;
        let z = site.z * 2. - frame.grid_origin.y as f32;
        if x < 0. || x >= grid.width as f32 || z < 0. || z >= grid.height as f32 {
            continue;
        }
        // A different map version or connection can keep the old border.
        // Publish a landmark only when the lake actually reaches its anchor.
        let (col, row) = (x as u32, z as u32);
        let at = |t: &&VisualTile| t.column == col && t.row == row;
        let tile = frame
            .tiles
            .get(row as usize * grid.width + col as usize)
            .filter(at)
            .or_else(|| frame.tiles.iter().find(at));
        if frame.source_map_at(col, row) != frame.map_id.as_ref()
            || !tile.is_some_and(|t| crate::cave_water::live_outdoor_water(t, &frame.map_id))
        {
            continue;
        }
        let freeboard = match site.key {
            "pier" => 0.78 * grid.tile_height,
            "lighthouse" => 2. * canal::QUAY_HEIGHT * grid.tile_height,
            _ => 0.,
        };
        let base = [
            grid.origin_x + x * grid.tile_width,
            level + freeboard,
            grid.origin_z + z * grid.tile_height,
        ];
        let width = site.size * 2. * grid.tile_width;
        let height = site.size * 2. * grid.tile_height;
        // The lighthouse may enter a crop before the bridge. Keep its
        // foundation present in both cases, always at the same world phase.
        if !quay && matches!(site.key, "liftBridge" | "lighthouse") {
            let center = [
                grid.origin_x + (2. * BRIDGE.x - frame.grid_origin.x as f32) * grid.tile_width,
                level,
                grid.origin_z + (2. * BRIDGE.z - frame.grid_origin.y as f32) * grid.tile_height,
            ];
            let snow=crate::minnesota::frame_snow_cover(frame,DULUTH,[2.*BRIDGE.x,2.*BRIDGE.z])>=0.5;
            canal::append(&mut mesh.solid,center,grid,snow);
            quay = true;
        }
        let first=mesh.solid.positions.len();
        if site.append(&mut mesh.solid, base, [width, height, height])
            && crate::minnesota::frame_snow_cover(frame,&frame.map_id,[site.x*2.,site.z*2.])>=0.5 {
            if site.key=="lighthouse" {lighthouse_powder(&mut mesh.solid,first,base[1],height);}
            else {fixed_powder(&mut mesh.solid,first,site.key,level,grid.tile_height);}
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{Handle, Image};
    use crystal_render_api::VisualTileSource;

    use super::*;

    #[test]
    fn exact_duluth_lighthouse_roof_snow_keeps_glazing_finial_and_native_geometry(){
        let base=[0.,3.,0.];let scale=16.;let mut clear=SurfaceMeshData::default();
        assert!(atlas_art::append(&mut clear,"lighthouse",base,[scale;3],0.6));
        let mut snow=clear.clone();let n=clear.positions.len();
        lighthouse_powder(&mut snow,0,base[1],scale);
        assert!(snow.positions.len()>n);
        assert_eq!(&snow.positions[..n],clear.positions.as_slice());
        assert_eq!(&snow.uvs[..n],clear.uvs.as_slice());
        assert_eq!(&snow.colors[..n],clear.colors.as_slice());
        assert!(snow.positions[n..].iter().all(|p|(6.60..7.47).contains(&((p[1]-base[1])/scale))));
        assert!(snow.uvs[n..].iter().all(|uv|*uv==crate::scenery_finish::ATLAS_PAINT_UV));
        let original_max=clear.positions.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max);
        assert_eq!(snow.positions.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max),original_max);
    }
    #[test]
    fn fixed_harbor_powder_preserves_original_rock_pier_and_waterline_geometry(){
        for key in ["boulders","pier"] {
            let mut clear=SurfaceMeshData::default();
            assert!(atlas_art::append(&mut clear,key,[0.,-2.,0.],[16.;3],0.));
            let mut snow=clear.clone();let n=clear.positions.len();
            fixed_powder(&mut snow,0,key,-2.,8.);
            assert!(snow.positions.len()>n,"{key} must collect an actual dry cap");
            assert_eq!(&snow.positions[..n],clear.positions.as_slice());
            assert_eq!(&snow.colors[..n],clear.colors.as_slice());
            assert!(snow.positions[n..].iter().all(|p|p[1]>-2.+0.12*8.));
            assert!(snow.normals[n..].iter().all(|p|p[1]>=0.55));
            let extent=|axis:usize|clear.positions.iter().fold([f32::INFINITY,f32::NEG_INFINITY],|r,p|[r[0].min(p[axis]),r[1].max(p[axis])]);
            for axis in [0,2]{let [lo,hi]=extent(axis);assert!(snow.positions[n..].iter().all(|p|p[axis]>=lo&&p[axis]<=hi));}
        }
        for key in ["skiff","sailboat","cutter","laker","liftBridge","lighthouse"]{
            let mut mesh=SurfaceMeshData::default();assert!(atlas_art::append(&mut mesh,key,[0.;3],[16.;3],0.));
            let before=mesh.clone();fixed_powder(&mut mesh,0,key,-2.,8.);assert_eq!(mesh,before);
        }
    }
    #[test]
    fn actual_marais_granite_sill_keeps_every_submerged_vertex_in_snow(){
        let mut frame=VisualWorldFrame{map_id:MARAIS.into(),grid_origin:IVec2::new(24,56),snow_ground:Some(false),..Default::default()};
        let grid=GridGeometry{width:48,height:16,tile_width:8.,tile_height:8.,origin_x:192.,origin_z:448.};
        let mut clear=TerrainMeshData::default();granite_sill(&mut clear,&frame,&grid,-2.);
        frame.snow_ground=Some(true);let mut snow=TerrainMeshData::default();granite_sill(&mut snow,&frame,&grid,-2.);
        let submerged=|m:&TerrainMeshData|m.solid.positions.iter().zip(&m.solid.colors).filter(|(p,_)|p[1]<=-2.).map(|(p,c)|(*p,*c)).collect::<Vec<_>>();
        assert_eq!(submerged(&clear),submerged(&snow));assert!(snow.solid.positions.len()>clear.solid.positions.len());
        assert_eq!(clear.footing_heights,snow.footing_heights);assert_eq!(clear.textured,snow.textured);
    }
    #[test]
    fn armor_stones_straddle_the_bank_but_clear_surf_centers() {
        let frame = VisualWorldFrame {
            map_id: MARAIS.into(),
            grid_origin: IVec2::new(24, 56),
            ..Default::default()
        };
        let grid = GridGeometry {
            width: 48,
            height: 16,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 192.,
            origin_z: 448.,
        };
        let mut mesh = TerrainMeshData::default();
        granite_sill(&mut mesh, &frame, &grid, -2.);
        let points = &mesh.solid.positions;
        for &[_, _, z] in points {
            let z = z / 16.;
            assert!((30.5..31.5).contains(&z) || (32.5..33.5).contains(&z));
        }
        for row in [31., 33.] {
            let at_bank = |p: &&[f32; 3]| (p[2] / 16. - row).abs() < 0.5;
            assert!(points.iter().filter(at_bank).any(|p| p[1] < -2.));
            assert!(points.iter().filter(at_bank).any(|p| p[1] > 3.));
        }
    }

    #[test]
    fn published_trees_and_buoys_remain_intact_while_padding_borrows_live_water() {
        let tree = |row| VisualTile {
            column: 0,
            row,
            texture: Handle::<Image>::default(),
            priority: false,
            animation_frames: None,
            source: VisualTileSource {
                tileset_id: "johto_modern".into(),
                metatile_id: 5,
                tile_index: 0x1e,
                subtile_column: 0,
                subtile_row: 0,
            },
        };
        let mut water = tree(0);
        water.source.metatile_id = 0x39;
        water.source.tile_index = 0x14;
        let next = Handle::Uuid(
            bevy::asset::uuid::Uuid::from_u128(93276),
            std::marker::PhantomData,
        );
        water.animation_frames = Some(vec![water.texture.clone(), next].into());
        let mut buoy = tree(2);
        buoy.source.metatile_id = 0x39;
        buoy.source.tile_index = 0x58;
        let mut view = VisualWorldFrame {
            map_id: DULUTH.into(),
            source_map_size_core_tiles: Some(CITY),
            grid_origin: IVec2::new(224, 180),
            grid_size: UVec2::new(1, 5),
            tiles: vec![water, tree(1), buoy, tree(3), tree(4)],
            ..Default::default()
        };
        let lake = expand_lake(&view).expect("Duluth has animated water and a southern border");
        assert_eq!(&lake.tiles[..4], &view.tiles[..4]);
        assert_eq!(view.tiles[4], tree(4));
        assert!(crate::cave_water::live_outdoor_water(
            &lake.tiles[4],
            DULUTH
        ));
        let grid = GridGeometry {
            width: 1,
            height: 5,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = TerrainMeshData::default();
        for row in [3, 4] {
            super::super::append_top(
                &mut mesh.textured,
                grid.bounds(0, row).into(),
                -2.,
                grid.uv(0, row),
            );
        }
        let before = mesh.textured.uvs.clone();
        sample_lake(&mut mesh, &lake, &view.tiles[0], &grid, -2.);
        assert_eq!(&mesh.textured.uvs[..4], &before[..4]);
        assert_eq!(&mesh.textured.uvs[4..], &[[0.5, 0.1]; 4]);
        view.source_map_size_core_tiles = None;
        assert!(expand_lake(&view).is_none());
        view.source_map_size_core_tiles = Some(CITY);
        view.tiles[0].animation_frames = None;
        assert!(expand_lake(&view).is_none());
    }

    #[test]
    fn superior_heave_is_rigid_and_stays_inside_the_waterline() {
        let mut phases = Vec::new();
        for site in landmarks().chain(GRAND_MARAIS.iter().copied()) {
            let mut fixed = SurfaceMeshData::default();
            let mut placed = SurfaceMeshData::default();
            let scale = [16. * site.size; 3];
            assert!(atlas_art::append(
                &mut fixed, site.key, [0.; 3], scale, site.yaw
            ));
            assert!(site.append(&mut placed, [0.; 3], scale));
            if !matches!(site.key, "skiff" | "sailboat") {
                assert_eq!(fixed, placed, "{} must stay fixed", site.key);
                continue;
            }
            let phase = placed.uvs[0][1];
            assert!(phase > 0. && !phases.contains(&phase));
            phases.push(phase);
            for uv in &mut fixed.uvs {
                assert_eq!(*uv, crate::scenery_finish::ATLAS_PAINT_UV);
                uv[1] = phase;
            }
            assert_eq!(placed, fixed, "{} changed beyond its phase", site.key);
            let mut cropped = SurfaceMeshData::default();
            assert!(site.append(&mut cropped, [24., -2., 48.], scale));
            assert_eq!(placed.uvs, cropped.uvs);
            // The two wave amplitudes in grass_vertex.wesl are fractions of
            // an 8px tile. Neither extreme crosses a ring of the painted hull.
            let travel = (0.036 + 0.011) * 8.;
            let points = &placed.positions;
            assert!(points.iter().any(|p| p[1] < -travel));
            assert!(points.iter().any(|p| p[1] > travel));
            assert!(points.iter().all(|p| p[1].abs() > travel), "{}", site.key);
        }
        assert_eq!(phases.len(), 7);
    }

    #[test]
    fn transformed_models_clear_all_walking_and_surf_squares() {
        let mut surface = SurfaceMeshData::default();
        let duluth = landmarks().map(|site| (site, CITY));
        let marais = GRAND_MARAIS.iter().copied().map(|site| (site, NORTH_SHORE));
        for (site, size) in duluth.chain(marais) {
            assert!(
                matches!(
                    site.key,
                    "liftBridge"
                        | "lighthouse"
                        | "pier"
                        | "boulders"
                        | "cutter"
                        | "sailboat"
                        | "skiff"
                        | "laker"
                        | "buoy"
                ),
                "only structures, rocks and marine equipment belong in the harbor mesh: {}",
                site.key
            );
            let first = surface.positions.len();
            assert!(
                atlas_art::append(
                    &mut surface,
                    site.key,
                    [site.x, 0., site.z],
                    [site.size; 3],
                    site.yaw
                ),
                "required model {}",
                site.key
            );
            let points = &surface.positions[first..];
            assert!(!points.is_empty());
            assert!(
                points.iter().all(|p| p[0] >= size.x as f32)
                    || points.iter().all(|p| p[2] >= size.y as f32),
                "{} overlaps a playable tile",
                site.key
            );
        }
    }
}
