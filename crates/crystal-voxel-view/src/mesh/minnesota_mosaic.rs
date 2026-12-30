//! Flush mosaics centered on public walks. Each piece of stone owns
//! part of the original ground plane and receives the same ground shading.
use super::{
    GridGeometry, GroundMaterial, SurfaceMeshData, append_quad_colors, face_bounds,
    ground_blend::GroundBlend,
};
use crystal_render_api::VisualWorldFrame;

#[path = "minnesota_mosaic/campus.rs"]
pub(in crate::mesh) mod campus;
#[path = "minnesota_mosaic/compass.rs"]
mod compass;

type Color = [f32; 3];

const JADE: Color = [0.054, 0.251, 0.236];
const BLUE: Color = [0.062, 0.166, 0.265];
const RUSSET: Color = [0.534, 0.16, 0.068];

#[derive(Clone, Copy)]
enum Emblem {
    Star,
    Compass,
    Water,
    Bloom,
}

#[derive(Clone, Copy)]
pub(in crate::mesh) struct Inlay {
    center: [i32; 2],
    emblem: Emblem,
    field: Color,
    rim: Color,
    paving: Color,
}

impl Inlay {
    pub(super) fn for_map(owner: &str) -> Option<Self> {
        use Emblem::{Bloom, Compass, Star, Water};
        // Local eight-pixel grid intersections below the station, mill,
        // portico, research hall and harbor entrances respectively.
        let (center, emblem, field, rim, paving) = match owner {
            "MnWinona" => ([23, 14], Compass, JADE, RUSSET, [0.712, 0.538, 0.339]),
            "MnDetroitLakes" => ([23, 14], Compass, BLUE, JADE, [0.717, 0.582, 0.345]),
            // The return warp lies on the grade change. Center the compass
            // on the level east apron, clear of the stair and door seams.
            "MnStCloud" => ([79, 15], Compass, RUSSET, BLUE, [0.565, 0.452, 0.446]),
            "MnMinneapolis" => ([45, 22], Water, BLUE, RUSSET, [0.54, 0.357, 0.248]),
            "MnStPaul" => ([82, 26], Star, JADE, BLUE, [0.76, 0.663, 0.497]),
            "MnRochester" => ([47, 22], Bloom, JADE, BLUE, [0.68, 0.63, 0.54]),
            "MnDuluth" => ([145, 86], Star, BLUE, JADE, [0.442, 0.481, 0.509]),
            _ => return None,
        };
        Some(Self {
            center,
            emblem,
            field,
            rim,
            paving,
        })
    }

    pub(super) fn append(
        self,
        mesh: &mut SurfaceMeshData,
        positions: [[f32; 3]; 4],
        grid: &GridGeometry,
        origin: [i32; 2],
        blend: &GroundBlend,
        material: GroundMaterial,
    ) -> bool {
        let masonry = |m| matches!(m, GroundMaterial::Path | GroundMaterial::Pavers);
        if !masonry(material) || positions.iter().any(|p| p[1].abs() > 0.001) {
            return false;
        }
        let [w, e, n, s] = face_bounds(&positions);
        let dx =
            ((w - grid.origin_x) / grid.tile_width).round() as i32 + origin[0] - self.center[0];
        let dz =
            ((n - grid.origin_z) / grid.tile_height).round() as i32 + origin[1] - self.center[1];
        if !(-2..2).contains(&dx) || !(-2..2).contains(&dz) {
            return false;
        }
        // A changed approach, e.g. a patch of lawn or a partial frame,
        // must never leave a fraction of the circular motif.
        for j in -2..2 {
            for i in -2..2 {
                let x = w + (0.5 + (i - dx) as f32) * grid.tile_width;
                let z = n + (0.5 + (j - dz) as f32) * grid.tile_height;
                if !blend.material_at([x, 0., z], grid).is_some_and(masonry) {
                    return false;
                }
            }
        }
        self.section(mesh, [w, e, n, s], dx, dz);
        true
    }

    /// One section of the park or Exchange compass. The caller owns the
    /// ground plane and validates the source drawing before placing it.
    pub(in crate::mesh) fn compass_section(
        mesh: &mut SurfaceMeshData,
        bounds: [f32; 4],
        dx: i32,
        dz: i32,
        snowy: bool,
    ) {
        let first = mesh.colors.len();
        Self {
            center: [0, 0],
            emblem: Emblem::Compass,
            field: JADE,
            rim: [0.64, 0.34, 0.12],
            paving: [0.72, 0.70, 0.61],
        }
        .section(mesh, bounds, dx, dz);
        if snowy {
            for color in &mut mesh.colors[first..] {
                for (c, frost) in color[..3].iter_mut().zip([0.75, 0.84, 0.90]) {
                    *c = *c * 0.74 + frost * 0.26;
                }
            }
        }
    }

    fn section(self, mesh: &mut SurfaceMeshData, bounds: [f32; 4], dx: i32, dz: i32) {
        compass::append(mesh, bounds, [dx, dz], self);
    }
}

// St Paul's walk is a native two-course brick drawing. It never enters
// GroundBlend. Only the brick finisher can authenticate all sixteen faces.
pub(in super::super) fn brick_inlay(
    frame: &VisualWorldFrame,
    grid: &GridGeometry,
    indices: &[usize; 16],
    mesh: &mut SurfaceMeshData,
) -> bool {
    let x = (indices[0] % grid.width) as u32;
    let y = (indices[0] / grid.width) as u32;
    let owner = frame.scenery_map_at(x, y);
    let Some(inlay) = Inlay::for_map(owner) else {
        return false;
    };
    let origin = frame.scenery_grid_origin_at(x, y);
    if [origin.x + x as i32 + 2, origin.y + y as i32 + 2] != inlay.center
        || indices.iter().any(|i| {
            let col = (i % grid.width) as u32;
            let row = (i / grid.width) as u32;
            frame.scenery_map_at(col, row) != owner
                || frame.scenery_grid_origin_at(col, row) != origin
        })
    {
        return false;
    }
    for (offset, &i) in indices.iter().enumerate() {
        let bounds = grid.bounds(i % grid.width, i / grid.width);
        inlay.section(
            mesh,
            bounds.into(),
            (offset % 4) as i32 - 2,
            (offset / 4) as i32 - 2,
        );
    }
    true
}

#[cfg(test)]
mod tests {
    use super::{GridGeometry, GroundBlend, GroundMaterial, Inlay, SurfaceMeshData};

    #[test]
    fn station_mosaic_follows_the_owner_and_keeps_the_walking_plane() {
        let mut grid = GridGeometry {
            width: 4,
            height: 4,
            origin_x: 0.,
            origin_z: 0.,
            tile_width: 8.,
            tile_height: 8.,
        };
        let mut materials = [Some(GroundMaterial::Path); 16];
        let station = Inlay::for_map("MnWinona").expect("station");
        let render = |grid: &GridGeometry, materials: &[_], origin| {
            let blend = GroundBlend::new(materials, grid);
            let mut mesh = SurfaceMeshData::default();
            for row in 0..4 {
                for col in 0..4 {
                    let (w, e, n, s) = grid.bounds(col, row);
                    station.append(
                        &mut mesh,
                        [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
                        grid,
                        origin,
                        &blend,
                        GroundMaterial::Path,
                    );
                }
            }
            mesh
        };
        let mesh = render(&grid, &materials, [21, 12]);
        assert!(mesh.quad_count() < 32 * 32);
        assert!(
            mesh.positions
                .iter()
                .any(|&[x, _, z]| x == 16. && (z - 2.864).abs() < 0.001),
            "the north needle reaches the inside of the ring"
        );
        grid.origin_x = -40.;
        assert_eq!(mesh.colors, render(&grid, &materials, [21, 12]).colors);
        assert!(render(&grid, &materials, [19, 12]).positions.is_empty());
        materials[14] = Some(GroundMaterial::Lawn);
        assert!(render(&grid, &materials, [21, 12]).positions.is_empty());
        assert!(Inlay::for_map("GoldenrodCity").is_none());
    }

    #[test]
    fn inlay_facets_partition_each_paver_exactly_once() {
        for town in [
            "MnWinona",
            "MnStCloud",
            "MnDetroitLakes",
            "MnMinneapolis",
            "MnStPaul",
            "MnDuluth",
            "MnRochester",
        ] {
            let inlay = Inlay::for_map(town).expect("public inlay");
            for dz in -2..2 {
                for dx in -2..2 {
                    let mut mesh = SurfaceMeshData::default();
                    inlay.section(&mut mesh, [0., 8., 0., 8.], dx, dz);
                    for &[x, y, z] in &mesh.positions {
                        assert_eq!(y, 0.);
                        assert!((0.0..=8.).contains(&x) && (0.0..=8.).contains(&z));
                    }
                    let mut area = 0_f64;
                    for &[a, b, c] in mesh.indices.as_chunks::<3>().0 {
                        let [p, q, r] = [a, b, c].map(|i| mesh.positions[i as usize]);
                        let cross = (q[2] - p[2]) * (r[0] - p[0]) - (q[0] - p[0]) * (r[2] - p[2]);
                        assert!(cross > 0., "{town} {dx} {dz} winding at {p:?}");
                        area += f64::from(cross) * 0.5;
                    }
                    assert!((area - 64.).abs() < 0.0001, "{town} {dx} {dz} area {area}");
                }
            }
        }
    }
}
