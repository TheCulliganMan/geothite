//! North Shore cascades and the St. Anthony spillway. Heights are in visual cells above
//! the receiving pool. Springs run down a slight grade to the first lip.
//! Shelves between successive drops and their receiving pools stay level.
//! Banks, trees and actor supports share the same grade as the stream.

use std::sync::Arc;

use bevy::math::{IVec2, Vec2, Vec4};
use crystal_render_api::{VisualSourceRegion, VisualTerraceDatum, VisualWorldFrame};

use super::TerraceSourceRegion;
use crate::mesh::new_bark::meadow_noise;
use crate::minnesota;
use crate::profile::{JUMP_LEDGE_HEIGHT, SOURCE_TILE_HEIGHT};

#[path = "baptism.rs"]
mod baptism;
#[path = "mill_pond.rs"]
mod mill_pond;
#[path = "sawtooth.rs"]
mod sawtooth;

/// Each channel is a half-open span across the same 2D waterfall drawing.
#[derive(Clone, Copy)]
struct Fall {
    channels: &'static [[i32; 2]],
    lip: i32,
    rows: i32,
    height: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bank {
    Gorge,
    Cabin,
    Mill,
}

struct River {
    // Source coordinates are 8-pixel cells in the local route chunk.
    // Outer edges of the upper catchment, including both bends.
    pool: [i32; 2],
    // First rising bank and first wet edge, measured downstream.
    approach: [i32; 2],
    banks: [i32; 2],
    drops: &'static [Fall],
    bank: Bank,
}

const BAPTISM_MAP: &str = "MnR11C00R00";
const BAPTISM: River = River {
    pool: [36, 44],
    approach: [0, 16],
    banks: [21, 64],
    drops: &[Fall { channels: &[[36, 40]], lip: 40, rows: 12, height: 6.6 }],
    bank: Bank::Cabin,
};
const GORGE: River = River {
    pool: [36, 48],
    // The forest behind the spring begins below the north lookout.
    // Carry the slope through those trees up to the first wet edge.
    approach: [12, 28],
    banks: [27, 60],
    drops: &[Fall { channels: &[[40, 44]], lip: 36, rows: 12, height: 5.8 }],
    bank: Bank::Gorge,
};
const TEMPERANCE: River = River {
    pool: [32, 40],
    // The water begins at the map seam. The last four rows of woods
    // and rock on the approach from the north belong to this ridge.
    approach: [-16, 0],
    banks: [24, 53],
    drops: &[
        Fall { channels: &[[36, 40]], lip: 8, rows: 4, height: 2.9 },
        Fall { channels: &[[36, 40]], lip: 16, rows: 4, height: 2.4 },
    ],
    bank: Bank::Gorge,
};
const KNIFE: River = River {
    pool: [44, 52],
    // There is another outlet immediately north of this dividing ridge.
    approach: [32, 36],
    banks: [33, 62],
    drops: &[Fall { channels: &[[48, 52]], lip: 44, rows: 4, height: 2.6 }],
    bank: Bank::Gorge,
};
const STONEY_POINT: River = River {
    pool: [36, 48],
    // The high stand south of the trail bend is on the adjacent sheet.
    approach: [-20, 0],
    banks: [24, 59],
    drops: &[
        Fall { channels: &[[40, 44]], lip: 8, rows: 8, height: 4.4 },
        Fall { channels: &[[44, 48]], lip: 20, rows: 4, height: 2.3 },
    ],
    bank: Bank::Gorge,
};
const LESTER: River = River {
    pool: [52, 60],
    approach: [42, 56],
    banks: [40, 68],
    drops: &[Fall { channels: &[[56, 60]], lip: 64, rows: 12, height: 5.2 }],
    bank: Bank::Gorge,
};

const KETTLE: River = River {
    pool: [16, 36],
    approach: [0, 8],
    banks: [6, 48],
    drops: &[Fall {
        channels: &[[16, 24], [28, 36]],
        lip: 12,
        rows: 8,
        height: 4.6,
    }],
    bank: Bank::Gorge,
};

// The city pool begins at the bend behind the floating boom. The same
// surface continues east under the bridge and north through Route 5.
const ST_ANTHONY: River = River {
    pool: [64, 76],
    approach: [-15, -8],
    banks: [57, 80],
    drops: &[Fall { channels: &[[64, 72]], lip: 12, rows: 8, height: 2.6 }],
    bank: Bank::Mill,
};

fn rivers(map: &str) -> &'static [River] {
    match map {
        "MnMinneapolis" => &[ST_ANTHONY],
        "MnDevilsKettle" => &[KETTLE],
        BAPTISM_MAP => &[BAPTISM],
        "MnR11C00R01" => &[GORGE],
        "MnR11C00R02" => &[TEMPERANCE, KNIFE],
        "MnR11C00R03" => &[STONEY_POINT, LESTER],
        _ => &[],
    }
}

fn ease(a: f32, b: f32, p: f32) -> f32 {
    let t = ((p - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Each reach uses one rectangle and one vector describing its centerline.
/// All eight reaches of the connected North Shore fit in a single view.
/// The Kettle and St. Anthony are on separate maps.
pub(crate) const CURRENT_VECTORS: usize = 16;

/// Register each reach through its landing, in source coordinates. The two
/// signs on width and length select a double bend and a mill spillway in
/// `stream_at`. This keeps all eight reaches in the existing uniform.
pub(crate) fn river_currents(frame: &VisualWorldFrame) -> [Vec4; CURRENT_VECTORS] {
    let mut vectors = [Vec4::ZERO; CURRENT_VECTORS];
    if frame.terrace_datum.is_none() {
        return vectors;
    }
    let mut slots = vectors.chunks_exact_mut(2);
    let mut register = |map: &str, origin: IVec2| {
        for river in rivers(map) {
            let mut head = river.approach[1];
            let mut preceding = None;
            for fall in river.drops {
                for &[left, right] in fall.channels {
                    let outlet = (left + right) as f32 * 0.5;
                    let half = (right - left) as f32 * 0.5;
                    let [west, east] = if let Some((lo, hi)) = preceding {
                        // The upper chute at Stoney Point is one channel
                        // west of the lower chute. Keep the full elbow.
                        [left.min(lo), right.max(hi)]
                    } else if fall.channels.len() > 1 {
                        // Each branch of the Kettle has its own spring.
                        [left, right]
                    } else {
                        river.pool
                    };
                    let min = origin + IVec2::new(west, head);
                    let max = origin + IVec2::new(east, fall.lip);
                    let foot = max + IVec2::new(0, fall.rows);
                    if foot.cmplt(frame.grid_origin).any()
                        || min.cmpgt(frame.grid_origin + frame.grid_size.as_ivec2()).any()
                    {
                        continue;
                    }
                    let Some(pair) = slots.next() else { return };
                    let from = if river.bank == Bank::Cabin {
                        outlet
                    } else if let Some((lo, hi)) = preceding {
                        (lo + hi) as f32 * 0.5
                    } else {
                        (west + east) as f32 * 0.5
                    };
                    let rows = fall.rows as f32;
                    pair[0] = Vec4::new(min.x as f32, min.y as f32, max.x as f32, max.y as f32);
                    pair[1] = Vec4::new(
                        from + origin.x as f32,
                        outlet + origin.x as f32,
                        if river.bank == Bank::Cabin { -half } else { half },
                        if river.bank == Bank::Mill { -rows } else { rows },
                    );
                }
                head = fall.lip + fall.rows;
                preceding = fall.channels.first().map(|&[lo, hi]| (lo, hi));
            }
        }
    };
    if frame.source_regions.is_empty() {
        register(&frame.map_id, IVec2::ZERO);
    } else {
        for region in frame.source_regions.iter() {
            register(&region.map_id, region.origin);
        }
    }
    vectors
}

impl Fall {
    fn remaining(self, x: f32, z: f32, bank: Bank) -> f32 {
        let mut across = 1.;
        for span in self.channels {
            let [left, right] = span.map(|v| v as f32);
            if x > left && x < right {
                across = (x - left) * 2. / (right - left) - 1.;
                break;
            }
        }
        let t = ((z - self.lip as f32) / self.rows as f32).clamp(0., 1.);
        if bank == Bank::Mill {
            // St. Anthony's horseshoe crest curves upstream in the middle.
            // Follow the apron into a common, level tailwater. Match the
            // crest in the foam shader without moving either walkable end.
            let wing = across * across;
            let apron = ease(0.045 + 0.21 * wing, 0.78 + 0.085 * wing, t);
            // Both terms must reach exactly zero at the toe. Subtracting
            // two rounded weights from one left a negative terrace corner.
            return self.height * (0.93 * (1. - apron) + 0.07 * (1. - t));
        }
        // In a natural chute the swifter central tongue carries farther.
        let bow = (1. - across * across) * (0.078 + 0.043 * across);
        let plunge = ease(0.13 + bow, 0.68 + bow, t);
        self.height * (1. - 0.88 * plunge * plunge - 0.12 * t)
    }

    fn complete(self, region: &TerraceSourceRegion, origin: IVec2) -> bool {
        // Source regions are row-major. Check the coordinates as well
        // so a clipped or unrelated drawing cannot raise the whole basin.
        let stride = region.cells.iter().take_while(|(p, _, _)| p.y == origin.y).count();
        self.channels.iter().all(|&[left, right]| {
            (self.lip..self.lip + self.rows).all(|z| {
                (left..right).all(|x| {
                    let i = z as usize * stride + x as usize;
                    region.cells.get(i).is_some_and(|(at, source, _)| {
                        *at == origin + IVec2::new(x, z) && minnesota::rapids(source)
                    })
                })
            })
        })
    }
}

impl River {
    fn pool_start(&self) -> i32 {
        let last = self.drops.last().expect("a river has a downstream drop");
        last.lip + last.rows
    }

    fn end(&self) -> i32 {
        self.pool_start() + if self.bank == Bank::Cabin { 8 } else { 0 }
    }

    fn covers(&self, p: IVec2) -> bool {
        (self.banks[0]..self.banks[1]).contains(&p.x)
            && (self.approach[0]..self.end()).contains(&p.y)
    }

    // Keep the steepest water inside the gorge. On a trail alongside
    // the channel, spend the same descent over a much longer approach.
    fn bank_height(&self, x: f32, z: f32, water: f32) -> f32 {
        let [west, east] = self.pool.map(|v| v as f32);
        let mut distance = (x - x.clamp(west, east)).abs();
        if let [fall] = self.drops
            && fall.channels.len() > 1
        {
            // At the Kettle the trails descend from the springs to the
            // plunge pool. Above the impact they are below the lip, then
            // briefly above the foam. Keep both chutes and the spur fixed.
            let head = self.approach[1] as f32;
            let run = 1. - ease(head, self.pool_start() as f32, z);
            let trail = fall.height * 0.84 * run;
            return water + (trail - water) * ease(0., 2.5, distance);
        }
        // The broad headwater narrows over the rock face. A middle
        // pool between two drops stays level across its full width.
        if let [fall] = self.drops
            && let [[left, right]] = fall.channels
        {
            let lip = fall.lip as f32;
            let turn = ease(lip, lip + 3.5, z);
            let bank = (x - x.clamp(*left as f32, *right as f32)).abs();
            distance += (bank - distance) * turn;
        }
        let start = self.drops[0].lip as f32;
        // On the dry flanks of the five inland springs, broaden a rib in
        // one direction and cut a cove on its lee side. Let the rock fall
        // away sooner behind an outside corner. The water, the entire lip
        // and the trail running down beside the fall keep their grades.
        let head = self.approach[1] as f32;
        if self.bank == Bank::Gorge && z < head {
            // The dry headland narrows toward the ridge. Round the two
            // inland corners before fitting the outcrop to its flanks.
            let back = ease(0., (head - self.divide()).max(2.), head - z);
            let inside = (x - west).min(east - x);
            let turn = 1. - ease(-1., 3.6, inside);
            distance += turn * back * (east - west) * 0.15;
        }
        if self.bank == Bank::Gorge && distance > 0. && z < start {
            let along = z + 0.38 * x;
            let rib = meadow_noise(x * 0.083 + 12., along * 0.16);
            let cleft = meadow_noise(x * 0.178, along * 0.21 + 31.);
            let end = ease(0., 5., head - z);
            let falloff = ease(0., 3.7, start - z);
            let variation = (0.93 * rib + 0.43 * cleft + 0.49 * end).clamp(-0.44, 0.76);
            distance *= 1. + variation * falloff;
        }
        let high: f32 = self.drops.iter().map(|d| d.height).sum();
        let trail = high * 0.47 * (1. - ease(start - 5., self.end() as f32, z));
        // A high, straight turf seam along the chute leaves a pronounced
        // diagonal from one corner of a trail tile to the next. Once
        // past the lip, put most of the fall into the narrow rock margin
        // so a walker beside the water descends more gradually.
        let beside = ease(start - 1., start + 3., z);
        let margin = ease(-0.88 * beside, 4. - 1.24 * beside, distance);
        let near = ease(-0.88 * beside, 4. - 1.24 * beside, 0.);
        let blend = (margin - near) / (1. - near);
        water + (trail - water).min(0.) * blend
    }

    // A spring comes out below the divide. Knife River only has two
    // walking squares between its source and the preceding outlet.
    fn divide(&self) -> f32 {
        let [start, head] = self.approach.map(|v| v as f32);
        match self.bank {
            Bank::Cabin => head - 5.,
            Bank::Gorge => head - ((head - start) * 0.34).min(6.5),
            Bank::Mill => head,
        }
    }

    // Carry the slant of the forest ridge over bare basalt. The shortest
    // saddle has only four rows between the previous runout and the first
    // wet cell, so keep both its uphill and downhill sides inside that gap.
    fn ridge_row(&self, x: f32) -> f32 {
        let mid = self.divide();
        if self.bank != Bank::Gorge || self.drops[0].channels.len() > 1 {
            return mid;
        }
        let [start, head] = self.approach.map(|v| v as f32);
        let reach = (0.14 * (head - start)).min(2.4);
        let dx = x - (self.pool[0] + self.pool[1]) as f32 * 0.5;
        let split = meadow_noise(0.18 * x + 7., 0.27 * head);
        mid - (0.33 * dx + 1.55 * split).clamp(-reach, reach)
    }

    fn approach_weight(&self, x: f32, z: f32) -> f32 {
        if z >= self.approach[1] as f32 {
            return 1.;
        }
        ease(self.approach[0] as f32, self.ridge_row(x), z)
    }

    fn spring(&self, x: f32, z: f32) -> f32 {
        let lip = self.drops[0].lip as f32;
        if z >= lip {
            return 0.;
        }
        match self.bank {
            Bank::Mill => 0.,
            Bank::Cabin => baptism::spring(x, z),
            Bank::Gorge => {
                let [start, head] = self.approach.map(|v| v as f32);
                let run = lip - head;
                let t = ((lip - z) / run).min(1.);
                // Slightly faster across the last stones. The cross-stream
                // level is constant, including the corners at the lip.
                let grade = 0.032 + 0.006 * self.drops[0].height;
                let stream = run * grade * t * (1.23 - 0.23 * t);
                let crest = 1. - ease(self.ridge_row(x), head, z);
                let fold = meadow_noise(x * 0.23 + 3., z * 0.16);
                stream + crest * (head - start).min(15.) * (0.108 + 0.043 * fold)
            }
        }
    }

    // The ledge solver on either side of a gorge can extrapolate a
    // different terrace through its upper spring. Bring that background
    // relief to the same datum as the lower pool before adding the drop.
    // The river meets every surrounding slope at its untouched height.
    fn basin(&self, p: IVec2) -> f32 {
        let [x, z] = p.as_vec2().to_array();
        let [west, east] = self.pool.map(|v| v as f32);
        let end = self.end() as f32;
        let across = ease(self.banks[0] as f32, west, x)
            * (1. - ease(east, self.banks[1] as f32, x));
        across * self.approach_weight(x, z) * (1. - ease(end - 5., end, z))
    }

    fn height(&self, p: IVec2) -> f32 {
        let [x, z] = p.as_vec2().to_array();
        let [west, east] = self.pool.map(|v| v as f32);
        let [start, head] = self.approach.map(|v| v as f32);
        // Recess the bank behind the forest spring in broad folds.
        // Keep the waterline and both ends of the slope pinned.
        let mut inflow = self.approach_weight(x, z);
        if self.bank == Bank::Gorge && head - start >= 16. && z < head {
            let fold = meadow_noise(0.22 * x + 17., 0.07 * z + 6.);
            inflow += inflow * (1. - inflow) * (0.87 * fold - 0.12);
        }
        let drops: f32 = self.drops.iter().map(|d| d.remaining(x, z, self.bank)).sum();
        let water = drops + self.spring(x, z);
        let mut left = ease(self.banks[0] as f32, west, x);
        if self.bank == Bank::Cabin && x < west {
            // The spruce on the west bank sit on a lower shoulder.
            // Let the last few cells of basalt carry more of the rise.
            let reach = 6.8 + 2.1 * meadow_noise(5., z * 0.23);
            let weight = 0.53 * ease(25., 40., z);
            left += (ease(west - reach, west, x) - left) * weight;
        }
        let right = if self.bank == Bank::Cabin {
            baptism::east_bank(x, z, water)
        } else {
            self.bank_height(x, z, water) * (1. - ease(east, self.banks[1] as f32, x))
        };
        inflow * left * right
    }
}

/// Height under the western end of the grass shelf above Lester River.
/// The first stone on the shelf also forms the lip of the upper pool.
pub(in crate::mesh) fn lester_approach(p: IVec2) -> f32 {
    if LESTER.covers(p) { LESTER.height(p) } else { 0. }
}

/// True on the first low row beyond the steepest part of a fall.
/// Split channels and offset terraces have separate impact lines.
pub(crate) fn spray_landing(map: &str, p: IVec2) -> bool {
    rivers(map).iter().any(|river| {
        river.drops.iter().any(|drop| {
            p.y == drop.lip + drop.rows * 4 / 5
                && drop.channels.iter().any(|&[left, right]| (left..right).contains(&p.x))
        })
    })
}

/// These reaches follow the shared corner field. Unrelated lakes and
/// Superior itself keep the ordinary level-water rules.
pub(in crate::mesh) fn flowing(map: &str, p: IVec2) -> bool {
    rivers(map).iter().any(|river| river.covers(p)) || mill_pond::contains(map, p)
}

/// Position of a wet cell inside the spring. The shoulders at the
/// closed end can intrude farther than the stones beside the throat.
#[derive(Clone, Copy)]
pub(in crate::mesh) struct Headwater {
    pub row: i32,
    pub to_lip: i32,
    pub spur: f32,
    /// Signed distance from the channel, zero within the falling sheet.
    pub spill_offset: f32,
    banks: [i32; 2],
}

impl Headwater {
    // Measure from the center of the outermost wet cell. The endpoints
    // of two adjacent segments then sample exactly the same distance.
    pub(in crate::mesh) fn from_edge(self, offset: f32) -> f32 {
        let [left, right] = self.banks;
        (left as f32 + offset).min(right as f32 - offset).max(0.)
    }
}

/// Use the wet side's chart at a source boundary. The northern shore
/// of two springs belongs to the preceding route section.
pub(in crate::mesh) fn headwater(map: &str, wet: IVec2) -> Option<Headwater> {
    for river in rivers(map) {
        let head = river.approach[1];
        let drop = river.drops[0];
        if river.bank == Bank::Mill || !(head..drop.lip).contains(&wet.y) {
            continue;
        }
        let [left, right] = if drop.channels.len() > 1 {
            *drop.channels.iter().find(|span| (span[0]..span[1]).contains(&wet.x))?
        } else if river.bank == Bank::Cabin && wet.y < head + 8 {
            drop.channels[0]
        } else {
            river.pool
        };
        if (left..right).contains(&wet.x) {
            // The exposed end of a basalt rib, in the spring's chart.
            // Use the wet chart for both faces, including across a seam.
            // Knife has only a low saddle, while the long ridge over
            // Stoney Point breaks through at the east end of the pool.
            let (peak, reach, rise) = match (map, head) {
                ("MnR11C00R01", _) => (40., 3.7, 1.16),
                ("MnR11C00R02", 0) => (32.5, 4.5, 1.28),
                ("MnR11C00R02", _) => (49.5, 2.9, 0.61),
                ("MnR11C00R03", 0) => (46., 4.1, 1.56),
                ("MnR11C00R03", _) => (53.5, 3.2, 1.04),
                _ => (0., 1., 0.),
            };
            let row = wet.y - head;
            let offset = Vec2::new(wet.x as f32 + 0.5 - peak, row as f32 * 1.21);
            let spill_offset = match (river.bank, drop.channels) {
                (Bank::Gorge, &[[a, b]]) => {
                    let x = wet.x as f32 + 0.5;
                    x - x.clamp(a as f32, b as f32)
                }
                _ => 0.,
            };
            return Some(Headwater {
                row,
                to_lip: drop.lip - wet.y,
                spur: rise * (1. - ease(0., reach, offset.length())),
                spill_offset,
                banks: [wet.x - left, right - 1 - wet.x],
            });
        }
    }
    None
}

/// The narrow strip of gravel around the springs, intermediate pools
/// and the elbows below the gorges. The cabin's wooded cove has a
/// low, water-worn bank all the way from the plunge to the outlet.
pub(in crate::mesh) fn gravel(map: &str, p: IVec2) -> bool {
    rivers(map).iter().any(|river| {
        let bottom = river.pool_start();
        if river.bank == Bank::Gorge && (bottom..bottom + 6).contains(&p.y) {
            return (river.pool[0] - 3..=river.pool[1] + 4).contains(&p.x);
        }
        river.covers(p)
            && (river.pool[0] - 1..=river.pool[1]).contains(&p.x)
            && p.y >= river.approach[1]
            && river.drops.iter().any(|d| p.y < d.lip)
    })
}

/// Grade each winding outlet through its crossing. The neighboring
/// spring and high trail keep their own rock profile.
pub(super) fn outlet(map: &str, p: IVec2) -> bool {
    rivers(map).iter().any(|river| {
        let foot = river.pool_start();
        let end = match (map, foot) {
            (BAPTISM_MAP, 52) => 89,
            ("MnR11C00R01", 48) => 65,
            ("MnR11C00R02", 20) => 36,
            ("MnR11C00R02", 48) => 61,
            ("MnR11C00R03", 24) => 44,
            ("MnR11C00R03", 76) => 93,
            _ => return false,
        };
        (foot - 4..end).contains(&p.y) && p.x >= river.banks[0]
            && (p.y >= foot || p.x < river.banks[1] + 5)
    })
}

/// Wear the ridge down to the traversable stone at the spring. Blend
/// across the last few blocked cells, including around the back of a
/// ledge. A binary mask there leaves a thin fin beside a gentle slope.
pub(in crate::mesh) fn landing(
    p: IVec2,
    regions: &[VisualSourceRegion],
    datum: Option<&VisualTerraceDatum>,
) -> f32 {
    let Some(datum) = datum else { return 0. };
    let mut margin = 0_f32;
    for region in regions {
        let local = p - region.origin;
        for river in rivers(&region.map_id) {
            // Include the back of a freestanding spring. Sampling only
            // its shoreline left the first two solid rows at full
            // mountain height on top of the already raised catchment.
            let [start, head] = river.approach;
            let back = if river.bank == Bank::Gorge {
                start.max(head - 8)
            } else {
                head - 2
            };
            let west = IVec2::new(river.pool[0] - 4, back);
            let east = IVec2::new(river.pool[1] + 4, river.end());
            let d = local - local.clamp(west, east);
            margin = margin.max(1. - ease(0., 16., d.length_squared() as f32));
        }
    }
    if margin == 0. {
        return 0.;
    }

    // Footprints are row-major and extend one cell east and south.
    let plots = &datum.walkable_mineral;
    let start = plots.partition_point(|q| q.y < p.y - 4);
    let mut nearest = 16;
    for &q in &plots[start..] {
        if q.y > p.y + 3 {
            break;
        }
        let d = p - p.clamp(q, q + IVec2::ONE);
        nearest = nearest.min(d.length_squared());
        if nearest == 0 {
            break;
        }
    }
    margin * (1. - ease(0., 4., (nearest as f32).sqrt()))
}

/// Exposure to spray along a fall, fading into the woods and upper bank.
/// Use the drawn channel in map coordinates even in a cropped scene.
pub(in crate::mesh) fn exposure(map: &str, [x, z]: [f32; 2]) -> f32 {
    let mut wet = 0_f32;
    for river in rivers(map) {
        for drop in river.drops {
            let start = drop.lip as f32;
            let end = start + drop.rows as f32;
            let along = ease(start - 6., start + 0.5, z) * (1. - ease(end, end + 4., z));
            for span in drop.channels {
                let [left, right] = span.map(|v| v as f32);
                let bank = (x - x.clamp(left, right)).abs();
                wet = wet.max((1. - ease(1.2, 6., bank)) * along);
            }
        }
    }
    wet
}

/// Cap wear includes dry bedrock already lifted by a riverbank. Keep
/// this separate from spray, which also influences moss and canopy.
pub(in crate::mesh) fn bedrock_wear(map: &str, point: [f32; 2]) -> f32 {
    let spray = exposure(map, point);
    if map == BAPTISM_MAP {
        spray.max(baptism::wear(point))
    } else {
        spray
    }
}

pub(super) fn fit(regions: &[TerraceSourceRegion], datum: &mut Option<Arc<VisualTerraceDatum>>) {
    let Some(datum) = datum else { return };
    let mut uplands = Vec::new();
    let mut mill_bed = None;
    for region in regions {
        let Some((origin, _, _)) = region.cells.first() else { continue };
        let origin = *origin;
        for river in rivers(&region.map) {
            // Require every source drawing, including offset cascades.
            // Reject synthetic border water and partial source rectangles.
            if !river.drops.iter().all(|d| d.complete(region, origin)) {
                continue;
            }
            let bed = river.drops.last().and_then(|drop| {
                if river.bank == Bank::Gorge && minnesota::chunk(&region.map) != Some("MnR11") {
                    return None;
                }
                let [left, right] = drop.channels[0];
                // The cabin reach includes the receiving pool. Tie the
                // whole winding course to its bed, through both elbows
                // and all the way back to the first wet cell.
                let row = river.pool_start().min(river.end() - 1);
                let contact = IVec2::new((left + right) / 2, row);
                super::super::terrace_datum::sample(
                    Some(datum.as_ref()),
                    (origin + contact).as_vec2() + Vec2::splat(0.5),
                )
            });
            if let Some(crest) = sawtooth::Crest::above(&region.map, origin, river, bed) {
                uplands.push(crest);
            }
            if river.bank == Bank::Mill {
                mill_bed = bed;
            }
            let data = Arc::make_mut(datum);
            let heights = Arc::make_mut(&mut data.levels);
            // Some upper pools cross a chunk seam. Include the headwall
            // just north of them on the same continuous coordinate chart.
            for z in river.approach[0]..river.end() {
                for x in river.banks[0]..river.banks[1] {
                    let local = IVec2::new(x, z);
                    let q = origin + local - data.origin;
                    if q.min_element() < 0 || q.as_uvec2().cmpge(data.size).any() {
                        continue;
                    }
                    let i = q.y as usize * data.size.x as usize + q.x as usize;
                    let corners = [IVec2::ZERO, IVec2::Y, IVec2::ONE, IVec2::X];
                    for (h, corner) in heights[i].iter_mut().zip(corners) {
                        let p = local + corner;
                        let rise = river.height(p);
                        if let Some(base) = bed {
                            // Minneapolis already stands on a high terrace. At
                            // the lip replace its rise with the water level.
                            // Keep the existing pavement at the tail.
                            let weight = if river.bank == Bank::Mill {
                                rise / river.drops[0].height
                            } else {
                                river.basin(p)
                            };
                            *h += (base - *h) * weight;
                        }
                        *h += rise * SOURCE_TILE_HEIGHT / JUMP_LEDGE_HEIGHT;
                    }
                }
            }
            if let Some(sea) = &mut data.open_water {
                sea.cells = sea.cells.iter().copied()
                    .filter(|p| !river.covers(*p - origin))
                    .collect();
            }
        }
    }
    mill_pond::fit(regions, datum, mill_bed.unwrap_or_default());
    sawtooth::fit(regions, datum, &uplands);
}
