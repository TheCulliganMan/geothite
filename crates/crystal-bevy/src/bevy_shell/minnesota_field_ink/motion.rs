//! Retain exposed wave strokes and outdoor fixtures. The camera can pause without
//! restarting their phases, and a cosmetic frame never calls the controller.
use bevy::prelude::{Assets, Image, Res, ResMut, Time};

use super::super::{
    BevyRuntimeShell, CLASSIC_SCROLL_TILES_Y, RenderedViewport, northstar_opening,
    outdoor_precipitation, place_pixels::legends, retained_field_fullscreen_active,
};
use super::{
    BattleTransitionTile, CLASSIC_SCROLL_TILES_X, Fill, Paint, Palette, harbor, lake, wildlife,
};

const WIDTH: usize = CLASSIC_SCROLL_TILES_X as usize * 8;
const HEIGHT: usize = CLASSIC_SCROLL_TILES_Y as usize * 8;

struct Row {
    line: lake::Line,
    offset: usize,
    wet: u8,
    crest: u8,
    palette: Palette,
}

struct Beam {
    lens: [i32; 2],
    origin: [usize; 2],
    width: usize,
    background: Vec<u8>,
}

impl Beam {
    // The rotating lens projects a narrow fan. Keep only its clipped sweep
    // so the next step can uncover the original rocks and moving water.
    fn new(lens: [i32; 2], data: &[u8]) -> Option<Self> {
        let [x, y] = lens;
        let left = (x - 124).max(0);
        let right = (x + 125).min(WIDTH as i32);
        let top = (y - 49).max(0);
        let bottom = (y + 50).min(HEIGHT as i32);
        if right <= left || bottom <= top {
            return None;
        }
        let width = (right - left) as usize;
        let mut background = Vec::with_capacity(width * (bottom - top) as usize * 4);
        for row in top..bottom {
            let at = (row as usize * WIDTH + left as usize) * 4;
            background.extend_from_slice(&data[at..at + width * 4]);
        }
        Some(Self {
            lens,
            origin: [left as usize, top as usize],
            width,
            background,
        })
    }

    fn restore(&self, data: &mut [u8]) {
        let [x, y] = self.origin;
        for (row, src) in self.background.chunks_exact(self.width * 4).enumerate() {
            let at = ((y + row) * WIDTH + x) * 4;
            data[at..at + src.len()].copy_from_slice(src);
        }
    }

    fn paint(&self, data: &mut [u8], tick: usize) {
        let (sin, cos) = (std::f32::consts::TAU * (tick % 72) as f32 / 72.0).sin_cos();
        let [x, y] = self.lens;
        let reach = (124.0 * cos.abs()).round() as i32;
        for r in 9..=reach {
            let col = x + if cos > 0.0 { r } else { -r };
            if !(0..WIDTH as i32).contains(&col) {
                continue;
            }
            let mid = y + (r as f32 * 0.29 * sin).round() as i32;
            let radius = 2 + r / 11;
            for dy in -radius..=radius {
                let row = mid + dy;
                if !(0..HEIGHT as i32).contains(&row) {
                    continue;
                }
                let at = (row as usize * WIDTH + col as usize) * 4;
                let strength = (reach - r) * (radius + 1 - dy.abs()) / (2 * radius);
                for (c, light) in data[at..at + 3].iter_mut().zip([255, 238, 173]) {
                    *c = (i32::from(*c) + (light - i32::from(*c)) * strength / 160) as u8;
                }
            }
        }
    }
}

#[derive(Default)]
pub(in crate::bevy_shell) struct Motion {
    rows: Vec<Row>,
    beam: Option<Beam>,
    traffic: harbor::Traffic,
    surface: super::Surface,
    album: wildlife::Album,
    last: Option<(usize, u8, Option<super::super::field_life::street::Street>)>,
}

impl Motion {
    pub(in crate::bevy_shell) fn static_room(&self) -> bool {
        self.rows.is_empty()
            && self.beam.is_none()
            && !self.traffic.active()
            && !self.surface.outdoors()
            && !self.surface.active(0)
    }

    pub(in crate::bevy_shell) fn landmarks(&self) -> &legends::Coverage {
        &self.surface.scenery.landmarks
    }

    pub(in crate::bevy_shell) fn bind(
        &mut self,
        slots: &[Paint<'_>],
        tiles: &[BattleTransitionTile],
        beacon: Option<[i32; 2]>,
        harbor: Option<harbor::HarborView>,
        surface: super::Surface,
        data: &mut [u8],
    ) {
        self.rows.clear();
        self.last = None;
        self.beam = beacon.and_then(|lens| Beam::new(lens, data));
        self.traffic.bind(harbor, data);
        self.surface = surface;
        for &Paint { slot, fill } in slots {
            let (wave, tile, mask) = match fill {
                Fill::Lake(wave, mask) => (wave, &tiles[slot], mask),
                Fill::MaskedLake(wave, mask, frame) => (wave, frame, mask),
                _ => continue,
            };
            if tile.priority_from_row.is_some() {
                continue;
            }
            let palette = mask.palette(&tile.palette);
            let left = slot % (WIDTH / 8) * 8;
            let top = slot / (WIDTH / 8) * 8;
            for y in 0..8 {
                let Some(line) = wave.line(y) else { continue };
                let offset = ((top + y) * WIDTH + left) * 4;
                let mut wet = 0;
                let mut crest = 0;
                // Protect the later passes, including lily pads, shoreline
                // shading, bridge supports, lights and the breakwater mural.
                for (x, pixel) in data[offset..offset + 32].chunks_exact(4).enumerate() {
                    let ink = tile.indices[y * 8 + x];
                    if mask.wet(x, y)
                        && pixel[3] != 0
                        && pixel[..3] == wave.color(x, y, ink, palette)
                    {
                        wet |= 1 << x;
                        if ink < 2 {
                            crest |= 1 << x;
                        }
                    }
                }
                wet &= !self.landmarks().row(slot, y);
                if wet != 0 {
                    self.rows.push(Row {
                        line,
                        offset,
                        wet,
                        crest,
                        palette: *palette,
                    });
                }
            }
        }
    }
}

pub(in crate::bevy_shell) fn animate(
    time: Res<Time>,
    shell: Res<BevyRuntimeShell>,
    mut view: ResMut<RenderedViewport>,
    mut images: ResMut<Assets<Image>>,
    #[cfg(feature = "voxel-view")] settings: Option<Res<crystal_voxel_view::VoxelViewSettings>>,
) {
    #[cfg(feature = "voxel-view")]
    if settings.is_some_and(|s| s.enabled) {
        return;
    }
    let tick = (time.elapsed().as_millis() / 125) as usize;
    if view.title_active
        || shell.visible_battle_transition.is_some()
        || shell.battle_lcd_animation_active
        || retained_field_fullscreen_active(&shell)
        || view
            .water_motion
            .last
            .is_some_and(|(last, ..)| last == tick && tick != 0)
        || !view
            .map_name
            .as_deref()
            .is_some_and(|m| m.starts_with("Mn"))
    {
        return;
    }
    let still = northstar_opening::prefers_reduced_motion();
    let tick = if still { 0 } else { tick };
    let motion = &view.water_motion;
    let rain = if motion.surface.outdoors()
        && let Some((revision, snapshot)) = &shell.cached_snapshot
        && *revision == shell.snapshot_revision
        && snapshot.battle.is_none()
        && view.map_name.as_deref() == Some(&snapshot.overworld.map_name)
    {
        (outdoor_precipitation::scene_weather(snapshot, shell.shell.session().state()).rain * 255.0)
            as u8
    } else {
        0
    };
    // Even at a fixed motion frame, a new shift, a purchase or a stamp
    // changes the shopfront. Preserve these updates for reduced motion.
    let street = view.map_name.as_deref().and_then(|map| {
        super::super::field_life::street::Street::at(map, shell.shell.session().state())
    });
    if motion.last == Some((tick, rain, street))
        || (motion.rows.is_empty()
            && motion.beam.is_none()
            && !motion.traffic.active()
            && !motion.surface.active(rain))
    {
        return;
    }
    let Some(handle) = &view.map_texture else {
        return;
    };
    let Some(mut image) = images.get_mut(handle) else {
        return;
    };
    let Some(data) = image
        .data
        .as_mut()
        .filter(|p| p.len() == WIDTH * HEIGHT * 4)
    else {
        return;
    };
    let motion = &mut view.water_motion;
    motion.last = Some((tick, rain, street));
    motion.traffic.restore(data);
    motion.surface.restore(data);
    if let Some(beam) = &motion.beam {
        beam.restore(data);
    }
    for row in &motion.rows {
        row.line.draw(
            tick,
            row.wet,
            row.crest,
            &row.palette,
            &mut data[row.offset..row.offset + 32],
        );
    }
    if let Some(beam) = &motion.beam {
        beam.paint(data, tick);
    }
    motion
        .surface
        .paint(data, tick, rain, street, &mut motion.album, &shell);
    motion.traffic.paint(data, tick, still);
}
