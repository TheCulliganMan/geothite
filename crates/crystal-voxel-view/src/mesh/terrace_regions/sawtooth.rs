//! Upland forest west of the North Shore. The back of each spring
//! continues into a long ridge with a steeper inland face. Share its
//! corners across the source seams, including where the first water
//! is in the first row of the next map.

use std::sync::Arc;

use bevy::math::{IVec2, Vec2};
use crystal_render_api::{VisualTerraceDatum, VisualTileSource};

use super::{River, ease};
use crate::mesh::new_bark::meadow_noise;
use crate::mesh::{TerraceSourceRegion, outdoor_mountains, terraces};
use crate::profile::{CellShape, JUMP_LEDGE_HEIGHT, SOURCE_TILE_HEIGHT, SolidKind, shape_for_source};

const UNIT: f32 = SOURCE_TILE_HEIGHT / JUMP_LEDGE_HEIGHT;
const CORNERS: [IVec2; 4] = [IVec2::ZERO, IVec2::Y, IVec2::ONE, IVec2::X];

pub(super) struct Crest {
    origin: IVec2,
    // West end, high point and east end in the spring's local chart.
    span: [f32; 3],
    summit: Vec2,
    // Tilt along the coast, then the runs on the back and lake sides.
    section: [f32; 3],
    rise: f32,
    bed: f32,
}

impl Crest {
    pub(super) fn above(
        map: &str,
        origin: IVec2,
        river: &River,
        bed: Option<f32>,
    ) -> Option<Self> {
        let head = river.approach[1];
        // The far slope behind Temperance and the taller, longer rise
        // above Stoney Point both extend north across a map boundary.
        // The short saddle on Knife stops at the other river's outlet.
        let (span, section, crown) = match (map, head) {
            (super::BAPTISM_MAP, _) => ([0., 23., 53.], [0.34, 10., 24.], 3.4),
            ("MnR11C00R01", _) => ([6., 33., 61.], [0.30, 10., 23.], 3.1),
            ("MnR11C00R02", 0) => ([0., 27., 55.], [0.40, 13., 21.], 3.6),
            ("MnR11C00R02", _) => ([23., 39., 57.], [0.29, 6., 14.], 1.4),
            ("MnR11C00R03", 0) => ([0., 28., 60.], [0.38, 14., 31.], 4.4),
            ("MnR11C00R03", _) => ([1., 36., 63.], [0.43, 14., 30.], 4.9),
            ("MnDevilsKettle", _) => ([1., 18., 60.], [0.24, 7., 18.], 2.3),
            _ => return None,
        };
        let channel = (river.pool[0] + river.pool[1]) as f32 * 0.5;
        let peak = river.divide() + section[0] * (channel - span[1]);
        let drop: f32 = river.drops.iter().map(|d| d.height).sum();
        Some(Self {
            origin,
            span,
            summit: Vec2::new(span[1], peak),
            section,
            rise: drop + crown,
            bed: bed.unwrap_or_default(),
        })
    }

    fn lift(&self, at: IVec2, level: f32) -> f32 {
        let p = (at - self.origin).as_vec2();
        let [west, peak, east] = self.span;
        if p.x <= west || p.x >= east {
            return 0.;
        }
        let [tilt, back, front] = self.section;
        let d = p - self.summit;
        let along = d.y + tilt * d.x;
        if along < -back - 4. || along > front + 4. {
            return 0.;
        }
        // Broad saddles and a few close-set ribs break up the straight
        // strike of the ridge. Both ends sink into the surrounding woods.
        let notch = meadow_noise(p.x * 0.103, self.summit.y * 0.14 + 4.);
        let seam = meadow_noise(p.x * 0.20 + 19., p.y * 0.083);
        let shoulder = along + 4.8 * notch + 1.35 * seam;
        let section = ease(-back, -0.6, shoulder) * (1. - ease(0., front, shoulder));
        let taper = ease(west, peak, p.x) * (1. - ease(peak, east, p.x));
        let crown = 0.96 + 0.27 * notch + 0.17 * seam;
        // The bed is local to the river. Fade its influence out with
        // the last low shoulder, including over a lower adjoining valley.
        // A zero section must never level distant ground to the river.
        let relief = self.rise * crown * taper * section;
        ((self.bed - level) / UNIT + relief).max(0.) * ease(0., 1.2, relief)
    }
}

#[derive(Clone, Copy)]
struct Corner {
    extra: f32,
    grade: f32,
}

impl Corner {
    fn limit(&mut self, other: Self) {
        self.extra = self.extra.min(other.extra + (self.grade + other.grade) * 0.5);
    }
}

// An unrestricted forest can break steeply toward the west. Paths carry
// a much gentler grade. Keep all four corners of a water cell or a rigid
// fixture exactly where the stream, stair or building put them.
fn grade(source: &VisualTileSource, land: bool) -> f32 {
    if terraces::water_owns_height(source) || crate::minnesota::rapids(source) {
        return 0.;
    }
    let shape = shape_for_source(source);
    if matches!(
        shape,
        CellShape::FacadeBand { solid: SolidKind::Tree, .. }
            | CellShape::RaisedTop { solid: SolidKind::Tree, .. }
    ) || (source.tileset_id.as_ref() == "johto" && source.metatile_id == 5)
    {
        return 0.97;
    }
    if outdoor_mountains::permanent(source, shape) {
        return if land { 0.37 } else { 0.84 };
    }
    if land && matches!(
        shape,
        CellShape::Flat
            | CellShape::PlaneAt { height: 0. }
            | CellShape::Cutout { solid: SolidKind::Grass | SolidKind::Flower, .. }
    ) && source.tileset_id.as_ref() != crystal_render_api::RIDGE_TREAD {
        return 0.33;
    }
    0.
}

pub(super) fn fit(
    regions: &[TerraceSourceRegion],
    datum: &mut Arc<VisualTerraceDatum>,
    crests: &[Crest],
) {
    let Some(first) = crests.first() else { return };
    // Only allocate the strip of forest on the west side of the trail.
    // A connected view can include a much larger rectangle of lake.
    let mut lo = first.origin;
    let mut hi = first.origin;
    for ridge in crests {
        let [tilt, back, front] = ridge.section;
        let [west, peak, east] = ridge.span;
        let top = ridge.summit.y - tilt * (east - peak) - back - 5.;
        let bottom = ridge.summit.y + tilt * (peak - west) + front + 5.;
        lo = lo.min(ridge.origin + Vec2::new(west, top).floor().as_ivec2());
        hi = hi.max(ridge.origin + Vec2::new(east, bottom).ceil().as_ivec2());
    }
    lo = lo.max(datum.origin);
    hi = hi.min(datum.origin + datum.size.as_ivec2());
    if hi.cmple(lo).any() {
        return;
    }
    let width = (hi.x - lo.x + 1) as usize;
    let rows = (hi.y - lo.y + 1) as usize;
    let mut field = vec![Corner { extra: f32::INFINITY, grade: 1. }; width * rows];
    let index = |p: IVec2| (p.y - lo.y) as usize * width + (p.x - lo.x) as usize;
    let stride = datum.size.x as usize;
    let offset = lo - datum.origin;
    let start = offset.y as usize * stride + offset.x as usize;
    for region in regions {
        for (p, source, land) in &region.cells {
            if p.cmplt(lo).any() || p.cmpge(hi).any() {
                continue;
            }
            let i = index(*p);
            let heights = datum.levels[start + (i / width) * stride + i % width];
            let grade = grade(source, *land);
            for (delta, level) in CORNERS.into_iter().zip(heights) {
                let at = *p + delta;
                let vertex = &mut field[index(at)];
                vertex.grade = vertex.grade.min(grade);
                if grade == 0. {
                    vertex.extra = 0.;
                } else if vertex.extra.is_infinite() {
                    // Use the higher profile at a confluence. Adding the
                    // whole ridge to a raised headwater creates a pedestal.
                    vertex.extra = crests
                        .iter()
                        .map(|crest| crest.lift(at, level))
                        .fold(0_f32, f32::max);
                }
            }
        }
    }

    // Carry the fixed corners out into the adjoining slope in both
    // directions. Do this on vertices, so that even across the sheet
    // boundary a tile and all three of its neighbors move as one.
    for i in 0..field.len() {
        if field[i].extra.is_infinite() {
            field[i].extra = 0.;
        }
        if i % width > 0 {
            let west = field[i - 1];
            field[i].limit(west);
        }
        if i >= width {
            let north = field[i - width];
            field[i].limit(north);
        }
    }
    for i in (0..field.len()).rev() {
        if i % width + 1 < width {
            let east = field[i + 1];
            field[i].limit(east);
        }
        if i + width < field.len() {
            let south = field[i + width];
            field[i].limit(south);
        }
    }

    let levels = Arc::make_mut(&mut Arc::make_mut(datum).levels);
    for y in 0..rows - 1 {
        for x in 0..width - 1 {
            let cell = &mut levels[start + y * stride + x];
            let i = y * width + x;
            for (h, j) in cell.iter_mut().zip([i, i + width, i + width + 1, i + 1]) {
                let rise = field[j].extra;
                *h += UNIT * rise * ease(0., 0.61, rise);
            }
        }
    }
}
