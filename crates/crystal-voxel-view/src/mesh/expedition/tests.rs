use bevy::prelude::{IVec2, Vec3};
use serde_json::Value;

use super::{GridGeometry, Model, Site, TerrainMeshData, append, sculpt, sheet};
use crate::mesh::tests::{frame, source_with_tile};

fn section(
    map: &str,
    bank: &str,
    id: u16,
    q: u8,
    glyphs: [u16; 4],
    taken: Option<usize>,
) -> TerrainMeshData {
    let origin = IVec2::new(8 + 2 * i32::from(q % 2), 12 + 2 * i32::from(q / 2));
    section_at(map, bank, id, q, glyphs, taken, origin)
}

fn section_at(
    map: &str,
    bank: &str,
    id: u16,
    q: u8,
    glyphs: [u16; 4],
    taken: Option<usize>,
    origin: IVec2,
) -> TerrainMeshData {
    let grid = GridGeometry {
        width: 2,
        height: 2,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 7.,
        origin_z: -15.,
    };
    let mut view = frame(
        2,
        2,
        glyphs
            .into_iter()
            .enumerate()
            .map(|(i, glyph)| {
                let mut tile = source_with_tile(
                    id,
                    2 * (q % 2) + (i % 2) as u8,
                    2 * (q / 2) + (i / 2) as u8,
                    glyph,
                );
                tile.tileset_id = bank.into();
                tile
            })
            .collect(),
    );
    view.map_id = map.into();
    view.grid_origin = origin;
    let mut mesh = TerrainMeshData {
        authored_cells: vec![None; 4],
        footing_heights: vec![3.; 4],
        ..Default::default()
    };
    let mut reserved = [false; 4];
    if let Some(i) = taken {
        reserved[i] = true;
    }
    let mut claimed = [false; 4];
    append(
        &mut mesh,
        &view,
        &view.tiles.iter().collect::<Vec<_>>(),
        &grid,
        &mut claimed,
        &reserved,
    );
    assert_eq!(mesh.footing_heights, [3.; 4]);
    assert!(claimed.iter().all(|&c| c == claimed[0]));
    assert!(
        mesh.authored_cells
            .iter()
            .all(|v| v.is_some() == claimed[0])
    );
    for part in [&mesh.solid, &mesh.textured] {
        assert!(part.positions.iter().flatten().all(|v| v.is_finite()));
        assert!(
            part.normals
                .iter()
                .all(|&p| Vec3::from_array(p).is_normalized())
        );
        assert!(part.uvs.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
        assert_eq!(part.positions.len() * 3, part.indices.len() * 2);
    }
    mesh
}

#[test]
fn mill_clues_stay_inside_one_square_and_require_the_complete_drawing() {
    for (id, first, column) in [(0x91, 0xeb, 8), (0x92, 0xef, 84)] {
        let origin = IVec2::new(column, 20);
        let glyphs = [first, first + 1, first + 2, first + 3];
        let clue = |at, q, glyphs, occupied| {
            section_at(
                "MnGrandRapids",
                super::mill::ATLAS,
                id,
                q,
                glyphs,
                occupied,
                at,
            )
        };
        let mesh = clue(origin, 0, glyphs, None);
        assert!(mesh.solid.positions.len() > 200);
        assert_eq!(!mesh.solid.cutaway_ranges.is_empty(), id == 0x91);
        for &[x, y, z] in &mesh.solid.positions {
            assert!((7.0..=23.0).contains(&x) && (-15.0..=1.0).contains(&z));
            assert!((-0.001..=19.0).contains(&y));
        }
        for i in 0..4 {
            let mut changed = glyphs;
            changed[i] = 0;
            assert!(clue(origin, 0, changed, None).solid.positions.is_empty());
            assert!(clue(origin, 0, glyphs, Some(i)).solid.positions.is_empty());
        }
        assert!(
            clue(origin + IVec2::X * 2, 0, glyphs, None)
                .solid
                .positions
                .is_empty()
        );
        for q in 1..=3 {
            assert!(clue(origin, q, glyphs, None).solid.positions.is_empty());
        }
    }
}

#[test]
fn furniture_yields_whole_squares_to_other_owners_and_floor() {
    let harbor = |q, taken| {
        section(
            "MnDuluthHarborWorkshop",
            "mn_echo_harbor",
            0x4c,
            q,
            [0; 4],
            taken,
        )
    };
    assert!(harbor(0, None).solid.positions.len() > 150);
    assert!(harbor(1, None).solid.positions.is_empty());
    for i in 0..4 {
        assert!(harbor(0, Some(i)).solid.positions.is_empty());
    }
    assert!(
        section("MnWinona", "mn_echo_harbor", 0x4c, 0, [0; 4], None)
            .solid
            .positions
            .is_empty()
    );
}

#[test]
fn readings_require_all_four_glyphs_and_keep_one_uv_cell_per_face() {
    let bay = |last| {
        section(
            "MnRochesterFossilLab",
            "mn_echo_fossil",
            4,
            2,
            [3, 4, 19, last],
            None,
        )
    };
    assert!(bay(19).solid.positions.is_empty());
    let lab = bay(20);
    assert_eq!(lab.textured.uvs.len(), 16);
    for quad in lab.textured.uvs.as_chunks::<4>().0 {
        for dim in 0..2 {
            assert!(quad.iter().all(|p| p[dim] <= 0.5) || quad.iter().all(|p| p[dim] >= 0.5));
        }
    }
    let water = section(
        "MnLeagueRoom4",
        "mn_ely_portage",
        0x42,
        1,
        [240, 241, 242, 243],
        None,
    );
    assert!(water.solid.positions.is_empty());
    let partial = section(
        "MnLeagueRoom4",
        "mn_ely_portage",
        0x42,
        1,
        [164, 165, 167, 166],
        None,
    );
    assert!(partial.solid.positions.is_empty());
}

#[test]
fn ely_lodge_exhibits_cover_the_four_chambers() {
    let plans: Value = serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/revisions/ely-lodge-v01/plans.json"
    ))
    .expect("Ely source drawings");
    let mut model = Model::default();
    for room in [
        "MnLeagueRoom1",
        "MnLeagueRoom2",
        "MnLeagueRoom3",
        "MnLeagueRoom4",
    ] {
        let atlas = sheet(room).expect("known chamber");
        for drawing in plans[room]["tiles"]
            .as_object()
            .expect("tile definitions")
            .values()
        {
            let glyph = drawing["start"].as_u64().expect("first glyph") as u16;
            if drawing["footing"] != "WALL" || glyph >= 240 {
                continue;
            }
            model.faces.clear();
            sculpt(
                &mut model,
                Site {
                    atlas,
                    id: 0x40,
                    q: 0,
                    x: 0,
                    z: 0,
                    glyph,
                },
            );
            assert!(!model.faces.is_empty(), "{room} {glyph}");
            for face in &model.faces {
                let [a, b, c, _] = face.points.map(Vec3::from_array);
                assert!((b - a).cross(c - a).length() > 0.0001, "{room} {glyph}");
            }
        }
    }
}
