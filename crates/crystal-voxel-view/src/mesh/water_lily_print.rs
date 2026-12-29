//! Source-owned floating lily leaves. No vegetation may bridge a dry glyph,
//! a newer ice/hole/shack alias or a water-level discontinuity.
use super::*;
#[path = "water_lily_art.rs"]
mod art;
pub(super) fn append(
    surface: &Surface<'_>,
    out: &mut SurfaceMeshData,
    cells: &[&VisualTile],
    region: Option<&VisualSourceRegion>,
    print: Print,
) -> bool {
    if !minnesota_places::water_lily_print(&print) {
        return false;
    }
    let map = region.map_or(surface.frame.map_id.as_ref(), |r| r.map_id.as_ref());
    if super::super::atlas_harbor::superior(map) {
        return true;
    }
    // Authored floating lilies overwinter submerged; a snowy river remains
    // liquid but does not carry green summer pads or open blossoms.
    let snow = crate::minnesota::frame_snow_cover(
        surface.frame, map, [print.x as f32 * 2. + 2., print.y as f32 * 2. + 1.],
    ) >= 0.5;
    if minnesota_places::seasonal_ground_inks(&print, snow, false, true).is_none() {
        return true;
    }
    let g = surface.grid;
    let owner_origin = region.map_or(IVec2::ZERO, |r| r.origin);
    let anchor = IVec2::new(print.x, print.y) * 2 + owner_origin - surface.frame.grid_origin;
    let size = region.map_or_else(
        || surface.frame.source_map_size_core_tiles.map(|s| s * 2),
        |r| Some(r.size),
    );
    if anchor.x + 4 <= 0
        || anchor.y + 2 <= 0
        || anchor.x >= g.width as i32
        || anchor.y >= g.height as i32
    {
        return true;
    }
    let unit = g.tile_height / SOURCE_TILE_HEIGHT;
    let phase = ((print.x * 67 + print.y * 129) & 255) as f32 * std::f32::consts::TAU / 256.;
    let uv = [super::super::shore_ecology::ROOTED_WATER_UV, -1. - phase];
    let colors = print
        .inks
        .map(|[r, g, b]| Color::srgb_u8(r, g, b).to_linear().to_f32_array());
    let mut component = |faces: Vec<art::Face>| {
        // A complete leaf/bloom is independent; test all native glyphs in
        // its bounding rectangle. Never draw half a plant over a winter
        // alias or over a changed bank, even if some leaf vertices are wet.
        let mut lo = [f32::INFINITY; 2];
        let mut hi = [f32::NEG_INFINITY; 2];
        for v in faces.iter().flat_map(|f| f.0) {
            lo[0] = lo[0].min(v[0]);
            lo[1] = lo[1].min(v[2]);
            hi[0] = hi[0].max(v[0]);
            hi[1] = hi[1].max(v[2]);
        }
        let mut base: Option<f32> = None;
        for z in (lo[1] / 8.).floor() as i32..=(hi[1] / 8.).floor() as i32 {
            for x in (lo[0] / 8.).floor() as i32..=(hi[0] / 8.).floor() as i32 {
                let p = anchor + IVec2::new(x, z);
                if p.x < 0 || p.y < 0 || p.x >= g.width as i32 || p.y >= g.height as i32 {
                    return;
                }
                let local = p + surface.frame.grid_origin - owner_origin;
                if local.x < 0
                    || local.y < 0
                    || size.is_none_or(|s| local.x >= s.x as i32 || local.y >= s.y as i32)
                {
                    return;
                }
                let i = p.y as usize * g.width + p.x as usize;
                let Some(t) = cells.get(i) else {
                    return;
                };
                if surface.frame.source_region_at(p.x as u32, p.y as u32) != region
                    || t.priority
                    || matches!(
                        t.source.tileset_id.as_ref(),
                        "mn_live_ice" | "mn_live_ice_hole" | "mn_live_ice_shack"
                    )
                    || !matches!(
                        surface.shapes[i],
                        CellShape::Water
                            | CellShape::PlaneAt {
                                height: WATER_HEIGHT
                            }
                    )
                {
                    return;
                }
                let h = surface.heights[i] + unit * WATER_HEIGHT;
                if !h.is_finite() || base.is_some_and(|b| (h - b).abs() > unit * 0.01) {
                    return;
                }
                base = Some(h);
            }
        }
        let Some(base) = base else {
            return;
        };
        for (q, ink, shade) in faces {
            let point = |v: [f32; 3]| {
                Vec3::new(
                    g.origin_x + (anchor.x as f32 + v[0] / 8.) * g.tile_width,
                    base + v[1] * unit,
                    g.origin_z + (anchor.y as f32 + v[2] / 8.) * g.tile_height,
                )
            };
            let mut points = q.map(point);
            let mut normal = (points[1] - points[0])
                .cross(points[2] - points[0])
                .normalize_or_zero();
            if normal.length_squared() < 0.1 {
                continue;
            }
            if normal.y < -0.01 {
                points.swap(1, 2);
                normal = -normal;
            }
            let c = colors[ink];
            let color = [c[0] * shade, c[1] * shade, c[2] * shade, 1.];
            let i = out.positions.len() as u32;
            out.positions.extend(points.map(|v| v.to_array()));
            out.normals.extend([normal.to_array(); 3]);
            out.colors.extend([color; 3]);
            out.uvs.extend([uv; 3]);
            out.indices.extend([i, i + 1, i + 2]);
        }
    };
    for p in art::PADS {
        component(art::leaf(p));
    }
    component(art::flower());
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::{frame, source_with_tile};
    use bevy::prelude::UVec2;

    #[test]
    fn witnessed_route3_motif_floats_on_its_source_and_never_on_ice_or_dry_ground() {
        let mut print = None;
        minnesota_places::draw("MnR03C00R00", &mut |p| {
            if (p.x, p.y) == (19, 23) && minnesota_places::water_lily_print(&p) {
                print = Some(p);
            }
        });
        let print = print.unwrap();
        let grid = GridGeometry {
            width: 4,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut view = frame(4, 2, vec![source_with_tile(0x35, 0, 0, 0x14); 8]);
        view.map_id = "MnR03C00R00".into();
        view.source_map_size_core_tiles = Some(UVec2::new(48, 48));
        view.grid_origin = IVec2::new(38, 46);
        let render = |v: &VisualWorldFrame, shapes: &[CellShape], heights: &[f32]| {
            let surface = Surface {
                frame: v,
                grid: &grid,
                field: None,
                shapes,
                heights,
            };
            let mut out = SurfaceMeshData::default();
            assert!(append(
                &surface,
                &mut out,
                &v.tiles.iter().collect::<Vec<_>>(),
                None,
                print
            ));
            out
        };
        view.snow_ground = Some(false);
        let heights = [-1.5; 8];
        let wet = [CellShape::Water; 8];
        let out = render(&view, &wet, &heights);
        assert!(out.positions.len() > 1000);
        assert!(out.positions.iter().all(|v| v[0] > 0.
            && v[0] < 32.
            && v[2] > 0.
            && v[2] < 16.
            && v[1] > -2.));
        // A real river stays open through snow, but lilies are dormant.
        // Thaw restores the exact original mesh at the same authored anchor.
        view.snow_ground = Some(true);
        assert!(render(&view, &wet, &heights).positions.is_empty());
        view.snow_ground = Some(false);
        let thawed = render(&view, &wet, &heights);
        assert_eq!(thawed.positions, out.positions);
        assert_eq!(thawed.colors, out.colors);
        let dry = render(&view, &[CellShape::Flat; 8], &heights);
        assert!(dry.positions.is_empty());
        let step = render(
            &view,
            &wet,
            &[-1.5, -0.5, -1.5, -1.5, -1.5, -0.5, -1.5, -1.5],
        );
        assert!(step.positions.len() < out.positions.len());
        for name in ["mn_live_ice", "mn_live_ice_hole", "mn_live_ice_shack"] {
            for tile in &mut view.tiles {
                tile.source.tileset_id = name.into();
            }
            assert!(render(&view, &wet, &heights).positions.is_empty());
        }
    }
}
