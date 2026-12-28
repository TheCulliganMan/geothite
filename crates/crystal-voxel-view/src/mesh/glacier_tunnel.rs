//! The two bends beyond the ends of Staples turn through unmapped land.
//! Carry the line into granite before either map's terrain apron runs out.

use std::f32::consts::PI;

use bevy::math::{IVec2, Vec3, Vec3Swizzles};
use crystal_render_api::glacier_line;

use super::{Building, GridGeometry, SurfaceMeshData, TerrainMeshData, block, face};

#[path = "glacier_tunnel/granite.rs"]
mod granite;
#[path = "glacier_tunnel/portal.rs"]
mod portal;

use granite::bluff;

// Mouth in Glacier Line metatiles and direction out of the bore. All four
// are beyond the playable rectangles, between Staples and the Route 15 woods.
const ENTRANCES: [(f32, f32, Vec3); 4] = [
    (30., -4.625, Vec3::Z),
    (55.52, -4.625, Vec3::Z),
    (32., -11.1, Vec3::X),
    (52., -11.26, Vec3::NEG_X),
];

const GRANITE: [f32; 3] = [0.34, 0.31, 0.27];
const COPING: [f32; 3] = [0.67, 0.57, 0.43];
const SHADE: [f32; 3] = [0.036, 0.047, 0.062];
const DECK: f32 = glacier_line::TUNNEL_HEIGHT * 4.;

fn headland(out: &mut SurfaceMeshData, east: bool, south: bool) {
    headland_weather(out,east,south,false);
}
fn headland_weather(out: &mut SurfaceMeshData, east: bool, south: bool,snow:bool) {
    let high = if east == south { 1. } else { -1. };
    // Behind the portal the rock follows the curve. The extension covers
    // the track between the two faces even on an oblique view from town.
    if south {
        let lean = if east { -1. } else { 1. };
        bluff(out, lean * 2.5, -18.5, DECK + 9.2, 6.,snow);
    }
    bluff(out, 0., -9.6, DECK + 7.8, 6.45,snow);
    bluff(out, -6.25, -3.85, DECK + 5.65 - high, 3.95,snow);
    bluff(out, 6.1, -4.7, DECK + 6.35 + high, 4.2,snow);
    bluff(out, 9.7, -1.7, DECK + 1.38, 3.64,snow);
    bluff(out, -10., -2.1, DECK + 1.14, 3.91,snow);
    granite::scree(out, high,snow);
}

// Exact four mouths delimit two sheltered bends. A centerline sample
// between the portals is sheltered even when the owner's apron is snowy.
pub(super) fn sheltered([x,z,_]:[f32;3])->bool {
    z < ENTRANCES[0].1 && (x < ENTRANCES[2].0 || x > ENTRANCES[3].0)
}

pub(super) fn append(mesh: &mut TerrainMeshData, start: IVec2, g: &GridGeometry) {
    append_weather(mesh,start,g,false);
}
pub(super) fn append_weather(mesh: &mut TerrainMeshData, start: IVec2, g: &GridGeometry, snow:bool) {
    for (x, z, forward) in ENTRANCES {
        let col = x * 4. - start.x as f32;
        let row = z * 4. - start.y as f32;
        // One owner even when two terrain workers meet inside the bore.
        if !(0. ..g.width as f32).contains(&col) || !(0. ..g.height as f32).contains(&row) {
            continue;
        }
        let origin = Vec3::new(
            g.origin_x + col * g.tile_width,
            0.,
            g.origin_z + row * g.tile_height,
        );
        let out = &mut mesh.solid;
        let first = out.positions.len();
        portal::masonry(out);
        let rock_start=out.positions.len();
        headland_weather(out,x > glacier_line::STATIONS[1][0], forward == Vec3::Z,snow);
        if snow {
            // Roof coping collects snow on its exterior horizontal faces only.
            // No snow on the ashlar face, lanterns, dark arch or lining.
            for i in first..rock_start {
                let [_,y,z]=out.positions[i];let ny=out.normals[i][1];
                if y>=DECK+5.80 && z>=-4. && ny>0.40 {
                    let weight=0.86*ny;
                    for k in 0..3 {out.colors[i][k]=out.colors[i][k]*(1.-weight)+[0.86,0.92,0.96][k]*weight;}
                }
            }

        }
        let rotate = |[x, y, z]: [f32; 3]| Vec3::Y.cross(forward) * x + Vec3::Y * y + forward * z;
        let scale = Vec3::new(g.tile_width, g.tile_height, g.tile_height);
        for p in &mut out.positions[first..] {
            *p = (origin + rotate(*p) * scale).to_array();
        }
        for n in &mut out.normals[first..] {
            *n = (rotate(*n) / scale).normalize_or_zero().to_array();
        }
        mesh.rigid_buildings.push(Building {
            vertices: first..out.positions.len(),
            doorway: origin.xz(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposed_portal_and_green_rock_have_winter_finish_without_bore_or_geometry_changes() {
        let start=IVec2::new(112,-48);let g=GridGeometry{width:120,height:32,tile_width:1.,tile_height:1.,origin_x:112.,origin_z:-48.};
        let mut c=TerrainMeshData::default();let mut s=TerrainMeshData::default();
        append_weather(&mut c,start,&g,false);append_weather(&mut s,start,&g,true);
        assert_eq!(c.solid.positions,s.solid.positions);assert_eq!(c.solid.indices,s.solid.indices);
        assert_eq!(c.solid.normals,s.solid.normals);assert_ne!(c.solid.colors,s.solid.colors);
        assert!(sheltered([30.,-5.,1.]));assert!(sheltered([55.5,-6.,1.]));
        assert!(!sheltered([30.,-4.,1.]));assert!(!sheltered([40.,-11.625,0.]));
        let dark=[0.009,0.015,0.023,1.];
        assert_eq!(c.solid.colors.iter().filter(|x|**x==dark).count(),s.solid.colors.iter().filter(|x|**x==dark).count());
    }

    #[test]
    fn cut_rock_stays_behind_the_lining_from_both_approaches() {
        for (x, _, forward) in ENTRANCES {
            let mut rock = SurfaceMeshData::default();
            headland(
                &mut rock,
                x > glacier_line::STATIONS[1][0],
                forward == Vec3::Z,
            );
            // A whole facet can cross the opening even when its corners
            // clear the rails. Check its edges at each jamb as well.
            for triangle in rock.indices.chunks_exact(3) {
                let point = |i: usize| Vec3::from(rock.positions[triangle[i] as usize]);
                for i in 0..3 {
                    let a = point(i);
                    let b = point((i + 1) % 3);
                    let clear = |p: Vec3| p.y < DECK || p.y > DECK + 4.7 || p.z <= -2.4;
                    if a.x.abs() < 2. {
                        assert!(clear(a), "rock inside bore at {a:?}");
                    }
                    for edge in [-2., 2.] {
                        if (a.x < edge) != (b.x < edge) {
                            let p = a.lerp(b, (edge - a.x) / (b.x - a.x));
                            assert!(clear(p), "rock crosses jamb at {p:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_actual_staples_bends_meet_each_arch_at_deck_height() {
        for (x, z, forward) in ENTRANCES {
            let relative = |[u, v, h]: [f32; 3]| Vec3::new(u - x, h, v - z) * 4.;
            let mut crossings = 0;
            for &[a, b] in glacier_line::path().array_windows() {
                let a = relative(a);
                let b = relative(b);
                let u = a.dot(forward);
                let v = b.dot(forward);
                if (u < 0.) == (v < 0.) {
                    continue;
                }
                let hit = a + (b - a) * (u / (u - v));
                let lateral = hit.dot(Vec3::Y.cross(forward)).abs();
                if lateral < 4. {
                    assert!(
                        (hit.y - DECK).abs() < 0.001,
                        "off grade at {x},{z}: {hit:?}"
                    );
                    // The trusses are three cells across, the opening four.
                    assert!(lateral < 0.5, "off-center at {x},{z}: {hit:?}");
                    crossings += 1;
                }
            }
            assert_eq!(crossings, 1);
        }
    }

    #[test]
    fn apron_chunks_share_one_tunnel_and_leave_walkable_land_untouched() {
        let mut mesh = TerrainMeshData::default();
        for x in 6..15 {
            for z in -4..0 {
                let start = IVec2::new(x, z) * 16;
                let grid = GridGeometry {
                    width: 16,
                    height: 16,
                    tile_width: 1.,
                    tile_height: 1.,
                    origin_x: start.x as f32,
                    origin_z: start.y as f32,
                };
                append(&mut mesh, start, &grid);
            }
        }
        assert_eq!(mesh.rigid_buildings.len(), 4);
        for &[x, _, z] in &mesh.solid.positions {
            assert!(z < -3. * 4. && (x < 34. * 4. || x > 50. * 4.));
        }
        assert!(
            mesh.solid
                .normals
                .iter()
                .all(|n| Vec3::from(*n).is_normalized())
        );
    }
}
