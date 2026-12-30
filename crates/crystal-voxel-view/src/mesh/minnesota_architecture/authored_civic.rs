//! Individually authored whole source-matched civic institutions.
//! Unlike a generic textured facade, their doors, roofs, glazing and
//! lettering are physical geometry. The original native threshold
//! remains the sole owner of every gameplay warp.
use super::{
    Facade, Style,
    south_districts::mobility_authored::{self, Asset},
};
use crate::mesh::{GridGeometry, TerrainMeshData};
use bevy::prelude::{Vec2, Vec3};

fn select(owner: &str, door: [i32; 2], site: Facade) -> Option<Asset> {
    let signature = (
        site.style,
        site.width,
        site.height,
        site.door,
        site.roof_rows,
    );
    match (owner, door, signature) {
        ("MnStPaul", [8, 7], (Style::Civic, 28, 12, 12, 4)) => Some(Asset::Depot),
        ("MnMinneapolis", [10, 21], (Style::Mill, 20, 16, 8, 4)) => Some(Asset::Foundry),
        ("MnRochester", [23, 9], (Style::Timber, 8, 8, 2, 4)) => Some(Asset::Fossil),
        ("MnMinneapolis", [22, 9], (Style::Mill, 20, 16, 8, 4)) => Some(Asset::Millstone),
        ("MnStPaul", [40, 11], (Style::Civic, 16, 8, 4, 4)) => Some(Asset::Capitol),
        _ => None,
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    owner: &str,
    door: [i32; 2],
    site: Facade,
) -> bool {
    let Some(asset) = select(owner, door, site) else {
        return false;
    };
    let (west, _, _, _) = grid.bounds(site.left, site.top);
    let (x, _, z, south) = grid.bounds(site.left + site.door + 1, site.top + site.height - 1);
    let snowy =
        crate::minnesota::snow_at(mesh.snow_ground, owner, door.map(|v| v as f32 * 2. + 1.)) >= 0.5;
    let start = mesh.solid.positions.len();
    if !mobility_authored::append(asset, &mut mesh.solid, grid, west, south, snowy) {
        return false;
    }
    if asset == Asset::Capitol {
        super::super::capitol_mall::flags(
            &mut mesh.solid,
            Vec3::new(west, 0., south),
            Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height),
        );
    }
    let range = start..mesh.solid.positions.len();
    mesh.solid.cutaway_ranges.push(range.clone());
    mesh.depth_coverage_solid_ranges.push(range.clone());
    mesh.rigid_buildings
        .push(super::super::rigid_buildings::Building {
            vertices: range,
            doorway: Vec2::new(x, z),
        });
    super::super::mark_authored_rect(
        mesh,
        grid,
        [site.left, site.top, site.width, site.height],
        "northstar/authored-civic",
    );
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn civic_matching_requires_the_real_drawing_and_door() {
        for (owner, door, style, width, height, offset, asset) in [
            ("MnStPaul", [8, 7], Style::Civic, 28, 12, 12, Asset::Depot),
            (
                "MnMinneapolis",
                [10, 21],
                Style::Mill,
                20,
                16,
                8,
                Asset::Foundry,
            ),
            (
                "MnRochester",
                [23, 9],
                Style::Timber,
                8,
                8,
                2,
                Asset::Fossil,
            ),
            (
                "MnMinneapolis",
                [22, 9],
                Style::Mill,
                20,
                16,
                8,
                Asset::Millstone,
            ),
            ("MnStPaul", [40, 11], Style::Civic, 16, 8, 4, Asset::Capitol),
        ] {
            let site = Facade {
                left: 0,
                top: 0,
                width,
                height,
                roof_rows: 4,
                door: offset,
                double: false,
                west_sign: false,
                style,
            };
            assert_eq!(select(owner, door, site), Some(asset));
            assert_eq!(select(owner, [door[0] + 1, door[1]], site), None);
            assert_eq!(
                select(
                    owner,
                    door,
                    Facade {
                        height: height - 2,
                        ..site
                    }
                ),
                None
            );
        }
    }

    #[test]
    fn exact_civic_native_courses_claim_the_entire_lot_without_pasted_fronts() {
        use super::super::tests::render;
        use super::super::{Block, J, K, M, R};
        use crate::mesh::tests as fixture;
        use bevy::prelude::IVec2;
        let cases: [(&str, [i32; 2], usize, &[&[Block]]); 5] = [
            (
                "MnStPaul",
                [8, 7],
                12,
                &[
                    &[
                        K(0x20),
                        K(0x54),
                        K(0x54),
                        K(0x54),
                        K(0x54),
                        K(0x54),
                        K(0x21),
                    ],
                    &[
                        K(0x68),
                        K(0x7f),
                        R(0x87),
                        R(0x88),
                        K(0x7f),
                        K(0x7f),
                        K(0x69),
                    ],
                    &[
                        K(0x37),
                        K(0x7d),
                        R(0x89),
                        R(0x8a),
                        R(0x8b),
                        K(0x7d),
                        K(0x7e),
                    ],
                ],
            ),
            (
                "MnMinneapolis",
                [10, 21],
                8,
                &[
                    &[K(0x20), K(0x0d), K(0x0d), K(0x0d), K(0x21)],
                    &[K(0x68), K(0x7f), K(0x7f), K(0x7f), K(0x69)],
                    &[K(0x68), K(0x7f), K(0x7f), K(0x7f), K(0x69)],
                    &[K(0x37), K(0x7d), K(0x3a), K(0x7d), K(0x7e)],
                ],
            ),
            (
                "MnRochester",
                [23, 9],
                2,
                &[&[M(0x18), M(0x19)], &[M(0x16), M(0x1e)]],
            ),
            (
                "MnMinneapolis",
                [22, 9],
                8,
                &[
                    &[K(0x20), K(0x0d), K(0x0d), K(0x0d), K(0x21)],
                    &[K(0x68), K(0x7f), K(0x7f), K(0x7f), K(0x69)],
                    &[K(0x68), K(0x7f), K(0x7f), K(0x7f), K(0x69)],
                    &[K(0x37), K(0x7d), K(0x3a), K(0x7d), K(0x7e)],
                ],
            ),
            (
                "MnStPaul",
                [40, 11],
                4,
                &[
                    &[K(0x20), K(0x54), K(0x54), K(0x21)],
                    &[K(0x37), K(0x3a), K(0x7d), K(0x7e)],
                ],
            ),
        ];
        for (owner, address, offset, courses) in cases {
            let width = courses[0].len() * 4;
            let height = courses.len() * 4;
            let mut sources = Vec::new();
            for row in 0..height + 4 {
                for col in 0..width {
                    let block = if row < height {
                        courses[row / 4][col / 4]
                    } else {
                        J(1)
                    };
                    let (family, id) = match block {
                        J(id) => ("johto", id),
                        K(id) => ("kanto", id),
                        M(id) => ("johto_modern", id),
                        R(id) => (
                            if owner == "MnStPaul" {
                                "kanto_glacier_rail"
                            } else {
                                "mn_minneapolis_city"
                            },
                            id,
                        ),
                    };
                    let index =
                        if row >= height - 2 && row < height && (offset..offset + 2).contains(&col)
                        {
                            [0x37, 0x38, 0x39, 0x3a][(row - (height - 2)) * 2 + col - offset]
                        } else {
                            0
                        };
                    let mut source =
                        fixture::source_with_tile(id, (col % 4) as u8, (row % 4) as u8, index);
                    source.tileset_id = family.into();
                    sources.push(source);
                }
            }
            let mut frame = fixture::frame(width as u32, (height + 4) as u32, sources);
            frame.map_id = owner.into();
            frame.grid_origin = IVec2::new(
                address[0] * 2 - offset as i32,
                address[1] * 2 - (height as i32 - 2),
            );
            let (mesh, claimed) = render(&frame, &vec![false; width * (height + 4)]);
            assert_eq!(
                claimed.iter().filter(|b| **b).count(),
                width * height,
                "{owner}"
            );
            assert!(
                mesh.authored_cells[..width * height]
                    .iter()
                    .all(|v| *v == Some("northstar/authored-civic")),
                "{owner}"
            );
            assert!(
                mesh.rigid_paint.is_empty() && mesh.cutaway_links.is_empty(),
                "{owner}"
            );
            assert!(
                mesh.rigid_buildings
                    .last()
                    .expect("solid civic reveal")
                    .vertices
                    .len()
                    > 1000
            );
        }
    }
}
