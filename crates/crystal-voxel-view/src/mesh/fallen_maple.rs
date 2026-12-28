//! A real floor source print may become low physical leaf litter. All four
//! source glyphs, mark identity, map size and grade must be witnessed.
use super::*;
#[path = "fallen_maple_art.rs"]
mod art;
#[derive(Clone, Copy)]
struct Site {
    map: &'static str,
    x: i32,
    z: i32,
    size: [u32; 2],
    bank: &'static str,
    block: u16,
    glyphs: [u16; 4],
    donors: &'static [(&'static str, u16)],
}
include!("fallen_maple_sites.rs");
impl Site {
    fn phase(self, t: &VisualTile, x: usize, z: usize) -> bool {
        let s = &t.source;
        let phase = [
            (self.x as u8 * 2 + x as u8) % 4,
            (self.z as u8 * 2 + z as u8) % 4,
        ];
        let own = s.tileset_id.as_ref() == self.bank && s.metatile_id == self.block;
        let donor = self
            .donors
            .iter()
            .any(|&(bank, b)| s.tileset_id.as_ref() == bank && s.metatile_id == b);
        !t.priority
            && (own || donor)
            && s.tile_index == self.glyphs[z * 2 + x]
            && [s.subtile_column, s.subtile_row] == phase
    }
}
pub(super) fn append(
    surface: &Surface<'_>,
    out: &mut SurfaceMeshData,
    cells: &[&VisualTile],
    region: Option<&VisualSourceRegion>,
    print: Print,
) -> bool {
    if !minnesota_places::maple_print(&print) {
        return false;
    }
    let map = region.map_or(surface.frame.map_id.as_ref(), |r| r.map_id.as_ref());
    let Some(site) = SITES
        .iter()
        .copied()
        .find(|s| s.map == map && s.x == print.x && s.z == print.y)
    else {
        return false;
    };
    let size = region.map_or_else(
        || surface.frame.source_map_size_core_tiles.map(|s| s * 2),
        |r| Some(r.size),
    );
    if size.map(|s| s.to_array()) != Some(site.size) {
        return false;
    }
    let local = IVec2::new(print.x, print.y) * 2;
    let p = local + region.map_or(IVec2::ZERO, |r| r.origin) - surface.frame.grid_origin;
    let g = surface.grid;
    if p.x < 0 || p.y < 0 || p.x + 2 > g.width as i32 || p.y + 2 > g.height as i32 {
        return false;
    }
    let idx = |x: usize, z: usize| (p.y as usize + z) * g.width + p.x as usize + x;
    let base = surface.heights[idx(0, 0)];
    let unit = g.tile_width.min(g.tile_height);
    if !base.is_finite()
        || !(0..2).all(|z| {
            (0..2).all(|x| {
                let i = idx(x, z);
                let t = cells[i];
                surface.frame.source_region_at(t.column, t.row) == region
                    && site.phase(t, x, z)
                    && matches!(
                        surface.shapes[i],
                        CellShape::Flat | CellShape::PlaneAt { height: 0. }
                    )
                    && (surface.heights[i] - base).abs() < unit * 0.005
            })
        })
    {
        return false;
    }
    let (w, _, n, _) = g.bounds(p.x as usize, p.y as usize);
    let (_, e, _, d) = g.bounds((p.x + 1) as usize, (p.y + 1) as usize);
    // Reject a steep terrace or discontinuity. The original print remains
    // with its native grade-conforming support, never a floating leaf.
    if let Some(field) = &surface.field {
        let corners = [
            Vec2::new(w, n),
            Vec2::new(e, n),
            Vec2::new(e, d),
            Vec2::new(w, d),
        ];
        let center = (corners[0] + corners[2]) * 0.5;
        let level = field.height(center);
        if corners
            .iter()
            .any(|q| (field.height(q.lerp(center, 0.001)) - level).abs() > unit * 0.006)
        {
            return false;
        }
    }
    let snow = crate::minnesota::frame_snow_cover(
        surface.frame,
        map,
        [local.x as f32 + 1., local.y as f32 + 1.],
    ) >= 0.5;
    let Some(palette) = minnesota_places::seasonal_ground_inks(&print, snow, false, false) else {
        return true;
    };
    let colors = palette.map(|[r, g, b]| Color::srgb_u8(r, g, b).to_linear().to_f32_array());
    let seed = map
        .bytes()
        .fold(17u32, |s, c| s.wrapping_mul(31).wrapping_add(c as u32))
        .wrapping_add((print.x * 31 + print.y * 67) as u32);
    for (q, ink, shade) in art::faces(seed, snow) {
        let point = |q: [f32; 3]| {
            Vec3::new(
                w + (e - w) * q[0],
                base + (INK_LIFT + q[1]) * g.tile_height / 8.,
                n + (d - n) * q[2],
            )
        };
        let mut points = q.map(point);
        let mut normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize_or_zero();
        if normal.length_squared() < 0.1 {
            continue;
        }
        if normal.y < 0. {
            points.swap(1, 2);
            normal = -normal;
        }
        let c = colors[ink];
        let color = [c[0] * shade, c[1] * shade, c[2] * shade, 1.];
        let i = out.positions.len() as u32;
        out.positions.extend(points.map(|a| a.to_array()));
        out.normals.extend([normal.to_array(); 3]);
        out.colors.extend([color; 3]);
        out.uvs.extend([crate::scenery_finish::ATLAS_PAINT_UV; 3]);
        out.indices.extend([i, i + 1, i + 2]);
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_sites_are_exact_original_maple_and_witnessed_route8_uses_full_donors() {
        assert_eq!(SITES.len(), 59);
        for site in SITES {
            let mut count = 0;
            minnesota_places::draw(site.map, &mut |p| {
                if p.x == site.x && p.y == site.z && minnesota_places::maple_print(&p) {
                    count += 1;
                }
            });
            assert_eq!(count, 1);
        }
        let site = *SITES
            .iter()
            .find(|s| s.map == "MnR08C00R01" && s.x == 19 && s.z == 35)
            .unwrap();
        assert_eq!(
            (site.bank, site.block, site.glyphs),
            ("mn_headwaters_thaw", 0xcb, [5, 5, 6, 5])
        );
        assert!(site.donors.contains(&("johto", 0xff)));
        assert!(site.donors.contains(&("johto_modern", 0xac)));
        use crate::mesh::tests::{frame, source_with_tile};
        let sources = (0..2)
            .flat_map(|z| {
                (0..2).map(move |x| {
                    source_with_tile(0xff, (x + 2) as u8, (z + 2) as u8, site.glyphs[z * 2 + x])
                })
            })
            .collect::<Vec<_>>();
        let mut view = frame(2, 2, sources);
        for (i, t) in view.tiles.iter().enumerate() {
            assert!(site.phase(t, i % 2, i / 2));
        }
        view.tiles[0].source.tile_index = 6;
        assert!(!site.phase(&view.tiles[0], 0, 0));
    }
}
