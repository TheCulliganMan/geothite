//! Native-pixel view of the same railway used by the train and outdoor mesh.
//! Cache the track in region coordinates. Only the visible part is blended
//! into the classic background. Raised spans also cover actors underneath.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::sync::{LazyLock, OnceLock};

use bevy::math::Vec2;
use crystal_render_api::glacier_line;

use super::{
    BattleTransitionTile, CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X,
    CLASSIC_SCROLL_TILES_Y, cave_pixels,
};

#[path = "glacier_lakes.rs"]
mod lakes;
#[path = "glacier_underpass.rs"]
mod underpass;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ink {
    Clear,
    Ballast,
    Gravel,
    Timber,
    Iron,
    Rail,
    Brass,
    Stop,
    Girder,
    Coping,
    Recess,
    Steel,
    Masonry,
    Granite,
    Mortar,
    Shadow,
}

struct Cell {
    x: i32,
    y: i32,
    pixels: [Ink; 64],
    opacity: [u8; 64],
}

// The rail heads are 16 pixels apart, in a 24-pixel bed. On the viaduct
// the intervening gaps show the original path, grass or moving water. Cover
// the old platform beds completely, including the former intermediate stops.
fn ink(distance: f32, across: f32, elevated: bool, terminal: bool) -> Ink {
    let tie = distance.floor() as i32 % 8;
    let band = across.floor() as i32;
    match band {
        12.. => Ink::Clear,
        _ if terminal => Ink::Stop,
        7 => Ink::Rail,
        8 | 9 => Ink::Iron,
        6 if tie == 4 => Ink::Brass,
        11 if elevated => Ink::Iron,
        0..=10 if tie == 3 || tie == 4 => Ink::Timber,
        0..=10 if tie == 5 => Ink::Iron,
        _ if elevated => Ink::Clear,
        _ if (band * 7 + tie * 3) % 11 == 0 => Ink::Gravel,
        _ => Ink::Ballast,
    }
}

// Look down on the rail heads and into the south and east faces of the
// bridge. The web deepens as the deck climbs away from the banks.
fn bridge_edge(distance: f32, across: Vec2, height: f32, pier: f32) -> Ink {
    let radius = across.length();
    let band = radius.floor() as i32;
    let facing = across.dot(Vec2::new(0.42, 0.92)) / radius;
    let rise = ((height - glacier_line::BRIDGE_HEIGHT) / 1.5).clamp(0., 1.);
    let depth = (facing.max(0.) * rise * 10.).round() as i32;
    let panel = distance.floor() as i32 % 24;
    let edge = 14 + depth;
    let joint = pier.abs().floor() as i32;
    if joint < 7 && (depth < 3 || band < 15) {
        let foot = 17 + depth / 2;
        return match band {
            10 | 13 => Ink::Iron,
            11 | 12 if joint >= 5 => Ink::Iron,
            11 | 12 if joint == 3 => Ink::Brass,
            11 | 12 => Ink::Girder,
            14 if joint < 6 => Ink::Coping,
            _ if band > foot && band <= foot + depth => Ink::Shadow,
            _ if band > foot => Ink::Clear,
            _ if joint == 6 || band == foot => Ink::Iron,
            _ if (band - 15) % 3 == 2 || (pier.floor() as i32 + 2 * band) % 6 == 0 => Ink::Ballast,
            _ => Ink::Gravel,
        };
    }
    match band {
        10 if panel % 8 == 3 || panel % 8 == 4 => Ink::Timber,
        10 => Ink::Iron,
        11 if panel < 2 => Ink::Iron,
        11 => Ink::Coping,
        12 if panel == 2 || panel == 23 => Ink::Brass,
        _ if band == edge - 1 => Ink::Recess,
        _ if band > edge + depth.min(2) => Ink::Clear,
        _ if band >= edge => Ink::Shadow,
        _ if band == edge - 2 && depth > 3 => Ink::Steel,
        _ if band == 13 => Ink::Recess,
        _ if panel < 2 => Ink::Iron,
        _ if panel == 2 => Ink::Steel,
        _ if depth >= 6 && (panel - 12).abs() == band - 13 => Ink::Steel,
        _ if depth >= 6 && (panel - 12).abs() == band - 12 => Ink::Iron,
        _ if band == 15 && (panel == 4 || panel == 22) => Ink::Gravel,
        _ => Ink::Girder,
    }
}

// Recessed cross-braces below every third sleeper keep most of the water
// and road visible through the deck. Shade the recesses beside the rails.
fn bridge_gap(distance: f32, radius: f32, pier: f32) -> Ink {
    let diagonal = (distance % 24. - 12.).abs();
    if pier.abs() < 1.5 {
        Ink::Iron
    } else if (diagonal - radius).abs() < 0.85 {
        Ink::Girder
    } else if radius > 3.5 {
        Ink::Shadow
    } else {
        Ink::Clear
    }
}

// Rasterize each span once. On bends the nearest projection wins, so
// overlapping samples neither double the rails nor break the sleeper rhythm.
static TRACK: LazyLock<Vec<Cell>> = LazyLock::new(|| {
    let path = glacier_line::path();
    let distances = glacier_line::distances();
    let piers = glacier_line::pier_distances();
    let west = glacier_line::PLATFORMS[0][0] * 4;
    let east = glacier_line::PLATFORMS.last().expect("southern terminus")[1] * 4;
    let mut cells = BTreeMap::new();
    let mut travelled = 0.;
    for (i, pair) in path.windows(2).enumerate() {
        let [x, y, z] = pair[0];
        let [u, v, h] = pair[1];
        let start = Vec2::new(x, y) * 32.;
        let end = Vec2::new(u, v) * 32.;
        let length = start.distance(end);
        let tangent = (end - start) / length;
        let margin = if z.max(h) >= glacier_line::BRIDGE_HEIGHT {
            28.
        } else {
            12.
        };
        let low = ((start.min(end) - margin) / 8.).floor().as_ivec2();
        let high = ((start.max(end) + margin) / 8.).ceil().as_ivec2();
        // Sleeper spacing uses the plan view. Bearings use the actual length
        // along the grade, matching both the ride and the outdoor mesh.
        let arc = distances[i];
        let step = (distances[i + 1] - arc) / length;
        let next = piers.partition_point(|&p| p < arc - 0.5);
        let pier = piers.get(next).copied().unwrap_or(f32::INFINITY);
        for row in low.y..high.y {
            for col in low.x.max(west)..high.x.min(east) {
                let at = Vec2::new(col as f32, row as f32) * 8. - start + 0.5;
                let platform = glacier_line::PLATFORMS.iter().any(|&[west, east, north]| {
                    (west * 4..east * 4).contains(&col)
                        && (north * 4 - 2..north * 4 + 5).contains(&row)
                });
                let elevated = z.max(h) > 0. && !platform;
                let pixels = cells
                    .entry((row, col))
                    .or_insert([(28. * 28., Ink::Clear, 0); 64]);
                for (pixel, (best, color, opacity)) in pixels.iter_mut().enumerate() {
                    let delta = at + Vec2::new((pixel % 8) as f32, (pixel / 8) as f32);
                    let along = delta.dot(tangent).clamp(0., length);
                    let across = delta - tangent * along;
                    let squared = across.length_squared();
                    if squared < *best {
                        *best = squared;
                        let height = z + (h - z) * along / length;
                        let bridge = !platform && height >= glacier_line::BRIDGE_HEIGHT;
                        let support = (arc + step * along - pier) * 32.;
                        let distance = travelled + along;
                        let terminal = (i == 0 && (2.0..5.0).contains(&along))
                            || (i + 2 == path.len() && (2.0..5.0).contains(&(length - along)));
                        *color = if bridge && squared >= 100. {
                            bridge_edge(distance, across, height, support)
                        } else {
                            let radius = squared.sqrt();
                            match ink(distance, radius, elevated, terminal) {
                                Ink::Clear if bridge => bridge_gap(distance, radius, support),
                                surface => surface,
                            }
                        };
                        *opacity = if bridge {
                            underpass::opacity(*color, squared)
                        } else {
                            0
                        };
                    }
                }
            }
        }
        travelled += length;
    }
    let mut deck = cells
        .into_iter()
        .filter(|(_, pixels)| pixels.iter().any(|&(_, color, _)| color != Ink::Clear))
        .map(|((y, x), pixels)| {
            (
                (y, x),
                Cell {
                    x,
                    y,
                    pixels: pixels.map(|(_, ink, _)| ink),
                    opacity: pixels.map(|(_, _, alpha)| alpha),
                },
            )
        })
        .collect();
    underpass::finish(&mut deck);
    deck.into_values().collect()
});

pub(super) struct Window {
    left: i32,
    top: i32,
    cells: &'static [Cell],
    fair_front: Option<(i32, i32)>,
    lakes_front: Option<(i32, i32)>,
    gate_bounds: Option<(i32, i32)>,
    cleared: Vec<(usize, &'static [u8; 64])>,
}

// Index short sections of the curve per 32px metatile. Cache only the
// 8px drawings actually encountered in a forest. Their indices survive a
// palette change and do not depend on which connected map owns the camera.
struct Verge {
    sections: Range<usize>,
    drawings: [OnceLock<[u8; 64]>; 16],
}

static VERGES: LazyLock<HashMap<[i32; 2], Verge>> = LazyLock::new(|| {
    let mut plots = HashMap::new();
    for (i, &[x, y, _]) in glacier_line::path().iter().enumerate() {
        for row in y.floor() as i32 - 2..=y.floor() as i32 + 2 {
            for col in x.floor() as i32 - 2..=x.floor() as i32 + 2 {
                let plot = plots.entry([col, row]).or_insert_with(|| Verge {
                    sections: i.saturating_sub(1)..i + 1,
                    drawings: Default::default(),
                });
                plot.sections.end = i + 1;
            }
        }
    }
    plots
});

impl Verge {
    fn drawing(&self, x: i32, y: i32) -> &[u8; 64] {
        let slot = y.rem_euclid(4) * 4 + x.rem_euclid(4);
        self.drawings[slot as usize].get_or_init(|| {
            let center = Vec2::new(x as f32, y as f32) * 8. + 4.;
            let mut nearest = Vec2::splat(f32::INFINITY);
            for pair in glacier_line::path()[self.sections.clone()].windows(2) {
                let start = Vec2::new(pair[0][0], pair[0][1]) * 32.;
                let span = Vec2::new(pair[1][0], pair[1][1]) * 32. - start;
                let t = ((center - start).dot(span) / span.length_squared()).clamp(0., 1.);
                let delta = center - (start + span * t);
                if delta.length_squared() < nearest.length_squared() {
                    nearest = delta;
                }
            }
            let normal = nearest.normalize_or_zero();
            std::array::from_fn(|i| {
                let offset = Vec2::new((i % 8) as f32, (i / 8) as f32) - 3.5;
                let distance = (nearest + offset).dot(normal).abs();
                verge_ink(x * 8 + (i % 8) as i32, y * 8 + (i / 8) as i32, distance)
            })
        })
    }
}

fn seed(x: i32, y: i32) -> u32 {
    let h = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b);
    (h ^ (h >> 16)).wrapping_mul(0x7feb352d) >> 10
}

// Crushed rock, a pale shoulder, the cut bank and a mown strip give way
// to taller tufts at the forest edge. Keep the ballast free of greenery.
fn verge_ink(x: i32, y: i32, distance: f32) -> u8 {
    let chip = seed(x, y);
    let cluster = seed(x.div_euclid(3), y.div_euclid(3));
    let d = distance + ((chip & 3) + (cluster & 3)) as f32 * 0.25 - 0.75;
    if d < 13.5 {
        return match chip % 13 {
            0 => 0,
            1 | 2 => 2,
            _ => 1,
        };
    }
    if d < 15.5 {
        return if chip & 3 == 0 { 2 } else { 3 };
    }
    if d < 18. {
        return if d < 16.8 { 4 } else { 5 };
    }
    let patch = seed(x.div_euclid(9), y.div_euclid(8));
    let u = x.rem_euclid(9) - 2 - (patch % 5) as i32;
    let v = y.rem_euclid(8) - 2 - ((patch >> 3) % 4) as i32;
    // Low stones and brush mark the non-walkable edge of the cut.
    if d > 33. && patch & 3 == 0 {
        match (u, v) {
            (-1..=1, -1) | (-2, 0) => return 2,
            (-1..=1, 0) => return 1,
            (2, 0) | (-2..=2, 1) => return 5,
            _ => {}
        }
    } else if d > 24. && patch & 3 != 0 {
        match (u, v) {
            (0, -1) | (-2, 0) | (1, 0) => return 10,
            (-1, 0) | (0, 0) | (2, -1) => return 8,
            (-1..=1, 1) => return 7,
            (0, -2) if patch.is_multiple_of(17) => return 11,
            _ => {}
        }
    }
    if d < 21. {
        return if chip & 3 == 0 { 6 } else { 7 };
    }
    let rough = d > 30. + (patch % 6) as f32;
    match (rough, chip % 11, cluster % 5) {
        (true, 0, _) => 7,
        (true, 1..=3, _) | (true, _, 0) | (_, 0, _) => 8,
        (_, 1, _) | (false, 2, _) => 10,
        (false, _, _) => 9,
        _ => 6,
    }
}

fn verge_palette(time: &str, snow: bool) -> [[u8; 3]; 12] {
    let day = if snow { [
        [80, 97, 113], [134, 155, 174], [196, 216, 230], [221, 235, 247],
        [185, 208, 225], [112, 142, 164], [211, 230, 242], [111, 145, 165],
        [174, 198, 209], [229, 242, 250], [244, 250, 254], [172, 164, 144],
    ] } else { [
        [49, 53, 63],
        [95, 104, 113],
        [150, 152, 146],
        [200, 181, 134],
        [134, 101, 69],
        [80, 74, 58],
        [132, 195, 57],
        [69, 117, 48],
        [102, 167, 43],
        [150, 211, 63],
        [180, 235, 88],
        [252, 217, 95],
    ] };
    day.map(|[r, g, b]: [u8; 3]| match time {
        "nite" => [r / 3 + 8, g / 2 + 3, b / 2 + 42],
        "morn" => [r.saturating_add(16), g - 8, b + 5],
        _ => [r, g, b],
    })
}

impl Window {
    pub(super) fn at(map: &str, x: i16, y: i16) -> Option<Self> {
        let [west, north] = glacier_line::map_origin(map)?;
        let left = west * 4 + i32::from(x) - i32::from(CLASSIC_SCROLL_HALO_TILES);
        let top = north * 4 + i32::from(y) - i32::from(CLASSIC_SCROLL_HALO_TILES);
        let bottom = top + i32::from(CLASSIC_SCROLL_TILES_Y);
        // A whole cleared crown can be visible before the rail itself.
        let cells = &TRACK[TRACK.partition_point(|c| c.y < top - 10)
            ..TRACK.partition_point(|c| c.y < bottom + 10)];
        let columns = left - 10..left + i32::from(CLASSIC_SCROLL_TILES_X) + 10;
        cells
            .iter()
            .any(|c| columns.contains(&c.x))
            .then_some(Self {
                left,
                top,
                cells,
                fair_front: None,
                lakes_front: None,
                gate_bounds: None,
                cleared: Vec::new(),
            })
    }

    /// Look south across the gatehouse. Read the rails from the adjoining
    /// Detroit Lakes map, without projecting the eastern bend onto Route 19.
    pub(super) fn through_gate(
        sources: &[super::ResolvedRenderSource<'_>],
        x: i16,
        y: i16,
    ) -> Option<Self> {
        if sources.first()?.map.map_name != "MnR19C00R01" {
            return None;
        }
        let town = sources.iter().find(|source| source.map.map_name == "MnDetroitLakes")?;
        let mut view = Self::at(
            &town.map.map_name,
            x.checked_sub(i16::try_from(town.origin_x).ok()?)?,
            y.checked_sub(i16::try_from(town.origin_y).ok()?)?,
        )?;
        view.gate_bounds = Some((town.width, town.height));
        Some(view)
    }

    /// Check the resolved source drawing, including a connected map's
    /// border. The same verdict removes the tree's old foreground mask.
    pub(super) fn record_tree(
        &mut self,
        map: &str,
        sheet: &str,
        block: u16,
        local: [i32; 2],
        slot: usize,
    ) -> bool {
        if !glacier_line::clears_trees(map, sheet, block, local) {
            return false;
        }
        let width = CLASSIC_SCROLL_TILES_X as usize;
        let x = self.left + (slot % width) as i32;
        let y = self.top + (slot / width) as i32;
        if self.behind_gate(x, y) {
            return false;
        }
        let Some(verge) = VERGES.get(&[x.div_euclid(4), y.div_euclid(4)]) else {
            return false;
        };
        self.cleared.push((slot, verge.drawing(x, y)));
        true
    }

    fn palette(time: &str) -> [[u8; 3]; Ink::Shadow as usize] {
        match time {
            "nite" => [
                [0; 3],
                [49, 61, 88],
                [78, 91, 116],
                [117, 82, 69],
                [22, 30, 56],
                [153, 191, 210],
                [246, 177, 77],
                [244, 87, 51],
                [38, 50, 80],
                [109, 127, 146],
                [12, 18, 39],
                [60, 83, 106],
                [74, 80, 104],
                [99, 108, 131],
                [43, 52, 75],
            ],
            "morn" => [
                [0; 3],
                [103, 112, 122],
                [139, 147, 144],
                [178, 113, 75],
                [59, 55, 70],
                [246, 230, 193],
                [255, 187, 80],
                [193, 60, 45],
                [78, 92, 109],
                [213, 196, 166],
                [30, 35, 53],
                [110, 133, 138],
                [159, 129, 112],
                [211, 171, 127],
                [77, 69, 72],
            ],
            _ => [
                [0; 3],
                [96, 111, 124],
                [133, 147, 152],
                [169, 112, 75],
                [40, 55, 74],
                [223, 236, 222],
                [247, 192, 90],
                [190, 57, 45],
                [66, 91, 113],
                [189, 200, 190],
                [21, 32, 49],
                [96, 137, 148],
                [146, 139, 121],
                [190, 182, 151],
                [76, 76, 81],
            ],
        }
    }

    // Accumulation is confined to authored upward-facing ballast, timber
    // and coping inks. Rail heads remain polished, iron webs and warning
    // hardware remain readable. Exposed sleepers have irregular white tops
    // rather than becoming an unbroken white stripe over the track gauge.
    fn winter_track_ink(ink: Ink, base: [u8;3], time: &str, x:i32,y:i32)->[u8;3] {
        let (powder,shadow)=match time {
            "nite"=>([153,184,210],[93,124,157]),
            "morn"=>([233,242,245],[162,193,210]),
            _=>([233,246,250],[170,198,217]),
        };
        let h=seed(x,y);
        let blend=|cover:[u8;3],amount:u16| std::array::from_fn(|i|
            ((u16::from(base[i])*(100-amount)+u16::from(cover[i])*amount)/100) as u8);
        match ink {
            Ink::Ballast=>blend(if h%11<2{shadow}else{powder},if h%13==0{54}else{78}),
            Ink::Gravel=>blend(shadow,72),
            Ink::Timber if (seed(x.div_euclid(2),y.div_euclid(2))%7)<5=>blend(powder,81),
            Ink::Timber=>blend(shadow,22),
            Ink::Coping=>blend(powder,91),
            _=>base,
        }
    }

    // The St. Paul marquee and ticket booths stand in front of the
    // elevated tracks. Keep the two walk lanes clear of the girder shadow.
    pub(super) fn foreground_fair_gate(&mut self) {
        if let Some([west, north]) = glacier_line::map_origin("MnStPaul") {
            self.fair_front = Some((west * 4 + 24 * 2, north * 4));
        }
    }

    // Keep the running rails uninterrupted. The enamel nameplate hangs
    // on the front of the girder, above the arched passenger entrance.
    pub(super) fn foreground_lakes_gate(&mut self) {
        if let Some([west, north]) = glacier_line::map_origin(super::prairie_passage::TOWN) {
            self.lakes_front = Some((west * 4 + 48, north * 4 + 3));
        }
    }

    fn behind_gate(&self, col: i32, row: i32) -> bool {
        self.fair_front.is_some_and(|(x, y)| {
            (x..x + 20).contains(&col) && (y..y + 8).contains(&row)
        }) || self.lakes_front.is_some_and(|(x, y)| {
            (x..x + 8).contains(&col) && (y..y + 5).contains(&row)
        })
    }

    fn visible(&self) -> impl Iterator<Item = (usize, usize, &Cell)> {
        self.cells.iter().filter_map(|cell| {
            if self.gate_bounds.is_some_and(|(width, height)| {
                !(0..width).contains(&cell.x) || !(0..height).contains(&cell.y)
            }) || self.behind_gate(cell.x, cell.y) {
                return None;
            }
            let col = (cell.x - self.left) as usize;
            let row = (cell.y - self.top) as usize;
            (col < CLASSIC_SCROLL_TILES_X as usize && row < CLASSIC_SCROLL_TILES_Y as usize)
                .then_some((col, row, cell))
        })
    }

    /// Keep the rail heads opaque. Other steelwork repeats the base color
    /// at partial opacity, revealing an actor only where one passes behind it.
    pub(super) fn paint_overhead(&self, data: &mut [u8], time: &str,snow:bool) {
        let palette = Self::palette(time);
        let width = CLASSIC_SCROLL_TILES_X as usize;
        for (col, row, cell) in self.visible() {
            for (i, &alpha) in cell.opacity.iter().enumerate() {
                if alpha == 0 {
                    continue;
                }
                let dest = ((row * 8 + i / 8) * width * 8 + col * 8 + i % 8) * 4;
                if data[dest + 3] == 0 {
                    let ink = match cell.pixels[i] {
                        Ink::Clear | Ink::Shadow => Ink::Recess,
                        ink => ink,
                    };
                    let base=palette[ink as usize];
                    let rgb=if snow{Self::winter_track_ink(ink,base,time,
                        cell.x*8+(i%8) as i32,cell.y*8+(i/8) as i32)}else{base};
                    data[dest..dest + 3].copy_from_slice(&rgb);
                    data[dest + 3] = alpha;
                }
            }
        }
    }

    pub(super) fn paint(&self, data: &mut [u8], tiles: &mut [BattleTransitionTile], time: &str, snow: bool) {
        let palette = Self::palette(time);
        let width = CLASSIC_SCROLL_TILES_X as usize;
        let verge = verge_palette(time, snow);
        let finish = lakes::Finish::new(time, snow);
        for &(slot, drawing) in &self.cleared {
            let (col, row) = (slot % width, slot / width);
            let (x, y) = (self.left + col as i32, self.top + row as i32);
            if let Some(surface) = finish.tile(x, y, drawing, &verge) {
                for (i, rgb) in surface.iter().enumerate() {
                    let dest = ((row * 8 + i / 8) * width * 8 + col * 8 + i % 8) * 4;
                    data[dest..dest + 3].copy_from_slice(rgb);
                }
                if let Some(tile) = tiles.get_mut(slot) {
                    cave_pixels::reduce(&surface, tile);
                }
                continue;
            }
            for (i, &ink) in drawing.iter().enumerate() {
                let dest = ((row * 8 + i / 8) * width * 8 + col * 8 + i % 8) * 4;
                data[dest..dest + 3].copy_from_slice(&verge[ink as usize]);
            }
            if let Some(tile) = tiles.get_mut(slot) {
                tile.palette = [verge[10], verge[9], verge[8], verge[7]];
                tile.indices = drawing.map(|ink| match ink {
                    3 | 10 | 11 => 0,
                    2 | 9 => 1,
                    1 | 6 | 8 => 2,
                    _ => 3,
                });
            }
        }
        for (col, row, cell) in self.visible() {
            if cell.pixels == [Ink::Clear; 64] {
                continue;
            }
            let mut colors = [[0; 3]; 64];
            for (i, &ink) in cell.pixels.iter().enumerate() {
                let dest = ((row * 8 + i / 8) * width * 8 + col * 8 + i % 8) * 4;
                let rgb = &mut data[dest..dest + 3];
                match ink {
                    Ink::Clear => {}
                    Ink::Shadow => {
                        for (channel, shade) in rgb.iter_mut().zip(palette[Ink::Iron as usize]) {
                            *channel = ((2 * u16::from(*channel) + u16::from(shade)) / 3) as u8;
                        }
                    }
                    _ if snow => {
                        let x=cell.x*8+(i%8) as i32;
                        let y=cell.y*8+(i/8) as i32;
                        rgb.copy_from_slice(&Self::winter_track_ink(ink,palette[ink as usize],time,x,y));
                    }
                    _ => rgb.copy_from_slice(&palette[ink as usize]),
                }
                colors[i].copy_from_slice(rgb);
            }
            if let Some(tile) = tiles.get_mut(row * width + col)
                && tile.priority_from_row.is_none()
            {
                cave_pixels::reduce(&colors, tile);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CLASSIC_SCROLL_TILES_X, CLASSIC_SCROLL_TILES_Y, Ink, TRACK, Window};
    use bevy::math::Vec2;
    use crystal_render_api::glacier_line;

    fn pixel(x: i32, y: i32) -> Ink {
        let key = (y.div_euclid(8), x.div_euclid(8));
        let Ok(index) = TRACK.binary_search_by_key(&key, |cell| (cell.y, cell.x)) else {
            return Ink::Clear;
        };
        TRACK[index].pixels[(y.rem_euclid(8) * 8 + x.rem_euclid(8)) as usize]
    }

    #[test]
    fn snow_coats_sleepers_and_ballast_but_never_hides_either_rail_or_signal() {
        for time in ["day","morn","nite"] {
            let palette=Window::palette(time);
            for ink in [Ink::Rail,Ink::Iron,Ink::Stop,Ink::Brass,Ink::Girder] {
                for i in 0..64 {assert_eq!(Window::winter_track_ink(ink,palette[ink as usize],time,i,i/2),palette[ink as usize]);}
            }
            let mut sleeper_colors=std::collections::BTreeSet::new();
            for i in 0..128 {
                sleeper_colors.insert(Window::winter_track_ink(Ink::Timber,palette[Ink::Timber as usize],time,i,i/5));
                assert_ne!(Window::winter_track_ink(Ink::Ballast,palette[Ink::Ballast as usize],time,i,i/3),palette[Ink::Ballast as usize]);
            }
            assert!(sleeper_colors.len()>1);
            assert_ne!(Window::winter_track_ink(Ink::Coping,palette[Ink::Coping as usize],time,0,0),palette[Ink::Coping as usize]);
        }
    }

    #[test]
    fn through_stations_cover_the_old_buffers_and_only_the_two_ends_stop() {
        for [west, east, y] in glacier_line::PLATFORMS {
            for x in west * 32..east * 32 {
                let top = y * 32;
                for row in 0..24 {
                    assert_ne!(
                        pixel(x, top + row),
                        Ink::Clear,
                        "track gap at {x},{top}+{row}"
                    );
                }
                assert_eq!(pixel(x, top + 24), Ink::Clear);
                if west != 0 && east != 164 {
                    assert_eq!(pixel(x, top + 4), Ink::Rail);
                    assert_eq!(pixel(x, top + 19), Ink::Rail);
                }
            }
        }
        for (end, row, inward) in [(0, 0, 1), (164 * 32 - 1, 195 * 32, -1)] {
            assert_eq!(pixel(end - inward, row + 12), Ink::Clear);
            assert_eq!(pixel(end + 3 * inward, row + 12), Ink::Stop);
        }
    }

    #[test]
    fn route_fifteen_connection_preserves_the_track_and_the_road_under_it() {
        let render = |map, x, y, time| {
            let len = CLASSIC_SCROLL_TILES_X as usize * CLASSIC_SCROLL_TILES_Y as usize * 64;
            let mut data = [31, 92, 60, 255].repeat(len);
            Window::at(map, x, y)
                .expect("route in view")
                .paint(&mut data, &mut [], time, false);
            data
        };
        let border = render("MnDetroitLakes", 86, 0, "day");
        assert_eq!(border, render("MnR15C00R00", -10, 12, "day"));
        assert_ne!(border, render("MnR15C00R00", -10, 12, "nite"));
        let span = 12 * 32..24 * 32;
        assert!(
            span.clone()
                .all(|x| pixel(x, 4) == Ink::Rail && pixel(x, 19) == Ink::Rail)
        );
        assert!(span.filter(|&x| pixel(x, 12) == Ink::Clear).count() > 12 * 16);
        assert!(Window::at("MnWinonaStation", 0, 0).is_none());
        assert!(Window::at("GoldenrodCity", 0, 0).is_none());
    }

    #[test]
    fn lake_span_keeps_its_stone_bearings_on_the_banks() {
        let center = 52 * 32 + 16;
        for bank in [36, 47] {
            let y = bank * 32 + 16;
            assert_eq!(pixel(center + 14, y), Ink::Coping);
            assert_eq!(pixel(center - 15, y), Ink::Coping);
        }
        let water = 37 * 32..47 * 32;
        for y in water.clone() {
            assert_eq!(pixel(center - 8, y), Ink::Rail);
            assert_eq!(pixel(center + 7, y), Ink::Rail);
            assert_ne!(pixel(center + 14, y), Ink::Coping);
            assert_eq!(pixel(center + 16, y), Ink::Steel);
            assert_eq!(pixel(center + 19, y), Ink::Shadow);
            assert_eq!(pixel(center + 21, y), Ink::Clear);
        }
        let open = water
            .clone()
            .filter(|&y| pixel(center, y) == Ink::Clear)
            .count();
        assert!(open > water.len() / 2);
    }

    #[test]
    fn raised_stations_keep_the_classic_platform_and_forecourt_clear() {
        for stop in [0, 2] {
            let [west, east, row] = glacier_line::PLATFORMS[stop];
            for cell in TRACK.iter().filter(|cell| {
                (west * 4..east * 4).contains(&cell.x) && (row * 4..row * 4 + 8).contains(&cell.y)
            }) {
                assert_eq!(
                    cell.opacity, [0; 64],
                    "station {stop} at {},{}",
                    cell.x, cell.y
                );
            }
            // Immediately beyond the station, the approach still casts its
            // full shadow onto the ground south of the girders.
            let key = (row * 4 + 5, east * 4 + 3);
            let index = TRACK
                .binary_search_by_key(&key, |cell| (cell.y, cell.x))
                .expect("shadow beside the station");
            assert_eq!(TRACK[index].opacity[4 * 8], 158);
        }
    }

    #[test]
    fn overhead_pass_covers_the_crossing_but_leaves_openings_and_the_station_free() {
        let window = Window::at("MnStCloud", 42, 0).expect("north road and platform");
        let width = CLASSIC_SCROLL_TILES_X as usize * 8;
        let len = width * CLASSIC_SCROLL_TILES_Y as usize * 8;
        let index = |x: i32, y: i32| {
            ((y - window.top * 8) as usize * width + (x - window.left * 8) as usize) * 4
        };
        let north = 65 * 32;
        for time in ["day", "morn", "nite"] {
            let mut base = [31, 92, 60, 255].repeat(len);
            let mut priority = vec![0; len * 4];
            window.paint(&mut base, &mut [], time, false);
            window.paint_overhead(&mut priority,time,false);
            let mut rail = None;
            let mut open = 0;
            for x in 59 * 32..60 * 32 {
                for y in north - 10..north + 36 {
                    let i = index(x, y);
                    match pixel(x, y) {
                        Ink::Clear | Ink::Shadow => {
                            assert!(priority[i + 3] < 180);
                            open += 1;
                        }
                        ink => {
                            assert_eq!(&priority[i..i + 3], &base[i..i + 3]);
                            assert!(priority[i + 3] >= 170);
                            if ink == Ink::Rail {
                                assert_eq!(priority[i + 3], 255);
                                rail = Some(i);
                            }
                        }
                    }
                }
            }
            assert!(open > 200);
            let i = rail.expect("overhead rail above the road");
            priority[i..i + 4].copy_from_slice(&[10, 50, 80, 255]);
            window.paint_overhead(&mut priority,time,false);
            assert_eq!(&priority[i..i + 4], &[10, 50, 80, 255]);
            for y in north..north + 24 {
                let i = index(62 * 32 + 8, y);
                assert_eq!(&priority[i..i + 4], &[0; 4]);
            }
        }
    }

    #[test]
    fn a_walker_remains_visible_from_both_lanes_at_every_crossing_step() {
        // Include the step entirely behind the front girder.
        for (map, origin, road, vertical) in [
            ("MnStCloud", [38, -9], [59, 65], true),
            ("MnBrainerd", [-10, 39], [56, 9], false),
        ] {
            let width = CLASSIC_SCROLL_TILES_X as usize * 8;
            let render = |map, [x, y]: [i16; 2]| {
                let window = Window::at(map, x, y).expect("crossing in frame");
                let mut data = vec![0; width * CLASSIC_SCROLL_TILES_Y as usize * 8 * 4];
                window.paint_overhead(&mut data,"day",false);
                (window, data)
            };
            let (window, data) = render(map, origin);
            if map == "MnStCloud" {
                // Both maps own this same window during the handoff.
                let (_, approach) = render("MnR06C00R01", [22, 71]);
                assert!(data == approach);
            }
            let alpha = |across, along| {
                let (dx, dy) = if vertical {
                    (across, along)
                } else {
                    (along, across)
                };
                let x = (road[0] * 32 + dx - window.left * 8) as usize;
                let y = (road[1] * 32 + dy - window.top * 8) as usize;
                data[(y * width + x) * 4 + 3]
            };
            for lane in [0, 16] {
                for start in -24..=48 {
                    let mut visibility = 0;
                    for x in lane + 2..lane + 14 {
                        for y in start + 2..start + 14 {
                            visibility += 255 - i32::from(alpha(x, y));
                        }
                    }
                    assert!(visibility > 12 * 12 * 40, "{map} at {lane},{start}");
                }
                assert_eq!(alpha(lane + 8, -24), 0);
                assert!((100..180).contains(&alpha(lane + 8, 36)));
                assert_eq!(alpha(lane + 8, 60), 0);
            }
        }
    }

    #[test]
    fn both_girders_follow_the_bend_into_st_cloud() {
        let mut checked = 0;
        for pair in glacier_line::path().windows(2) {
            let [x, y, z] = pair[0];
            if !(54.0..60.0).contains(&x) || y < 61. || z < 0.6 {
                continue;
            }
            let start = Vec2::new(x, y) * 32.;
            let end = Vec2::new(pair[1][0], pair[1][1]) * 32.;
            let normal = (end - start).normalize().perp();
            for offset in [-11.5, 11.5] {
                let point = (start + normal * offset).floor().as_ivec2();
                assert_ne!(pixel(point.x, point.y), Ink::Clear, "at {point:?}");
                checked += 1;
            }
        }
        assert!(checked > 32);
    }

    #[test]
    fn clearing_replaces_complete_tree_drawings_on_both_sides_of_a_connection() {
        let width = CLASSIC_SCROLL_TILES_X as usize;
        let height = CLASSIC_SCROLL_TILES_Y as usize;
        let render = |map, x, y, time| {
            let mut window = Window::at(map, x, y).expect("Detroit Lakes east edge");
            let mut data = [255, 0, 255, 255].repeat(width * height * 64);
            let left = (92 - window.left) as usize;
            let top = -window.top as usize;
            for row in 0..8 {
                for col in 0..8 {
                    let slot = (top + row) * width + left + col;
                    let gx = 92 + col as i32;
                    let gy = row as i32;
                    let cleared = if gx < 96 {
                        window.record_tree(
                            "MnDetroitLakes",
                            "mn_detroit_lakes_glacier_rail",
                            5,
                            [gx, gy],
                            slot,
                        )
                    } else {
                        let local = [gx - 96, gy + 12];
                        assert!(!window.record_tree(
                            "MnR15C00R00",
                            "mn_shiner_narrows",
                            1,
                            local,
                            slot
                        ));
                        window.record_tree("MnR15C00R00", "mn_shiner_narrows", 0x0f, local, slot)
                    };
                    assert!(cleared, "whole crown at {gx},{gy}");
                }
            }
            window.paint(&mut data, &mut [], time, false);
            let mut patch = Vec::new();
            for row in top * 8..top * 8 + 64 {
                let start = (row * width + left) * 8 * 4;
                patch.extend_from_slice(&data[start..start + 64 * 4]);
            }
            assert!(
                patch
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|&pixel| pixel != [255, 0, 255, 255] && pixel[3] == 255)
            );
            patch
        };
        let edge = render("MnDetroitLakes", 86, 0, "day");
        assert_eq!(edge, render("MnR15C00R00", -8, 12, "day"));
        assert_ne!(edge, render("MnR15C00R00", -8, 12, "nite"));
    }
}
