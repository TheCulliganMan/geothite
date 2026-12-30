//! The two shore houses and field station on Artist Point. The shop and
//! clinic use the same lane clearances in the main street placement path.

use super::street_model::Front;
use super::{Facade, Style};
use crate::model_storage::include_model;

static STUDIO: Front = Front::new(
    include_model!("models/northstar_furnishings/paintbox.glb"),
    [64., 64.],
)
.heated(&[[14.286, 48.736, 49.713]]);

static BOATHOUSE: Front = Front::new(
    include_model!("models/northstar_furnishings/leeshore.glb"),
    [64., 64.],
)
.heated(&[[14.893, 45.371, 46.872]]);

static FIELD: Front = Front::new(
    include_model!("models/northstar_furnishings/pointstation.glb"),
    [96., 64.],
);

pub(super) fn select(door: [i32; 2], site: Facade) -> Option<&'static Front> {
    match (door, site.style, site.width, site.height, site.roof_rows, site.door) {
        ([6, 7], Style::Timber, 12, 8, 4, 4) => Some(&FIELD),
        ([9, 15], Style::Timber, 8, 8, 4, 2) => Some(&STUDIO),
        ([27, 15], Style::Harbor, 8, 8, 4, 2) => Some(&BOATHOUSE),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{IVec2, Vec2, Vec3};
    use crystal_render_api::VisualWorldFrame;

    use crate::interior_cutaway::CutawayUniform;
    use crate::mesh::TerrainMeshData;
    use crate::mesh::minnesota_architecture::tests as architecture;
    use crate::mesh::tests as fixture;

    fn drawing<const N: usize>(courses: &[[u16; N]], [x, y]: [i32; 2]) -> VisualWorldFrame {
        let width = N * 4;
        let height = courses.len() * 4;
        let door = if N == 3 { 4 } else { 2 };
        let glyphs = if courses[0][0] == 0x22 {
            [[0x27, 0x28], [0x29, 0x2a]]
        } else {
            [[0x37, 0x38], [0x39, 0x3a]]
        };
        let mut sources = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let glyph = if y >= height - 2 && (door..door + 2).contains(&x) {
                    glyphs[y + 2 - height][x - door]
                } else {
                    0x06
                };
                sources.push(fixture::source_with_tile(
                    courses[y / 4][x / 4],
                    (x % 4) as u8,
                    (y % 4) as u8,
                    glyph,
                ));
            }
        }
        let mut frame = fixture::frame(width as u32, height as u32, sources);
        frame.map_id = "MnGrandMarais".into();
        frame.grid_origin = IVec2::new(2 * x - door as i32, 2 * y + 2 - height as i32);
        frame
    }

    fn check_lot(frame: &VisualWorldFrame) -> TerrainMeshData {
        let (mesh, claimed) = architecture::render(frame, &vec![false; frame.tiles.len()]);
        assert!(claimed.into_iter().all(|c| c));
        assert_eq!(mesh.rigid_buildings.len(), 1);
        let building = &mesh.rigid_buildings[0];
        assert_eq!(mesh.coverage_fade_ranges, [building.vertices.clone()]);
        if let [panel] = mesh.rigid_paint.as_slice() {
            assert_eq!(mesh.cutaway_links.len(), 1);
            assert_eq!(panel.doorway, building.doorway);
        } else {
            assert!(mesh.rigid_paint.is_empty() && mesh.cutaway_links.is_empty());
        }
        assert!(mesh.solid.uvs.iter().any(|uv| {
            uv[0] == crate::scenery_finish::ATLAS_LIGHT_UV[0]
                || crate::scenery_finish::town_glass_coordinates(*uv).is_some()
        }));
        // The nearest legal step is eight world units beyond each lot edge.
        // Check the real reveal radius throughout a pass beside or behind it.
        let player = CutawayUniform::for_player(Vec3::ZERO, 16.).expect("standard player");
        let margin = player.bottom_radius.w - 8.;
        let end = frame.grid_size.as_vec2() * 8. - Vec2::splat(32. + margin);
        for (surface, coverage) in [
            (&mesh.solid, &mesh.depth_coverage_solid_ranges),
            (&mesh.textured, &mesh.depth_coverage_textured_ranges),
        ] {
            assert_eq!(&surface.cutaway_ranges, coverage);
            if coverage.is_empty() {
                assert!(mesh.rigid_paint.is_empty());
                continue;
            }
            assert_eq!(coverage.len(), 1);
            for &[x, _, z] in &surface.positions[coverage[0].clone()] {
                assert!((-32. + margin..=end.x).contains(&x), "side intrusion {x}");
                assert!(
                    (-32. + margin..=end.y).contains(&z),
                    "rear or front intrusion {z}"
                );
            }
            for &[a, b, c] in surface.indices.as_chunks::<3>().0 {
                let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(surface.positions[i as usize]));
                // atlas_art packs a single triangle as [A, B, C, A] in the
                // terrain quad stream. Only its second triangle is padding.
                if a % 4 == 0 && b == a + 2 && c == a + 3 && p == r {
                    continue;
                }
                let normal = Vec3::from_array(surface.normals[a as usize]);
                assert!(
                    (q - p).cross(r - p).dot(normal) > 0.,
                    "inverted face at {p:?}"
                );
            }
        }
        mesh
    }

    #[test]
    fn port_clinic_clears_the_back_lane_and_lights_the_doorway() {
        let frame = drawing(&[[0x18, 0x19], [0x1a, 0x1b]], [15, 9]);
        let (mesh, claimed) = architecture::render(&frame, &[false; 64]);
        assert!(claimed.into_iter().all(|cell| cell));
        assert_eq!(mesh.rigid_buildings.len(), 1);
        let facade = &mesh.rigid_buildings[0];
        assert_eq!(facade.doorway, Vec2::new(-8., 24.));
        assert!(mesh.cutaway_links.is_empty());
        let player = CutawayUniform::for_player(Vec3::ZERO, 16.).expect("standard player");
        let margin = player.bottom_radius.w - 8.;
        for &[x, _, z] in &mesh.solid.positions[facade.vertices.clone()] {
            assert!(x.abs().max(z.abs()) <= 32. - margin);
        }
        assert!(crate::city_lights::collect(&mesh.solid).iter().any(|light| {
            light.direction.truncate() == Vec3::Z
                && light.position.x < facade.doorway.x - 8.
                && light.position.z > facade.doorway.y
        }));
    }

    #[test]
    fn marais_houses_clear_the_back_lane_and_only_the_market_carries_a_painted_gate() {
        for frame in [
            drawing(&[[0x18, 0x1f, 0x19], [0x1c, 0x77, 0x1e]], [6, 7]),
            drawing(&[[0x18, 0x19], [0x1a, 0x17]], [21, 9]),
            drawing(&[[0x22, 0x23], [0x28, 0x29]], [9, 15]),
            drawing(&[[0x18, 0x19], [0x16, 0x1e]], [27, 15]),
        ] {
            let mesh = check_lot(&frame);
            let market = frame.grid_origin == IVec2::new(40, 12);
            assert_eq!(mesh.textured.positions.len(), if market { 8 } else { 0 });
            assert!(mesh.solid.positions.len() > 8_000, "missing waterfront model");
            let x = if frame.grid_size.x == 12 { 8. } else { -8. };
            assert_eq!(mesh.rigid_buildings[0].doorway, Vec2::new(x, 24.));
        }
    }
}
