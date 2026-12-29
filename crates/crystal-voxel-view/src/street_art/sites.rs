//! Locations are the town's actual readable notice squares, in 16px units.
//! Keep the inscription and the approach free. On boards that already have
//! a lamp or a banner, a tether at the back carries the art above the post.

use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::models::Form::{
    Balloon, Bloom, Glider, Kite, Mill, MilleLacsGlider, Signals, Sloop, Snowflake, Wheel,
    WinonaKite,
};
use super::models::{Design, Form};

pub(super) struct Exhibit {
    pub(super) town: &'static str,
    pub(super) design: Design,
    pub(super) boards: &'static [[i32; 2]],
}

const fn exhibit(
    town: &'static str,
    form: Form,
    colors: [u32; 2],
    boards: &'static [[i32; 2]],
) -> Exhibit {
    Exhibit {
        town,
        design: Design { form, colors },
        boards,
    }
}

// Pairs of sRGB paints. Each district has its own silhouette and livery.
pub(super) const EXHIBITS: &[Exhibit] = &[
    exhibit(
        "MnWinona",
        WinonaKite,
        [0xe53559, 0x22bad1],
        &[[14, 6], [20, 8], [14, 16]],
    ),
    exhibit(
        "MnRochester",
        Bloom(8),
        [0xf64d82, 0xffb84b],
        &[[32, 10], [30, 16]],
    ),
    exhibit(
        "MnMankato",
        Mill(4),
        [0x763bb5, 0xffbb18],
        &[[26, 10], [38, 20]],
    ),
    exhibit("MnMoorhead", Bloom(12), [0xffac19, 0xffdc47], &[[12, 4]]),
    exhibit(
        "MnStCloud",
        Wheel(8),
        [0xe53d39, 0x3ebdbb],
        &[[4, 10], [26, 6]],
    ),
    // Mill gears in the west, lilac and lemon pinwheels across the river.
    exhibit(
        "MnMinneapolis",
        Wheel(10),
        [0xed6538, 0x37bfa6],
        &[[4, 12], [22, 18], [4, 22], [22, 24], [10, 52], [18, 56]],
    ),
    exhibit(
        "MnMinneapolis",
        Mill(5),
        [0x984dda, 0xffcc29],
        &[[60, 10], [42, 18], [68, 34], [58, 46], [46, 60], [66, 60]],
    ),
    exhibit(
        "MnStPaul",
        Balloon,
        [0xde2953, 0x189d87],
        &[[31, 7], [19, 41], [25, 35], [51, 33], [15, 63]],
    ),
    exhibit(
        "MnStateFairgrounds",
        Balloon,
        [0xff5a26, 0x3183fc],
        &[[18, 50], [88, 50], [70, 54], [26, 18]],
    ),
    exhibit(
        "MnBrainerd",
        Mill(6),
        [0x1967c5, 0x55e1d6],
        &[[6, 22], [8, 38], [22, 18], [56, 26]],
    ),
    exhibit(
        "MnDetroitLakes",
        Signals,
        [0x078bb3, 0xffc71f],
        &[[26, 4], [30, 10], [42, 16], [38, 26]],
    ),
    exhibit(
        "MnBemidji",
        Snowflake(6),
        [0x1bb6cf, 0xd8faff],
        &[[14, 10], [26, 30], [26, 4]],
    ),
    exhibit(
        "MnGrandRapids",
        Kite,
        [0xf74728, 0xffb32f],
        &[[14, 22], [38, 22]],
    ),
    exhibit(
        "MnInternationalFalls",
        Snowflake(8),
        [0x484ade, 0x72edfc],
        &[[26, 12]],
    ),
    exhibit("MnEly", Glider, [0x4e64ed, 0x80ffe2], &[[15, 21], [21, 3]]),
    exhibit(
        "MnDuluth",
        Signals,
        [0xde3430, 0x328ada],
        &[
            [52, 34],
            [44, 38],
            [66, 22],
            [54, 50],
            [66, 32],
            [82, 38],
            [76, 56],
            [68, 20],
            [116, 58],
        ],
    ),
    exhibit("MnGrandMarais", Sloop, [0xff7155, 0x14998c], &[[12, 14]]),
    exhibit("MnLeechLake", Sloop, [0x4ea551, 0xffb827], &[[16, 14]]),
    exhibit(
        "MnBoundaryWaters",
        Mill(3),
        [0x18a990, 0xff812b],
        &[[8, 22], [34, 26], [34, 40], [46, 34]],
    ),
    exhibit(
        "MnLakeItasca",
        Bloom(6),
        [0xdf73fa, 0xffdd61],
        &[[4, 24], [38, 24]],
    ),
    exhibit(
        "MnMilleLacs",
        MilleLacsGlider,
        [0x1670c6, 0xff9c12],
        &[[2, 10], [24, 6]],
    ),
];

#[derive(Clone, Copy)]
pub(super) struct Site {
    pub(super) design: usize,
    pub(super) base: Vec3,
    pub(super) phase: f32,
}

fn tile(frame: &VisualWorldFrame, p: IVec2) -> Option<&VisualTile> {
    if p.min_element() < 0 || p.cmpge(frame.grid_size.as_ivec2()).any() {
        return None;
    }
    let matches = |t: &&VisualTile| t.column == p.x as u32 && t.row == p.y as u32;
    frame
        .tiles
        .get(p.y as usize * frame.grid_size.x as usize + p.x as usize)
        .filter(matches)
        .or_else(|| frame.tiles.iter().find(matches))
}

fn board(frame: &VisualWorldFrame, town: &str, start: IVec2) -> bool {
    let Some(first) = tile(frame, start) else {
        return false;
    };
    let source = &first.source;
    let (corner, glyphs) = match source.metatile_id {
        0x45 => (0, [0x4e, 0x4f, 0x5e, 0x5f]),
        0x08 | 0x79 => (2, [0x46, 0x47, 0x56, 0x57]),
        _ => return false,
    };
    glyphs.into_iter().enumerate().all(|(i, glyph)| {
        let dx = (i % 2) as u8;
        let dy = (i / 2) as u8;
        let Some(t) = tile(frame, start + IVec2::new(dx.into(), dy.into())) else {
            return false;
        };
        frame.source_map_at(t.column, t.row) == town
            && t.source.tileset_id == source.tileset_id
            && t.source.metatile_id == source.metatile_id
            && t.source.subtile_column == corner + dx
            && t.source.subtile_row == corner + dy
            && t.source.tile_index == glyph
    })
}

pub(super) fn collect(frame: &VisualWorldFrame, heights: &[f32], sites: &mut Vec<Site>) {
    sites.clear();
    for (design, exhibit) in EXHIBITS.iter().enumerate() {
        let (origin, size) = if let Some(region) = frame
            .source_regions
            .iter()
            .find(|r| r.map_id.as_ref() == exhibit.town)
        {
            (region.origin, region.size)
        } else if frame.source_regions.is_empty() && frame.map_id.as_ref() == exhibit.town {
            let Some(bounds) = frame.source_map_size_core_tiles else {
                continue;
            };
            (IVec2::ZERO, bounds * 2)
        } else {
            continue;
        };
        for &[x, y] in exhibit.boards {
            let local = IVec2::new(x, y) * 2;
            let start = origin + local - frame.grid_origin;
            if (local + IVec2::ONE).cmpge(size.as_ivec2()).any()
                || !board(frame, exhibit.town, start)
            {
                continue;
            }
            let index = start.y as usize * frame.grid_size.x as usize + start.x as usize;
            let Some(&floor) = heights.get(index) else {
                continue;
            };
            let center = ((start + IVec2::ONE).as_vec2() - frame.grid_size.as_vec2() * 0.5)
                * frame.tile_size;
            sites.push(Site {
                design,
                base: Vec3::new(center.x, floor, center.y - frame.tile_size.y * 0.77),
                phase: (x * 37 + y * 13).rem_euclid(61) as f32 * 0.1,
            });
        }
    }
}
