//! Flush mosaics centered on public walks. Each ceramic tessera owns
//! part of the original ground plane and receives the same ground shading.
use super::{
    GridGeometry, GroundMaterial, SurfaceMeshData, append_quad_colors, face_bounds,
    ground_blend::GroundBlend, lattice,
};
use crystal_render_api::VisualWorldFrame;

type Color = [f32; 3];

const GOLD: Color = [0.88, 0.473, 0.094];
const PEARL: Color = [0.86, 0.79, 0.615];
const JADE: Color = [0.054, 0.251, 0.236];
const BLUE: Color = [0.062, 0.166, 0.265];
const RUSSET: Color = [0.534, 0.16, 0.068];

#[derive(Clone, Copy)]
enum Emblem {
    Star,
    Wheel,
    Water,
    Bloom,
}

#[derive(Clone, Copy)]
pub(super) struct Inlay {
    center: [i32; 2],
    emblem: Emblem,
    field: Color,
    rim: Color,
}

impl Inlay {
    pub(super) fn for_map(owner: &str) -> Option<Self> {
        use Emblem::{Bloom, Star, Water, Wheel};
        // Local eight-pixel grid intersections below the station, mill,
        // portico, research hall and harbor entrances respectively.
        let (center, emblem, field, rim) = match owner {
            "MnWinona" => ([23, 14], Wheel, JADE, RUSSET),
            "MnDetroitLakes" => ([23, 14], Wheel, BLUE, JADE),
            "MnStCloud" => ([75, 14], Wheel, RUSSET, BLUE),
            "MnMinneapolis" => ([45, 22], Water, BLUE, RUSSET),
            "MnStPaul" => ([82, 26], Star, JADE, BLUE),
            "MnRochester" => ([47, 22], Bloom, JADE, BLUE),
            "MnDuluth" => ([145, 86], Star, BLUE, JADE),
            _ => return None,
        };
        Some(Self {
            center,
            emblem,
            field,
            rim,
        })
    }

    fn ceramic(self, x: f32, z: f32) -> Color {
        let r = x.hypot(z);
        let a = z.atan2(x);
        if r > 0.93 {
            return if x.abs() + z.abs() > 1.52 {
                self.rim
            } else {
                PEARL
            };
        }
        if r > 0.79 {
            return if r > 0.865 { self.field } else { GOLD };
        }
        let (u, v) = (x.abs().max(z.abs()), x.abs().min(z.abs()));
        match self.emblem {
            Emblem::Star if u + v * 3.1 < 0.76 => {
                if x * z < 0. {
                    GOLD
                } else {
                    PEARL
                }
            }
            Emblem::Star if u + (u - v) * 1.5 < 0.45 => PEARL,
            Emblem::Wheel if (0.52..0.67).contains(&r) || r < 0.14 => GOLD,
            Emblem::Wheel if r < 0.59 && (v < 0.063 || u - v < 0.09) => PEARL,
            Emblem::Water if (z + 0.1).hypot(x) < 0.30 => GOLD,
            Emblem::Water
                if (z + 0.095 * (6. * x).sin() - 0.12).rem_euclid(0.32) < 0.133 && z > 0. =>
            {
                PEARL
            }
            Emblem::Bloom if r < 0.21 => GOLD,
            Emblem::Bloom if r < 0.5 + 0.2 * (8. * a).cos() => PEARL,
            _ => self.field,
        }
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

    fn section(self, mesh: &mut SurfaceMeshData, [w, e, n, s]: [f32; 4], dx: i32, dz: i32) {
        const SIDE: i32 = 8;
        for row in 0..SIDE {
            for col in 0..SIDE {
                let i = dx * SIDE + col;
                let j = dz * SIDE + row;
                let x = (i as f32 + 0.5) / (2 * SIDE) as f32;
                let z = (j as f32 + 0.5) / (2 * SIDE) as f32;
                let tone = 0.88 + lattice(i, j) * 0.16;
                let [r, g, b] = self.ceramic(x, z).map(|v| v * tone);
                let [left, right] = [col, col + 1].map(|k| w + (e - w) * k as f32 / SIDE as f32);
                let [top, bottom] = [row, row + 1].map(|k| n + (s - n) * k as f32 / SIDE as f32);
                append_quad_colors(
                    mesh,
                    [
                        [left, 0., top],
                        [left, 0., bottom],
                        [right, 0., bottom],
                        [right, 0., top],
                    ],
                    [0., 1., 0.],
                    [[0.; 2]; 4],
                    [1.07, 0.95, 0.79, 0.94].map(|t| [r * t, g * t, b * t, 1.]),
                );
            }
        }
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
        assert_eq!(mesh.positions.len(), 32 * 32 * 4);
        let mut area = 0.;
        for q in mesh.positions.as_chunks::<4>().0 {
            assert!(q.iter().all(|p| p[1] == 0.));
            area += (q[2][0] - q[0][0]) * (q[2][2] - q[0][2]);
        }
        assert_eq!(area, 1024.);
        grid.origin_x = -40.;
        assert_eq!(mesh.colors, render(&grid, &materials, [21, 12]).colors);
        assert!(render(&grid, &materials, [19, 12]).positions.is_empty());
        materials[14] = Some(GroundMaterial::Lawn);
        assert!(render(&grid, &materials, [21, 12]).positions.is_empty());
        assert!(Inlay::for_map("GoldenrodCity").is_none());
    }
}
