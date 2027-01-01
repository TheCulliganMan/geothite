//! Authored planted terraces in Minnesota. The grass-road interiors and
//! the rim of each hill share a single elevation. A distance transform of
//! the stone alone turns planted areas into pits, especially beside stairs.
//! All coordinates below are in the native map, independent of the camera.

mod canoe_country;

use self::canoe_country::Bluff;
use super::{GridGeometry, TerraceSourceRegion, cave_cliff};
use crate::profile::{CellShape, JUMP_LEDGE_HEIGHT, SOURCE_TILE_HEIGHT};
use bevy::prelude::{IVec2, UVec2, Vec2};
use crystal_render_api::{VisualSourceRegion, VisualTerraceDatum, VisualTileSource};
use std::sync::Arc;

#[derive(Clone, Copy)]
enum Hill {
    Bench,
    Valley,
    North,
    South,
    NeedleLake,
    Birch,
    Quarry,
    SpoilBank,
    IronSpur,
    LookoutRim,
    ShoreTrail,
    Lester,
    DuluthGarden,
    WindTor,
    Oak,
    Garden,
    BeachClub,
    Preserve(Bluff),
}

impl Hill {
    fn at(map: &str) -> Option<Self> {
        match map {
            "MnR01C00R00" => Some(Self::Bench),
            "MnR03C00R00" => Some(Self::Valley),
            "MnR05C00R00" => Some(Self::North),
            "MnR05C00R01" => Some(Self::South),
            "MnR06C00R00" => Some(Self::NeedleLake),
            "MnR08C00R00" => Some(Self::Birch),
            "MnR09C00R00" => Some(Self::Quarry),
            "MnR09C01R00" => Some(Self::SpoilBank),
            "MnR10C00R00" => Some(Self::IronSpur),
            "MnR11C00R00" => Some(Self::LookoutRim),
            "MnR11C00R01" => Some(Self::ShoreTrail),
            "MnR11C00R03" => Some(Self::Lester),
            "MnDuluth" => Some(Self::DuluthGarden),
            "MnR13C00R00" => Some(Self::WindTor),
            "MnR19C00R00" => Some(Self::Oak),
            "MnBemidji" => Some(Self::Garden),
            "MnBrainerd" => Some(Self::BeachClub),
            "MnBoundarySafariC01R00" => Some(Self::Preserve(Bluff::Northwind)),
            "MnBoundarySafariC00R01" => Some(Self::Preserve(Bluff::Palisade)),
            "MnBoundarySafariC01R01" => Some(Self::Preserve(Bluff::EaglePoint)),
            _ => None,
        }
    }

    fn extent(self) -> UVec2 {
        match self {
            Self::DuluthGarden => UVec2::new(256, 184),
            Self::Bench | Self::IronSpur => UVec2::new(128, 80),
            Self::Valley | Self::Garden => UVec2::splat(96),
            _ => UVec2::new(128, 96),
        }
    }

    fn chart(self, local: Vec2) -> Vec2 {
        match self {
            Self::SpoilBank => local + Vec2::new(128., 0.),
            // The lookout's rear wall sits across the northern map join.
            Self::LookoutRim => local - Vec2::new(0., self.extent().y as f32),
            _ => local,
        }
    }

    // Heights in eight-pixel source tiles, above any existing jump grade.
    // Grade the wooded shelves over long stretches. Keep full headroom
    // over the arch without carrying a doorway-height wall to every stair.
    fn rise(self, p: IVec2) -> f32 {
        const SHORE_HEIGHT: f32 = 2.48;
        let pos = self.chart(p.as_vec2());
        let warp = cave_cliff::slab(pos.x * 0.076 + 14., pos.y * 0.086 - 13.);
        let shoulder = cave_cliff::slab(pos.x * 0.131, pos.y * 0.117);
        let roll = 0.56 * warp + 0.21 * shoulder;
        let arch = |x: f32, z: f32, low: f32| {
            let q = ((pos - Vec2::new(x, z)).abs() - Vec2::new(2.8, 2.3)).max(Vec2::ZERO);
            let d = (q.length() / 6.4).clamp(0., 1.);
            3.80 + (low - 3.80) * d * d * (3. - 2. * d)
        };
        match self {
            Self::Bench => {
                // The second stair leads up to a compact lookout, with
                // an uninterrupted lower walk past the sign and both caves.
                let pinch = ((18. - pos.y) * 0.25).clamp(0., 1.);
                let neck = pinch * pinch * (3. - 2. * pinch);
                let half = Vec2::new(8. - 3.76 * neck, 8.);
                let radius = 3.46 + shoulder * 0.81;
                let q = (pos - Vec2::new(44., 20.)).abs() - half + Vec2::splat(radius);
                let apron = q.max_element().min(0.) + q.max(Vec2::ZERO).length() - radius;
                let stair = ((pos - Vec2::new(47., 27.)).length() - 1.56).clamp(0., 1.);
                let weather = cave_cliff::slab(pos.x * 0.32, pos.y * 0.37);
                let width = 2. + (0.44 + 0.82 * warp) * stair;
                let t = ((weather * 0.92 * stair - apron) / width).clamp(0., 1.);
                let base = arch(37., 35., 2.72 + roll).max(arch(73., 39., 2.72 + roll));
                base + (1.95 + 0.42 * shoulder) * t * t * (3. - 2. * t)
            }
            Self::Valley => 2.41 + roll * 0.74,
            Self::Oak => 2.23 + roll,
            Self::North => 2.76 + roll,
            Self::South => arch(33., 59., 2.72 + roll),
            Self::NeedleLake => 2.87 + roll,
            Self::Birch => 2.51 + roll,
            Self::Quarry | Self::SpoilBank => {
                // The northern crown and lower bench meet along a pair
                // of back-to-back stone drawings. Keep the intervening
                // change in level within their four blocked rows.
                let head = ((34. - pos.y) / 4.).clamp(0., 1.);
                let wall = (2.4 + 0.88 * shoulder) * head * head * (3. - 2. * head);
                // The southern stair and the eastern spoil path each
                // descend from the same bench, on opposite sides of the pit.
                let run = if matches!(self, Self::SpoilBank) {
                    (pos.y - 49.) / 25.
                } else {
                    let across = (p.x - 86).min(p.y - 64);
                    (p.y - 70).max(across) as f32 / 4.
                }.clamp(0., 1.);
                arch(81., 83., 4.75 + roll + wall - 1.52 * run * run * (3. - 2. * run))
            }
            Self::IronSpur => {
                // The long rock north of the miner is a single bench.
                // The upper path runs between three isolated ore blocks.
                // Dip toward the meadow along the strike of the ridge.
                let along = pos.y + 0.36 * (pos.x - 106.);
                let t = ((along - 17.) / 20.).clamp(0., 1.);
                3.54 + 0.75 * roll - 1.29 * t * t * (3. - 2. * t)
            }
            Self::ShoreTrail if p.y >= 76 => {
                // The second rise is open to the meadow on the north
                // side. Walk up through the grass to the stair landing.
                let t = ((pos.y - 76.) / 6.).clamp(0., 1.);
                (2.36 + 0.66 * roll) * t * t * (3. - 2. * t)
            }
            Self::LookoutRim | Self::ShoreTrail => SHORE_HEIGHT + 0.76 * roll,
            // Keep house foundations level across the planted shelf.
            Self::DuluthGarden => SHORE_HEIGHT,
            Self::Lester => {
                // Meet the spring at the high end. Its bank is already
                // part of the common grade, including under the grass.
                let bank = super::terrace_regions::north_shore::lester_approach(p);
                (2.53 + roll * 0.50 - bank).max(0.13)
            }
            Self::WindTor => 3.06 + roll,
            Self::Preserve(bluff) => bluff.height(p, roll),
            // Level shop thresholds and a full-height landing at the foot
            // of each plaza. Brainerd has an open walk behind the club.
            Self::Garden => 2.32,
            Self::BeachClub => {
                let t = ((pos.y - 52.) / 12.).clamp(0., 1.);
                2.13 * t * t * (3. - 2. * t)
            }
        }
    }

    // The inner edges of the cliff drawings bound the topsoil. Each row
    // is in native metatiles, with separate runs on the two arms of a U.
    // Include the upper cave in the ground above the first flight. It has
    // another complete stone body rising out of that ground.
    fn soil(self, cell: IVec2) -> bool {
        let x = cell.x.div_euclid(4);
        let z = cell.y.div_euclid(4);
        match self {
            Self::Bench | Self::Valley | Self::Oak | Self::IronSpur => false,
            // Inside the continuous rock perimeter. The north and southeast
            // stair blocks belong to the rim and sample their own landings.
            Self::DuluthGarden => (19..28).contains(&x) && (14..20).contains(&z),
            Self::Preserve(bluff) => bluff.soil(x, z),
            // The garden narrows by one block beside the northeast
            // return. The cut stone and steps keep their own geometry.
            Self::Garden => match z {
                3 => (3..8).contains(&x),
                4..=9 => (3..9).contains(&x),
                _ => false,
            },
            Self::BeachClub => (4..12).contains(&x) && (13..20).contains(&z),
            Self::South => match z {
                2 => x == 14 && cell.y >= 10,
                3 => (9..15).contains(&x),
                4 => (7..15).contains(&x),
                5 => (7..16).contains(&x),
                6..=7 => (6..17).contains(&x),
                8..=9 => (6..21).contains(&x),
                10..=11 => (6..9).contains(&x) || (17..21).contains(&x),
                12 => (6..9).contains(&x) || (17..22).contains(&x),
                13 => (6..9).contains(&x) || (17..24).contains(&x),
                _ => false,
            },
            Self::North => match z {
                7 => x == 12 && cell.y >= 30,
                8..=9 => (12..14).contains(&x),
                10 => (7..9).contains(&x) || (12..14).contains(&x),
                11 => (6..14).contains(&x),
                // The short spur east of the upper doorway has one
                // planted square under a pine and a two-cell stone lip
                // turning back into the stair. Follow each quadrant.
                12 => (6..17).contains(&x) || (x == 17 && cell.x < 70 && cell.y >= 50),
                13 => (24..70).contains(&cell.x) || (x == 17 || x == 18) && cell.y >= 54,
                14..=16 => (6..20).contains(&x),
                17..=19 => (6..10).contains(&x) || (17..20).contains(&x),
                _ => false,
            },
            Self::NeedleLake => (7..15).contains(&x) && (10..15).contains(&z),
            Self::Birch => match z {
                6 => (13..16).contains(&x),
                7..=8 => (13..17).contains(&x),
                9 => (13..18).contains(&x),
                10 => (13..20).contains(&x),
                11..=12 => (13..21).contains(&x),
                _ => false,
            },
            Self::Quarry => match z {
                9 => (25..27).contains(&x),
                12..=15 => (19..21).contains(&x),
                // The free-standing ore block shares the grass datum
                // underneath. Treating its base as a rim cut a hollow
                // in the shelf on both exposed sides of the boulder.
                16 => (18..21).contains(&x),
                _ => false,
            },
            Self::SpoilBank => x == 8 && (15..17).contains(&z),
            // At the shared edge both map owners see the same first
            // row of tall grass, even when only the north map is loaded.
            Self::LookoutRim => z == 24 && (8..11).contains(&x),
            Self::ShoreTrail => match z {
                0 | 1 => (8..11).contains(&x),
                19 | 20 => (14..18).contains(&x),
                _ => false,
            },
            // The six grass panels between the spring and the
            // two-column stair landing in the southeast corner.
            Self::Lester => (16..19).contains(&x) && (12..14).contains(&z),
            Self::WindTor => match z {
                4 => (19..25).contains(&x),
                5..=7 => (19..27).contains(&x),
                8..=9 => (19..28).contains(&x),
                10..=11 => (19..26).contains(&x),
                _ => false,
            },
        }
    }

    fn meets_soil(self, corner: IVec2) -> bool {
        [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::ONE]
            .into_iter()
            .any(|offset| self.soil(corner - offset))
    }

    fn lift(self, corner: IVec2) -> f32 {
        if self.meets_soil(corner) {
            self.rise(corner)
        } else if let Self::Preserve(bluff) = self {
            let weight = bluff.skirt(corner);
            if weight > 0. { self.rise(corner) * weight } else { 0. }
        } else if matches!(self, Self::ShoreTrail)
            && (52..56).contains(&corner.x)
            && (76..=86).contains(&corner.y)
        {
            // A grove instead of a rock wall closes the western end.
            // Continue the hillside under its trunks into the lower path.
            let d = Vec2::new((56 - corner.x) as f32, 1.6 * (corner.y - 84).max(0) as f32);
            let t = (1. - d.length() * 0.25).max(0.);
            self.rise(corner) * t * t * (3. - 2. * t)
        } else if matches!(self, Self::BeachClub)
            && ((12..16).contains(&corner.x) && (52..=64).contains(&corner.y)
                || (49..=52).contains(&corner.x) && (52..=68).contains(&corner.y))
        {
            // Both ends of the open ramp roll down through the pine
            // stands until they meet the outer face of the stone.
            let d = (16 - corner.x).max(corner.x - 48) as f32;
            let t = (1. - d * 0.25).clamp(0., 1.);
            self.rise(corner) * t * t * (3. - 2. * t)
        } else if matches!(self, Self::North)
            && (56..=71).contains(&corner.x)
            && (44..54).contains(&corner.y)
        {
            // The pines behind the upper outcrop continue the slope
            // to the clearing. Use all four forest rows before the lawn.
            let z = (corner.y - 44) as f32;
            let west = (60 - corner.x) as f32;
            let east = (corner.x - 68).max(0) as f32;
            // Continue under the center of the two-cell stone return.
            // Otherwise the last tree stands on a single near-vertical
            // strip between the high meadow and the bottom of the stair.
            let width = (72 - corner.x).min(2) as f32 * 0.5;
            let t = (z.max(west) / (4. + east)).clamp(0., 1.);
            self.rise(corner) * width * t * t * (3. - 2. * t)
        } else if matches!(self, Self::Quarry)
            && (64..=72).contains(&corner.x)
            && (60..=72).contains(&corner.y)
        {
            // The shore bends away to the west beside the lower pines.
            // Fan the slope out across that wider stand and ease it to
            // grade beneath the stone at the side of the flight.
            let reach = 4. + (corner.y - 64).clamp(0, 4) as f32;
            let dx = (72 - corner.x) as f32 / reach;
            let dz = (64 - corner.y).max(corner.y - 68).max(0) as f32 / 4.;
            let t = (1. - dx.hypot(dz)).max(0.);
            self.rise(corner) * t * t * (3. - 2. * t)
        } else {
            0.
        }
    }

    // This second outcrop stands on the upper grass itself. Its four
    // drawings across and two deep include the upper Rock Cut portal.
    fn upper_mouth(self, p: IVec2) -> bool {
        matches!(self, Self::North) && (52..=68).contains(&p.x) && (48..=56).contains(&p.y)
    }

    // The two solid ore drawings west of the quarry steps share a
    // retaining face. The cut is straight on the stair side only.
    fn stair_cheek(self, p: IVec2) -> bool {
        matches!(self, Self::Quarry) && p.x == 72 && (70..=74).contains(&p.y)
    }

    // Mixed blocks borrow a plain stone cap for their rock quadrants.
    // Their turns are two plots from a boundary of the drawing. Match the
    // actual ends of the shelf at the sign and behind the eastern stair.
    fn return_wear(self, p: Vec2) -> f32 {
        let (center, half_width, reach) = match self {
            Self::Preserve(bluff) => return bluff.exposure(p),
            Self::South => (Vec2::new(40., 62.), 2., 2.5),
            Self::North => (Vec2::new(71., 48.), 1., 1.75),
            // The two projecting ends are staggered by a whole drawing.
            // Keep the inside corner and the last walking squares intact.
            Self::IronSpur if p.x > 116. => (Vec2::new(120., 32.), 0., 3.6),
            Self::IronSpur => (Vec2::new(106., 36.), 6., 3.1),
            _ => return 0.,
        };
        let d = (p - center).abs() - Vec2::X * half_width;
        let t = (1. - d.length() / reach).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }

    // Limit relief to the actual ridge parcels.
    fn rim(self, p: IVec2) -> bool {
        let inside = |w, n, e, s| (w..=e).contains(&p.x) && (n..=s).contains(&p.y);
        match self {
            Self::Bench => inside(28, 8, 88, 40),
            Self::Preserve(bluff) => bluff.rim(p),
            Self::Valley => inside(68, 64, 88, 84),
            Self::Oak => inside(16, 52, 48, 76),
            Self::North => inside(20, 28, 84, 84),
            Self::South => inside(20, 8, 100, 64),
            Self::NeedleLake => inside(24, 36, 64, 64),
            Self::Birch => inside(48, 20, 88, 56),
            Self::Quarry => {
                inside(68, 40, 88, 84)
                    || inside(88, 68, 104, 84)
                    || inside(76, 32, 128, 48)
                    || inside(112, 44, 128, 52)
                    || inside(80, 12, 128, 32)
            }
            Self::SpoilBank => {
                inside(0, 20, 16, 32)
                    || inside(0, 40, 20, 52)
                    || inside(8, 48, 40, 60)
                    || inside(28, 60, 40, 84)
            }
            Self::IronSpur => {
                inside(100, 4, 116, 20)
                    || inside(100, 20, 120, 32)
                    || inside(100, 32, 112, 36)
            }
            Self::LookoutRim => inside(24, 92, 52, 96),
            Self::ShoreTrail => inside(24, 0, 52, 12) || inside(56, 80, 76, 88),
            Self::DuluthGarden => inside(72, 52, 116, 84),
            Self::Lester => inside(56, 44, 80, 52) || inside(60, 52, 80, 60),
            Self::WindTor => inside(72, 12, 116, 52),
            Self::Garden => inside(8, 8, 36, 12) || inside(8, 12, 40, 44),
            Self::BeachClub => inside(12, 64, 16, 84)
                || inside(16, 80, 48, 84)
                || inside(48, 68, 52, 84),
        }
    }
}

/// Cells of the enclosed garden, including its natural rock perimeter.
pub(super) fn duluth_garden(cell: IVec2) -> bool {
    Hill::DuluthGarden.rim(cell) && Hill::DuluthGarden.rim(cell + IVec2::ONE)
}

/// Stone facing at the edge of the two raised gym plazas. Keep boulders
/// elsewhere in town and the stair treads on their own surface treatment.
pub(super) fn plaza_rim(map: &str, p: IVec2, tile: &VisualTileSource) -> bool {
    let Some(hill @ (Hill::Garden | Hill::BeachClub)) = Hill::at(map) else {
        return false;
    };
    hill.rim(p)
        && matches!(tile.tileset_id.as_ref(), "johto" | "johto_modern")
        && matches!(tile.metatile_id, 0x68..=0x6d | 0x70 | 0x72)
}

/// Soil meets the stone walk at the crest of the planted hill. Where a
/// second cliff stands on that soil, the same grass lies at its foot.
pub(super) fn planted_edge(map: &str, rock: IVec2, ground: IVec2) -> bool {
    Hill::at(map).is_some_and(|hill| hill.soil(ground) && !hill.upper_mouth(rock))
}

/// The drawn mineral edge meets turf along a shared column. A minimum
/// wall thickness at this joint reads as a curb around the whole lawn.
pub(super) fn soil_contact(map: &str, corner: IVec2) -> bool {
    Hill::at(map).is_some_and(|hill| {
        matches!(hill, Hill::Preserve(_) | Hill::DuluthGarden)
            && hill.rim(corner)
            && hill.meets_soil(corner)
    })
}

/// Raise the terrain before its cache is published. Vertex deformation,
/// deferred foliage, stairs, actors and their shadows all read this datum.
pub(super) fn lift_ground(
    regions: &[TerraceSourceRegion],
    datum: &mut Option<Arc<VisualTerraceDatum>>,
) {
    let Some(datum) = datum else { return };
    for region in regions {
        let Some(hill) = Hill::at(&region.map) else { continue };
        let extent = hill.extent();
        if matches!(hill, Hill::Bench | Hill::Valley | Hill::Oak | Hill::IronSpur)
            || region.cells.len() != extent.element_product() as usize
        {
            continue;
        }
        let Some((origin, _, _)) = region.cells.first() else { continue };
        let origin = *origin;
        if !region.cells.iter().enumerate().all(|(i, (p, _, _))| {
            let at = i as u32;
            *p == origin + UVec2::new(at % extent.x, at / extent.x).as_ivec2()
        }) {
            continue;
        }
        let patch = origin - datum.origin;
        if patch.min_element() < 0 || (patch.as_uvec2() + extent).cmpgt(datum.size).any() {
            continue;
        }
        let data = Arc::make_mut(datum);
        let heights = Arc::make_mut(&mut data.levels);
        for (position, _, _) in &region.cells {
            let local = *position - origin;
            if matches!(hill, Hill::DuluthGarden) && !duluth_garden(local) {
                continue;
            }
            let at = *position - data.origin;
            let i = at.y as usize * data.size.x as usize + at.x as usize;
            let corners = [IVec2::ZERO, IVec2::Y, IVec2::ONE, IVec2::X];
            for (height, offset) in heights[i].iter_mut().zip(corners) {
                *height += hill.lift(local + offset) * SOURCE_TILE_HEIGHT / JUMP_LEDGE_HEIGHT;
            }
        }
    }
}

/// A separate boulder can sit on a planted shelf, inside the stone
/// terrace in the valley, or in the lower grass at the quarry.
pub(super) fn erratic_site(map: &str, p: IVec2) -> bool {
    Hill::at(map).is_some_and(|hill| {
        hill.rim(p)
            && (hill.soil(p)
                || matches!(hill, Hill::Valley | Hill::IronSpur)
                || (matches!(hill, Hill::Quarry)
                    && (p.y < 32 || p.y / 4 == 19)))
    })
}

// A rubbed basal socket keeps a free-standing boulder rooted in a
// sloping terrace. A rock joined to the side of the hill retains the
// complete rise. Both profiles taper to zero at the walking perimeter.
fn erratic(source: &VisualTileSource, p: IVec2, map: &str) -> f32 {
    let x = source.subtile_column;
    let z = source.subtile_row;
    if source.metatile_id != 0x0a
        || !matches!(source.tileset_id.as_ref(), "johto" | "johto_modern")
        || !(1..4).contains(&x)
        || !(1..4).contains(&z)
    {
        return 0.;
    }
    let center = p + IVec2::new(2 - i32::from(x), 2 - i32::from(z));
    let lean = cave_cliff::slab(center.x as f32 * 0.24, center.y as f32 * 0.38);
    let q = (p - center).as_vec2() + Vec2::new(-lean * 0.5, lean * 0.34);
    let span = (1. - (0.30 * q.x * q.x + 0.22 * q.y * q.y)).max(0.);
    if erratic_site(map, center) {
        0.24 * span
    } else {
        (0.94 + lean * 0.66) * span.sqrt()
    }
}

// Take a little more off an exposed end than off a straight run. Measure
// from the tip in the native drawing, including the last row and column
// of the tile. An inside turn, a doorway and a stair all keep their seats.
pub(super) fn corner_wear<'a>(
    corner: IVec2,
    grid: &GridGeometry,
    source: impl Fn(usize) -> &'a VisualTileSource,
) -> f32 {
    let mut wear = 0_f32;
    for offset in [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::ONE] {
        let cell = corner - offset;
        if cell.x < 0 || cell.y < 0 || cell.x >= grid.width as i32 || cell.y >= grid.height as i32 {
            continue;
        }
        let tile = source(cell.y as usize * grid.width + cell.x as usize);
        if !matches!(tile.tileset_id.as_ref(), "johto" | "johto_modern") {
            continue;
        }
        let tip = match tile.metatile_id {
            0x6a => IVec2::ZERO,
            0x6b => IVec2::new(4, 0),
            0x6c => IVec2::new(0, 4),
            0x6d => IVec2::splat(4),
            _ => continue,
        };
        let subtile = IVec2::new(i32::from(tile.subtile_column), i32::from(tile.subtile_row));
        let radius = (subtile + offset - tip).as_vec2().length();
        let t = (1. - radius / 2.7).clamp(0., 1.);
        wear = wear.max(t * t * (3. - 2. * t));
    }
    wear
}

/// Rock shaping runs before the common terrain lift. Supply just the
/// remaining thickness at each rim sample, leaving the outer toe rooted.
pub(super) fn rim_height<'a>(
    corner: IVec2,
    origin: [i32; 2],
    regions: &[VisualSourceRegion],
    grid: &GridGeometry,
    depth: f32,
    roof: f32,
    walking: impl Fn() -> bool,
    source: &impl Fn(usize) -> (&'a VisualTileSource, CellShape),
) -> Option<f32> {
    let (hill, p, map) = regions.iter().find_map(|region| {
        let hill = Hill::at(&region.map_id)?;
        let local = corner + IVec2::from_array(origin) - region.origin;
        (region.size == hill.extent() && hill.rim(local)).then_some((hill, local, &region.map_id))
    })?;
    let chart = hill.chart(p.as_vec2());
    let grain = cave_cliff::slab(chart.x * 0.23, chart.y * 0.21);
    if hill.upper_mouth(p) {
        // Roll down toward the west trail and wear the four tips away
        // on both axes. The walk beneath the arch already has its lift.
        let flank = chart - Vec2::new(60., 52.);
        let bend = (flank.abs() - Vec2::new(5., 1.)).max(Vec2::ZERO).length();
        let t = (depth.min(3. - bend) / 3.).clamp(0., 1.);
        let block = cave_cliff::slab(chart.x * 0.49 - 6., chart.y * 0.38 + 4.);
        let crown = 3.32 + 0.135 * flank.x + 0.57 * grain + 0.44 * block;
        let rise = crown * t * (2. - t);
        let arch = roof / grid.tile_height;
        // A smooth maximum retains the full roof while blending into
        // the low shoulders without a second peak over the lintel.
        let join = (0.86 - (arch - rise).abs()).max(0.);
        let cap = 0.17 + 0.09 * block + rise.max(arch) + join * join / (4. * 0.86);
        return Some(cap * grid.tile_height);
    }
    let lift = hill.lift(p);
    if hill.stair_cheek(p) {
        // The sleepers descend between the walk above row 70 and the
        // landing below row 73. Pull the cheek up under their outer ends.
        let upper = hill.rise(IVec2::new(73, 69));
        let lower = hill.rise(IVec2::new(73, 75));
        let t = (p.y - 70) as f32 * 0.25;
        let bed = upper + (lower - upper) * t;
        return Some((bed - lift + 0.024).max(0.004) * grid.tile_height);
    }
    let rise = hill.rise(p);
    if matches!(hill, Hill::North)
        && (70..=72).contains(&p.x)
        && (48..54).contains(&p.y)
        && !walking()
    {
        // The two-cell return beside the eastern stair is too narrow for
        // two opposing slopes. Roll one shoulder out of the high meadow,
        // then let the nose fall away around the tree at its northern tip.
        let east = (chart.x - 70.) * 0.5;
        let north = ((51. - chart.y) / 3.).clamp(0., 1.);
        let base = ((54. - chart.y) * 0.5).clamp(0., 1.);
        let flank = ((chart.x - 71.).abs() * 0.87).powi(2);
        let wear = 0.40 * east * east * base
            + 0.26 * north * north
            + 0.18 * north * flank;
        let crest = rise * (1. - wear) + 0.044 + 0.056 * grain;
        return Some((crest - lift).max(0.025) * grid.tile_height);
    }
    let remaining = rise - lift;
    let relief = if corner.x < grid.width as i32 && corner.y < grid.height as i32 {
        let (tile, _) = source(corner.y as usize * grid.width + corner.x as usize);
        erratic(tile, p, map)
    } else {
        0.
    };
    // Lower and round only the two-cell blocked shoulder. Carry the
    // walk right up to the first tread. At an entrance the headroom is
    // measured on the same source grid as the top of the stone arch.
    let lip = if lift > 0. && remaining == 0. {
        // Subpixel clearance at a grass contact. A raised vertical
        // strip here picks up the blue skylight across the whole lawn.
        0.004 + grain * 0.002
    } else if lift > 0. {
        0.025 + grain * 0.018
    } else {
        0.14 + grain * 0.085
    };
    let shoulder = if remaining == 0. || walking() {
        0.
    } else {
        let t = (1. - depth * 0.5).clamp(0., 1.);
        let fracture = cave_cliff::slab(chart.x * 0.54 - 6., chart.y * 0.44 + 9.);
        let turn = corner_wear(corner, grid, |i| source(i).0).max(hill.return_wear(chart));
        let slope = (0.43 + grain * 0.17 + fracture * 0.11 + turn * 0.24).min(0.82);
        remaining.min(4.) * slope * t * (0.68 + 0.32 * t)
    };
    let ceiling = (roof - lift * grid.tile_height).max(0.);
    let mut cap = remaining + lip + relief - shoulder;
    if let Hill::Preserve(bluff) = hill {
        cap += (remaining + 0.012 - cap) * bluff.retaining_face(p);
    }
    Some((cap * grid.tile_height).max(ceiling))
}

/// Shave the outer shoulders most deeply where two exposed planes meet.
/// The support mask is applied after this displacement. Even a two-cell
/// wall retains a top and the lower edge remains on its original contour.
pub(super) fn shoulder<'a>(
    map: Option<&str>,
    corner: Vec2,
    cut: Vec2,
    cell: IVec2,
    grid: &GridGeometry,
    source: impl Fn(usize) -> &'a VisualTileSource,
) -> (Vec2, f32) {
    if cut.length_squared() < 0.0001 {
        return (cut, 0.);
    }
    let local = corner.as_ivec2();
    let Some(hill) = map.and_then(Hill::at).filter(|hill| hill.rim(local)) else {
        // On a narrow river spur the inside quarter can be walkable.
        // Round only its outside tip, leaving both straight banks seated.
        let turn = (cut.abs().min_element() * 6.).min(1.);
        if map.is_some_and(|id| id.starts_with("MnR11C")) {
            if turn > 0. {
                let wear = corner_wear(cell, grid, &source);
                if wear > 0. {
                    return (cut.lerp(cut.signum() * 0.68, wear * turn), 0.44);
                }
            }
            // Broad northern ledges above the trees have two blocked
            // rows. Scallop the shoulder between the ends, leaving the
            // shared walking edge of the upper shelf where it was.
            if cut.y > 0.
                && cell.min_element() >= 0
                && cell.x < grid.width as i32
                && cell.y < grid.height as i32
            {
                let tile = source(cell.y as usize * grid.width + cell.x as usize);
                if tile.tileset_id.as_ref() == "johto"
                    && tile.metatile_id == 0x70 && tile.subtile_row < 2
                {
                    let flute = cave_cliff::slab(0.28 * corner.x - 19., 0.24 * corner.y);
                    let bend = (cut.y * (2.3 + 1.27 * flute)).min(0.79);
                    return (Vec2::new(cut.x, bend), 0.43 + 0.21 * flute);
                }
            }
        }
        return (cut, 0.);
    };
    // Insetting the top of a freestanding wall rounds its profile. Along
    // a planted crest it would expose the flat support behind the slope.
    // Keep the second outcrop free to curve above its own high meadow.
    // The two rows behind the grass here carry the pine in the top
    // quarter of the same drawing. Its roots sit on the rising bank.
    let pine = matches!(hill, Hill::North) && local.x == 70 && (48..50).contains(&local.y);
    if hill.stair_cheek(local)
        || matches!(hill, Hill::Preserve(bluff) if bluff.beside_steps(local))
        || ((hill.meets_soil(local) || pine) && !hill.upper_mouth(local))
    {
        return (Vec2::ZERO, 0.);
    }
    let corner = hill.chart(corner);
    let cleft = cave_cliff::slab(0.42 * corner.x + 13., 0.38 * corner.y - 17.);
    let shelf = cave_cliff::slab(0.13 * corner.x - 7., 0.15 * corner.y + 25.);
    let turn = (cut.abs().min_element() * 2.6).min(1.);
    let lean = 1.52 + turn * 0.62 + cleft * 0.54;
    let limit = Vec2::splat(0.78 + 0.06 * turn);
    let mut inward = (cut * lean).clamp(-limit, limit);
    if turn > 0. {
        // Bend the footprint over the same two blocked rows as the crest.
        // Keep both axes inside their cells, even on a narrow return.
        let mixed = hill.return_wear(corner);
        let wear = corner_wear(cell, grid, &source).max(mixed);
        let arc = if matches!(hill, Hill::North) && mixed > 0. {
            // Reserve a broad enough crest on the two-plot-wide spur.
            0.51 + 0.06 * wear
        } else {
            0.52 + 0.35 * wear.powi(3)
        };
        let blend = (wear * 1.72).min(1.) * (turn * 2.).min(1.);
        inward = inward.lerp(cut.signum() * arc, blend);
        // Where two faces meet on an inside turn, ease the setback
        // along the diagonal. Both walls still lean into the rock.
        for dx in 0..=1 {
            let p = cell - IVec2::new(dx, 1);
            if p.min_element() < 0 || p.x >= grid.width as i32 || p.y >= grid.height as i32 {
                continue;
            }
            let tile = source(p.y as usize * grid.width + p.x as usize);
            if matches!(tile.tileset_id.as_ref(), "johto" | "johto_modern")
                && matches!(
                    (dx, tile.metatile_id, tile.subtile_column, tile.subtile_row),
                    (0, 0x6e, 0, 3) | (1, 0x6f, 3, 3)
                )
            {
                inward *= 0.46;
                break;
            }
        }
    }
    (inward, 0.47 + shelf * 0.55 + cleft * 0.11)
}
