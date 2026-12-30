//! Source-clocked presentation heightfield, inspired by Evan Wallace's water
//! demo. Heights never move gameplay geometry. The retained shore image keeps
//! its RG distances and carries current/previous optical heights in BA.
use bevy::{asset::AssetId, prelude::*, render::render_resource::TextureFormat};
use crystal_render_api::{TileEdits, VisualWorldFrame};

mod canoe;
mod current;
mod window;
pub(crate) use canoe::CanoeContact;
use window::Window;

const SAMPLES: usize = 4;
const SIDE: u32 = 48;
const MAX_CELLS: usize = (SIDE as usize * SAMPLES).pow(2);
const HEIGHT_RANGE: f32 = 0.12;
const HEIGHT_LIMIT: f32 = HEIGHT_RANGE * 0.45;
const PHYSICS_PHASE: f32 = std::f32::consts::TAU / 6.0;

#[derive(Default)]
pub(super) struct WaterRipples {
    field: Option<Field>,
    shore: Option<AssetId<Image>>,
    mask: Option<AssetId<Image>>,
    track: canoe::Track,
    known: Vec<bool>,
    patch: Option<TileEdits>,
}

// The local window has at most 36,864 samples. Keep even a completely wet
// river's neighbor and transport data within a small working set.
const _: () = assert!(MAX_CELLS <= u16::MAX as usize);

#[derive(Clone, Copy, Debug, PartialEq)]
struct WetSample {
    index: u16,
    neighbors: [u16; 4],
}

#[derive(Clone, Debug, PartialEq)]
struct Field {
    basis: VisualWorldFrame,
    chart: Vec2,
    wake: canoe::Wake,
    active: u16,
    lifetime: u16,
    damping: f32,
    origin: IVec2,
    width: usize,
    height: usize,
    wet: Vec<bool>,
    stencil: Vec<WetSample>,
    current: Vec<current::Transport>,
    heights: Vec<f32>,
    previous: Vec<f32>,
    velocity: Vec<f32>,
    scratch: Vec<f32>,
    contact: Option<Vec3>,
    tick: u32,
    phase_remainder: f32,
}

impl WaterRipples {
    pub(super) fn observe(&mut self, pose: Option<CanoeContact>, dt: f32) -> Option<Vec4> {
        self.track.observe(pose, dt);
        self.track.blade(self.field.as_ref()?)
    }

    /// A sleeping field has neutral BA throughout. Let the shader skip its
    /// four height taps until the next pressure reaches the wet stencil.
    pub(super) fn height_range(&self) -> f32 {
        match &self.field {
            Some(f) if f.lifetime == 0 || f.active > 0 => HEIGHT_RANGE,
            _ => 0.,
        }
    }

    pub(super) fn take_patch(&mut self) -> Option<TileEdits> {
        self.patch.take()
    }

    /// XY anchor waves across connected chart changes. ZW bound height samples.
    pub(super) fn chart(&self) -> Vec4 {
        self.field.as_ref().map_or(Vec4::ZERO, |f| {
            let center = f.origin.as_vec2()
                + Vec2::new(f.width as f32, f.height as f32) * (0.5 / SAMPLES as f32);
            Vec4::new(f.chart.x, f.chart.y, center.x, center.y)
        })
    }

    pub(super) fn update_asset(
        &mut self,
        frame: &VisualWorldFrame,
        contact: Vec4,
        steps: Vec2,
        handle: &Handle<Image>,
        mask: Option<&Handle<Image>>,
        images: &mut Assets<Image>,
    ) -> bool {
        let id = handle.id();
        let Some(shore) = images.get(id) else {
            return false;
        };
        let old = self
            .field
            .as_ref()
            .filter(|_| self.shore == Some(id))
            .map(|f| Window::of(frame, f));
        let Some((window, retained)) = self.prepare(frame, shore, Some(id), contact) else {
            return false;
        };
        // Bearings and whitewater footprints are immutable for the life
        // of a mask. Its source animation changes only the phase bytes.
        let source = mask.and_then(|h| images.get(h).map(|image| (h.id(), image)));
        let mask_id = source.map(|(id, _)| id);
        if !retained || self.mask != mask_id {
            let field = self.field.as_mut().expect("prepared ripple field");
            field.register_current(window, shore, source.map(|(_, image)| image));
            self.mask = mask_id;
        }
        let publish = self.advance(frame, contact, steps);
        let field = self.field.as_ref().expect("prepared ripple field");
        if !publish
            && (retained || (old.is_none() && field.active == 0 && frame.map_id.starts_with("Mn")))
        {
            return true;
        }
        let mut shore = images.get_mut(id).expect("validated shore asset");
        // An empty edit hint falls back to comparing the entire atlas.
        // Defer both the hint and Bevy's modified event until a byte changes.
        let mut patch = None;
        let mut mark = |column, row| {
            patch
                .get_or_insert_with(|| TileEdits::new(id, frame.grid_size / 2))
                .include(column, row);
        };
        let pixels = shore.bypass_change_detection();
        if !retained && let Some(old) = old {
            old.write(pixels, None, &mut mark);
        }
        window.write(pixels, Some(field), &mut mark);
        if patch.is_some() {
            let _ = shore.into_inner();
        }
        self.patch = patch;
        true
    }

    fn prepare(
        &mut self,
        frame: &VisualWorldFrame,
        shore: &Image,
        id: Option<AssetId<Image>>,
        contact: Vec4,
    ) -> Option<(Window, bool)> {
        let width = shore.texture_descriptor.size.width as usize;
        let height = shore.texture_descriptor.size.height as usize;
        let count = width.checked_mul(height);
        let valid = crate::cave_water::outdoor(&frame.map_id)
            && crate::water_surface::style(frame).w > 0.25
            && shore.texture_descriptor.format == TextureFormat::Rgba8Unorm
            && width > 0
            && height > 0
            && Some(width) == (frame.grid_size.x as usize).checked_mul(SAMPLES)
            && Some(height) == (frame.grid_size.y as usize).checked_mul(SAMPLES)
            && count.is_some()
            && shore
                .data
                .as_ref()
                .is_some_and(|data| Some(data.len()) == count.and_then(|n| n.checked_mul(4)));
        if !valid {
            *self = Self::default();
            return None;
        }
        let same = id.is_some() && id == self.shore;
        let focus = self
            .track
            .center()
            .or_else(|| (contact.w > 0.).then_some(contact.xy()));
        let old = self
            .field
            .as_ref()
            .filter(|_| same)
            .map(|f| Window::of(frame, f));
        let window = Window::around(frame, focus, old);
        if old == Some(window) {
            return Some((window, true));
        }
        if !same {
            self.shore = id;
            self.known.clear();
            // Shore construction rejects duplicates and out-of-range cells.
            // Only a sparse publication needs a second occupancy index.
            let area = (frame.grid_size.x * frame.grid_size.y) as usize;
            if frame.tiles.len() != area {
                self.known.resize(area, false);
                for tile in &frame.tiles {
                    if tile.column < frame.grid_size.x && tile.row < frame.grid_size.y {
                        self.known[(tile.row * frame.grid_size.x + tile.column) as usize] = true;
                    }
                }
            }
        }
        let wet = window.wet_mask(&self.known, shore);
        let basis = VisualWorldFrame {
            map_id: frame.map_id.clone(),
            grid_origin: frame.grid_origin + window.offset.as_ivec2(),
            source_regions: frame.source_regions.clone(),
            ..Default::default()
        };
        let size = window.extent * SAMPLES as u32;
        let old = self.field.take();
        let mut next = Field::new(
            &basis,
            size.x as usize,
            size.y as usize,
            wet,
            old.as_ref(),
        );
        if let Some(old) = old {
            next.current = old.current;
            next.current.clear();
        }
        self.field = Some(next);
        Some((window, false))
    }

    #[cfg(test)]
    fn update(
        &mut self,
        frame: &VisualWorldFrame,
        contact: Vec4,
        steps: Vec2,
        shore: &mut Image,
    ) -> bool {
        let Some((window, _)) = self.prepare(frame, shore, None, contact) else {
            return false;
        };
        self.advance(frame, contact, steps);
        window.write(shore, self.field.as_ref(), &mut |_, _| {});
        true
    }

    fn advance(&mut self, frame: &VisualWorldFrame, contact: Vec4, steps: Vec2) -> bool {
        let field = self.field.as_mut().expect("prepared ripple field");
        if !steps.x.is_finite() || steps.x <= 0. {
            return false;
        }
        let _update = crate::loading_trace::span("water.ripples.update", || {
            serde_json::json!({"map":frame.map_id.as_ref(),"grid":[field.width,field.height],
                "source_step":steps.x,"contact":contact.to_array()})
        });
        let budget = field.phase_remainder + steps.x.min(std::f32::consts::TAU);
        let advances = (budget / PHYSICS_PHASE + 0.00001).floor() as usize;
        field.phase_remainder = (budget - advances as f32 * PHYSICS_PHASE).max(0.);
        let regional = frame.map_id.starts_with("Mn");
        let mut publish = !regional || field.active > 0;
        if publish {
            field.previous.copy_from_slice(&field.heights);
        }
        if advances == 0 {
            return publish;
        }
        field.move_contact(contact);
        for tick in 0..advances {
            if regional {
                self.track.drive(field, tick, advances);
                field.drift();
                if field.active == 0 {
                    continue;
                }
                publish = true;
                field.active -= 1;
            } else if field.tick & 1 == 0 {
                field.ambient_drop();
            }
            field.step();
            field.tick = field.tick.wrapping_add(1);
            if regional && field.active == 0 {
                // Publish neutral heights once, then sleep. Wind and rain
                // already have their own source-clocked surface slopes.
                field.heights.fill(0.);
                field.velocity.fill(0.);
                field.previous.fill(0.);
            }
        }
        self.track.clear();
        publish
    }
}

impl Field {
    fn wet_index(&self, point: Vec2) -> Option<usize> {
        let p = ((point - self.origin.as_vec2()) * SAMPLES as f32).floor();
        if !p.is_finite()
            || p.min_element() < 0.
            || p.x >= self.width as f32
            || p.y >= self.height as f32
        {
            return None;
        }
        let i = p.y as usize * self.width + p.x as usize;
        self.wet[i].then_some(i)
    }

    fn new(
        frame: &VisualWorldFrame,
        width: usize,
        height: usize,
        wet: Vec<bool>,
        old: Option<&Self>,
    ) -> Self {
        let count = width * height;
        use crate::water_surface::Basin;
        let (damping, lifetime) = match Basin::for_map(&frame.map_id) {
            Some(Basin::BoundaryWaters) => (0.959, 152),
            Some(Basin::Marsh) => (0.877, 54),
            Some(Basin::River) => (0.91, 72),
            Some(_) => (0.934, 96),
            None => (0.985, 0),
        };
        let mut field = Self {
            basis: VisualWorldFrame {
                map_id: frame.map_id.clone(),
                source_regions: frame.source_regions.clone(),
                ..default()
            },
            chart: Vec2::ZERO,
            active: 0,
            wake: canoe::Wake::default(),
            lifetime,
            damping,
            origin: frame.grid_origin,
            width,
            height,
            stencil: wet_stencil(width, height, &wet),
            current: Vec::new(),
            wet,
            heights: vec![0.0; count],
            previous: vec![0.0; count],
            velocity: vec![0.0; count],
            scratch: vec![0.0; count],
            contact: None,
            tick: 0,
            phase_remainder: 0.0,
        };
        if let Some(old) = old
            && let Some(by) = old.basis.connected_source_shift(frame)
        {
            field.chart = old.chart - by.as_vec2();
            field.wake = old.wake.clone();
            field.wake.shift(by.as_vec2());
            field.active = old.active;
            let shift = (frame.grid_origin - old.origin - by) * SAMPLES as i32;
            for y in 0..height {
                for x in 0..width {
                    let (ox, oy) = (x as i32 + shift.x, y as i32 + shift.y);
                    if ox < 0 || oy < 0 || ox >= old.width as i32 || oy >= old.height as i32 {
                        continue;
                    }
                    let i = y * width + x;
                    let previous = oy as usize * old.width + ox as usize;
                    if field.wet[i] && old.wet[previous] {
                        field.heights[i] = old.heights[previous];
                        field.previous[i] = old.previous[previous];
                        field.velocity[i] = old.velocity[previous];
                        field.scratch[i] = old.scratch[previous];
                    }
                }
            }
            field.tick = old.tick;
            field.phase_remainder = old.phase_remainder;
            field.contact = old.contact.map(|p| p + by.as_vec2().extend(0.));
        }
        field
    }

    fn add_drop(&mut self, point: Vec2, radius: f32, strength: f32) {
        let p = (point - self.origin.as_vec2()) * SAMPLES as f32 - Vec2::splat(0.5);
        let r = radius * SAMPLES as f32;
        let low = (p - Vec2::splat(r)).floor().max(Vec2::ZERO).as_uvec2();
        let high = (p + Vec2::splat(r))
            .ceil()
            .min(Vec2::new(self.width as f32 - 1.0, self.height as f32 - 1.0));
        if high.min_element() < 0.0 {
            return;
        }
        for y in low.y as usize..=high.y as usize {
            for x in low.x as usize..=high.x as usize {
                let i = y * self.width + x;
                let distance = (Vec2::new(x as f32, y as f32) - p).length() / r;
                if self.wet[i] && distance < 1.0 {
                    let bump = 0.5 + 0.5 * (distance * std::f32::consts::PI).cos();
                    self.heights[i] =
                        (self.heights[i] + bump * strength).clamp(-HEIGHT_LIMIT, HEIGHT_LIMIT);
                }
            }
        }
    }

    fn move_contact(&mut self, contact: Vec4) {
        let next =
            (contact.is_finite() && contact.w > 0.0 && contact.z > 0.0).then_some(contact.xyz());
        if self
            .contact
            .zip(next)
            .is_some_and(|(old, new)| old.distance(new) < 0.01)
            || (self.contact.is_none() && next.is_none())
        {
            return;
        }
        // Moving a body restores the old displaced volume and removes the
        // new one. A stationary swimmer cannot emit an endless painted ring.
        if let Some(old) = self.contact {
            self.add_drop(old.xy(), old.z * 0.9, 0.025);
        }
        if let Some(new) = next {
            self.add_drop(new.xy(), new.z * 0.9, -0.025);
        }
        self.active = self.lifetime;
        self.contact = next;
    }

    fn ambient_drop(&mut self) {
        // Small, independently placed disturbances keep sheltered water alive.
        // This sequence advances with source animation, never display frames.
        for attempt in 0..4 {
            let seed = self
                .tick
                .wrapping_add(1)
                .wrapping_mul(17)
                .wrapping_add(attempt * 7919);
            let x = hash(seed) as usize % self.width;
            let y = hash(seed ^ 0x9e3779b9) as usize % self.height;
            if !self.wet[y * self.width + x] {
                continue;
            }
            let point =
                self.origin.as_vec2() + Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / SAMPLES as f32;
            let sign = if hash(seed ^ 0xa511e9b3) & 1 == 0 {
                1.0
            } else {
                -1.0
            };
            self.add_drop(point, 0.45, sign * 0.008);
            break;
        }
    }

    fn step(&mut self) {
        // Dry samples stay zero. Resolve the no-flux bank neighbors only
        // when the wet mask changes, retaining the original addition order.
        for sample in &self.stencil {
            let i = sample.index as usize;
            let [left, right, above, below] = sample.neighbors.map(|index| index as usize);
            let height = self.heights[i];
            let laplacian = self.heights[left]
                + self.heights[right]
                + self.heights[above]
                + self.heights[below]
                - 4.0 * height;
            self.velocity[i] = (self.velocity[i] + laplacian * 0.32) * self.damping;
            self.scratch[i] = (height + self.velocity[i]).clamp(-HEIGHT_LIMIT, HEIGHT_LIMIT);
        }
        std::mem::swap(&mut self.heights, &mut self.scratch);
        self.advect();
    }
}

/// A dry neighbor reflects the current sample; an outer edge clamps to it.
fn wet_stencil(width: usize, height: usize, wet: &[bool]) -> Vec<WetSample> {
    debug_assert!(wet.len() <= MAX_CELLS);
    let mut stencil = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            if !wet[i] {
                continue;
            }
            let neighbors = [
                y * width + x.saturating_sub(1),
                y * width + (x + 1).min(width - 1),
                y.saturating_sub(1) * width + x,
                (y + 1).min(height - 1) * width + x,
            ]
            .map(|j| if wet[j] { j } else { i });
            stencil.push(WetSample {
                index: i as u16,
                neighbors: neighbors.map(|j| j as u16),
            });
        }
    }
    stencil
}

fn hash(mut seed: u32) -> u32 {
    seed ^= seed >> 16;
    seed = seed.wrapping_mul(0x7feb352d);
    seed ^= seed >> 15;
    seed = seed.wrapping_mul(0x846ca68b);
    seed ^ (seed >> 16)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_render_api::{VisualTile, VisualTileSource};

    fn reference_step(field: &mut Field) {
        for y in 0..field.height {
            for x in 0..field.width {
                let i = y * field.width + x;
                if !field.wet[i] {
                    field.scratch[i] = 0.0;
                    continue;
                }
                let height = field.heights[i];
                let neighbor = |nx: usize, ny: usize| {
                    let j = ny * field.width + nx;
                    if field.wet[j] {
                        field.heights[j]
                    } else {
                        height
                    }
                };
                // No-flux banks reflect incoming waves; a dry strip cannot
                // transmit ripples between disconnected ponds.
                let laplacian = neighbor(x.saturating_sub(1), y)
                    + neighbor((x + 1).min(field.width - 1), y)
                    + neighbor(x, y.saturating_sub(1))
                    + neighbor(x, (y + 1).min(field.height - 1))
                    - 4.0 * height;
                field.velocity[i] = (field.velocity[i] + laplacian * 0.32) * 0.985;
                field.scratch[i] = (height + field.velocity[i]).clamp(-HEIGHT_LIMIT, HEIGHT_LIMIT);
            }
        }
        std::mem::swap(&mut field.heights, &mut field.scratch);
    }

    #[test]
    fn tile_block_mask_matches_sample_scan_with_missing_source() {
        for (columns, rows) in [(1, 1), (3, 7), (128, 128)] {
            let width = columns * SAMPLES;
            let known = (0..columns * rows)
                .map(|i| hash(i as u32) % 3 != 0)
                .collect::<Vec<_>>();
            let data = (0..width * rows * SAMPLES * 4)
                .map(|i| hash(i as u32) as u8)
                .collect::<Vec<_>>();
            let expected = (0..data.len() / 4)
                .map(|i| {
                    let tile = (i / width / SAMPLES) * columns + i % width / SAMPLES;
                    known[tile] && data[i * 4] > 127
                })
                .collect::<Vec<_>>();
            let window = Window {
                offset: UVec2::ZERO,
                extent: UVec2::new(columns as u32, rows as u32),
            };
            assert_eq!(window.mask(&known, width, &data), expected);
        }
    }

    #[test]
    fn wet_stencil_matches_full_grid_physics_bit_for_bit() {
        let frame = frame();
        for (width, height) in [(1, 1), (1, 17), (19, 1), (48, 48), (127, 93)] {
            for pattern in 0..4 {
                let wet = (0..width * height)
                    .map(|i| match pattern {
                        0 => true,
                        1 => false,
                        2 => hash(i as u32) % 7 < 2,
                        _ => i % width < width / 3,
                    })
                    .collect();
                let mut fast = Field::new(&frame, width, height, wet, None);
                for i in 0..width * height {
                    if fast.wet[i] {
                        fast.heights[i] = (hash(i as u32) % 101) as f32 * 0.0001 - 0.005;
                        fast.velocity[i] = (hash(i as u32 ^ 17) % 31) as f32 * 0.00001;
                    }
                }
                let mut original = fast.clone();
                for _ in 0..80 {
                    fast.step();
                    reference_step(&mut original);
                    assert_eq!(
                        fast.heights.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                        original
                            .heights
                            .iter()
                            .map(|v| v.to_bits())
                            .collect::<Vec<_>>()
                    );
                    assert_eq!(fast.velocity, original.velocity);
                    assert_eq!(fast.scratch, original.scratch);
                }
            }
        }
    }

    #[test]
    fn retained_shore_matches_full_registration_on_every_step_and_replacement() {
        let mut frame = frame();
        frame.map_id = "MnDuluth".into();
        let mut images = Assets::<Image>::default();
        let mut cached = WaterRipples::default();
        let mut reference = WaterRipples::default();
        for columns in [4..8, 1..11, 5..7, 5..6] {
            for tile in &mut frame.tiles {
                tile.source.tile_index = if columns.contains(&tile.column) {
                    0x14
                } else {
                    0x05
                };
            }
            let mut direct = crate::water_surface::shoreline(&frame).expect("shore");
            let handle = images.add(direct.clone());
            for step in [
                Vec2::ZERO,
                steps(),
                steps() * 0.125,
                steps(),
                Vec2::ZERO,
                steps() * 2.,
            ] {
                let contact = Vec4::new(5.5, 3.5, 1., 1.);
                assert!(cached.update_asset(&frame, contact, step, &handle, None, &mut images));
                assert!(reference.update(&frame, contact, step, &mut direct));
                assert_eq!(cached.field, reference.field);
                assert_eq!(
                    images.get(&handle).expect("registered shore").data,
                    direct.data
                );
            }
        }
    }

    #[test]
    fn paused_or_unsupported_shores_emit_no_image_modifications() {
        use bevy::asset::{AssetApp, AssetEvent, AssetPlugin};

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>();
        let mut frame = frame();
        let mut ripple = WaterRipples::default();
        let shore = crate::water_surface::shoreline(&frame).expect("shore");
        let handle = app.world_mut().resource_mut::<Assets<Image>>().add(shore);
        app.update();
        for (map, step, supported, writes) in [
            ("Route6", steps(), true, true),
            ("Route6", Vec2::ZERO, true, false),
            ("Route6", Vec2::splat(f32::NAN), true, false),
            ("CeruleanGym", steps(), false, false),
        ] {
            frame.map_id = map.into();
            let world = app.world_mut();
            world.resource_mut::<Messages<AssetEvent<Image>>>().clear();
            let mut images = world.resource_mut::<Assets<Image>>();
            assert_eq!(
                ripple.update_asset(&frame, Vec4::ZERO, step, &handle, None, &mut images),
                supported
            );
            app.update();
            let mut events = app
                .world_mut()
                .resource_mut::<Messages<AssetEvent<Image>>>();
            assert_eq!(
                events
                    .drain()
                    .any(|event| matches!(event, AssetEvent::Modified { id } if id == handle.id())),
                writes
            );
        }
    }

    #[test]
    fn changing_shore_mask_rebuilds_stencil_and_clears_retired_water() {
        let frame = frame();
        let mut image = crate::water_surface::shoreline(&frame).unwrap();
        let mut ripples = WaterRipples::default();
        for pixel in image.data.as_mut().unwrap().chunks_exact_mut(4) {
            pixel[0] = 255;
        }
        ripples.update(&frame, Vec4::new(5., 5., 1., 1.), steps(), &mut image);
        for (i, pixel) in image.data.as_mut().unwrap().chunks_exact_mut(4).enumerate() {
            if i % 48 < 24 {
                pixel[0] = 0;
            }
        }
        ripples.update(&frame, Vec4::ZERO, Vec2::ZERO, &mut image);
        let field = ripples.field.as_ref().unwrap();
        assert_eq!(field.stencil.len(), 48 * 24);
        for i in 0..48 * 48 {
            if i % 48 < 24 {
                assert_eq!(
                    [
                        field.heights[i],
                        field.previous[i],
                        field.velocity[i],
                        field.scratch[i]
                    ],
                    [0.; 4]
                );
            }
        }
        let mut original = field.clone();
        ripples.update(&frame, Vec4::ZERO, Vec2::new(PHYSICS_PHASE, 0.), &mut image);
        original.previous.copy_from_slice(&original.heights);
        original.move_contact(Vec4::ZERO);
        if original.tick & 1 == 0 {
            original.ambient_drop();
        }
        reference_step(&mut original);
        let field = ripples.field.as_ref().unwrap();
        assert_eq!(field.heights, original.heights);
        assert_eq!(field.velocity, original.velocity);
    }

    fn frame() -> VisualWorldFrame {
        let mut frame = VisualWorldFrame {
            map_id: "Route6".into(),
            grid_size: UVec2::splat(12),
            tile_size: Vec2::splat(8.0),
            ..default()
        };
        frame.tiles = (0..12)
            .flat_map(|row| {
                (0..12).map(move |column| VisualTile {
                    column,
                    row,
                    source: VisualTileSource {
                        tileset_id: "johto".into(),
                        metatile_id: 0x35,
                        subtile_column: 0,
                        subtile_row: 0,
                        tile_index: 0x14,
                    },
                    texture: Handle::default(),
                    animation_frames: None,
                    priority: false,
                })
            })
            .collect();
        frame
    }

    fn steps() -> Vec2 {
        Vec2::new(std::f32::consts::TAU / 3.0, 0.0)
    }

    #[test]
    fn source_clock_holds_exactly_and_shore_distances_stay_byte_identical() {
        let frame = frame();
        let mut image = crate::water_surface::shoreline(&frame).unwrap();
        let distances = image
            .data
            .as_ref()
            .unwrap()
            .chunks_exact(4)
            .map(|p| [p[0], p[1]])
            .collect::<Vec<_>>();
        let mut ripples = WaterRipples::default();
        let contact = Vec4::new(5.0, 5.0, 0.8, 1.0);
        assert!(ripples.update(&frame, contact, steps(), &mut image));
        let held = ripples.field.clone();
        let bytes = image.data.clone();
        for step in [Vec2::ZERO, Vec2::new(f32::NAN, 0.0), Vec2::new(-1.0, 0.0)] {
            assert!(ripples.update(&frame, contact + Vec4::X, step, &mut image));
            assert_eq!(ripples.field, held);
            assert_eq!(image.data, bytes);
        }
        assert_eq!(
            image
                .data
                .as_ref()
                .unwrap()
                .chunks_exact(4)
                .map(|p| [p[0], p[1]])
                .collect::<Vec<_>>(),
            distances
        );
    }

    #[test]
    fn a_displaced_body_launches_waves_that_propagate_and_decay() {
        let frame = frame();
        let mut field = Field::new(&frame, 48, 48, vec![true; 48 * 48], None);
        field.move_contact(Vec4::new(6.0, 6.0, 0.7, 1.0));
        let initial = field.heights.clone();
        let initial_energy = initial.iter().map(|h| h * h).sum::<f32>();
        for _ in 0..12 {
            field.step();
        }
        assert!(
            initial
                .iter()
                .zip(&field.heights)
                .any(|(a, b)| *a == 0.0 && b.abs() > 0.0001)
        );
        let unchanged = field.heights.clone();
        field.move_contact(Vec4::new(6.0, 6.0, 0.7, 1.0));
        assert_eq!(
            field.heights, unchanged,
            "a stationary body adds no further energy"
        );
        for _ in 0..1200 {
            field.step();
        }
        assert!(
            field
                .heights
                .iter()
                .all(|v| v.is_finite() && v.abs() <= HEIGHT_LIMIT)
        );
        // A displaced volume has a persistent mean; only its wave energy decays.
        let mean = field.heights.iter().sum::<f32>() / field.heights.len() as f32;
        let energy = field
            .heights
            .iter()
            .map(|h| (h - mean).powi(2))
            .sum::<f32>();
        assert!(
            energy < initial_energy * 0.02,
            "damped wave energy: {energy}"
        );
    }

    #[test]
    fn banks_block_waves_and_streaming_preserves_world_registered_height_and_velocity() {
        let mut frame = frame();
        let mut wet = vec![true; 48 * 48];
        for y in 0..48 {
            wet[y * 48 + 24] = false;
        }
        let mut field = Field::new(&frame, 48, 48, wet, None);
        field.add_drop(Vec2::new(4.0, 6.0), 0.7, 0.025);
        for _ in 0..80 {
            field.step();
        }
        field.previous = field.heights.clone();
        assert!((0..48).all(|y| (24..48).all(|x| field.heights[y * 48 + x] == 0.0)));
        frame.grid_origin = IVec2::new(1, -1);
        let shifted = Field::new(&frame, 48, 48, vec![true; 48 * 48], Some(&field));
        for y in 4..48 {
            for x in 0..44 {
                let (new, old) = (y * 48 + x, (y - 4) * 48 + x + 4);
                assert_eq!(shifted.heights[new], field.heights[old]);
                assert_eq!(shifted.previous[new], field.previous[old]);
                assert_eq!(shifted.velocity[new], field.velocity[old]);
            }
        }
        frame.map_id = "OlivinePort".into();
        let different_map = Field::new(&frame, 48, 48, vec![true; 48 * 48], Some(&field));
        assert!(different_map.heights.iter().all(|h| *h == 0.0));
    }

    #[test]
    fn moving_and_leaving_water_restore_displaced_volume_and_batching_keeps_physics_identical() {
        let frame = frame();
        let mut field = Field::new(&frame, 48, 48, vec![true; 48 * 48], None);
        field.move_contact(Vec4::new(5.0, 6.0, 0.7, 1.0));
        let volume = field.heights.iter().sum::<f32>();
        field.move_contact(Vec4::new(7.0, 6.0, 0.7, 1.0));
        assert_eq!(field.heights[24 * 48 + 20], 0.0, "old foot volume restored");
        assert!(
            field.heights[24 * 48 + 28] < 0.0,
            "new foot displaces water"
        );
        assert!((field.heights.iter().sum::<f32>() - volume).abs() < 0.00001);
        field.move_contact(Vec4::ZERO);
        assert!(field.heights.iter().all(|h| h.abs() < 0.000001));

        let mut image0 = crate::water_surface::shoreline(&frame).unwrap();
        let mut image1 = image0.clone();
        let mut single = WaterRipples::default();
        let mut batched = WaterRipples::default();
        single.update(&frame, Vec4::ZERO, steps(), &mut image0);
        single.update(&frame, Vec4::ZERO, steps(), &mut image0);
        batched.update(&frame, Vec4::ZERO, steps() * 2.0, &mut image1);
        let (a, b) = (single.field.unwrap(), batched.field.unwrap());
        assert_eq!(a.heights, b.heights);
        assert_eq!(a.velocity, b.velocity);
        assert_eq!(a.tick, b.tick);
    }

    #[test]
    fn native_three_four_and_eight_frame_cycles_keep_the_same_fixed_physics_when_batched() {
        let frame = frame();
        for frames in [3, 4, 8] {
            let mut image0 = crate::water_surface::shoreline(&frame).unwrap();
            let mut image1 = image0.clone();
            let mut single = WaterRipples::default();
            let mut batch = WaterRipples::default();
            let mut previous = 0.0;
            for phase in 1..=frames {
                let encoded = (phase as f32 / frames as f32 * 255.0).round();
                let current = encoded / 255.0 * std::f32::consts::TAU;
                single.update(
                    &frame,
                    Vec4::ZERO,
                    Vec2::new(current - previous, 0.0),
                    &mut image0,
                );
                previous = current;
            }
            batch.update(
                &frame,
                Vec4::ZERO,
                Vec2::new(std::f32::consts::TAU, 0.0),
                &mut image1,
            );
            let (single, batch) = (single.field.unwrap(), batch.field.unwrap());
            assert_eq!(single.tick, 6, "{frames}-frame cycle");
            assert_eq!(
                single.heights, batch.heights,
                "{frames}-frame cycle heights"
            );
            assert_eq!(
                single.velocity, batch.velocity,
                "{frames}-frame cycle velocity"
            );
        }
    }

    #[test]
    fn ambient_disturbances_displace_water_in_both_directions_at_the_actual_step_cadence() {
        let frame = frame();
        let mut field = Field::new(&frame, 48, 48, vec![true; 48 * 48], None);
        let mut positive = false;
        let mut negative = false;
        for tick in (0..128).step_by(2) {
            field.tick = tick;
            let before = field.heights.iter().sum::<f32>();
            field.ambient_drop();
            let change = field.heights.iter().sum::<f32>() - before;
            positive |= change > 0.00001;
            negative |= change < -0.00001;
        }
        assert!(
            positive && negative,
            "ambient forcing must not pump water in only one direction"
        );
    }

    #[test]
    fn missing_source_and_ineligible_water_cannot_receive_disturbances() {
        let mut frame = frame();
        let mut image = crate::water_surface::shoreline(&frame).unwrap();
        frame.tiles.retain(|tile| tile.column >= 6);
        let mut ripples = WaterRipples::default();
        assert!(ripples.update(&frame, Vec4::new(3.0, 6.0, 1.0, 1.0), steps(), &mut image));
        assert!(
            (0..48).all(
                |y| (0..24).all(|x| ripples.field.as_ref().unwrap().heights[y * 48 + x] == 0.0)
            )
        );
        frame.map_id = "CeruleanGym".into();
        assert!(!ripples.update(&frame, Vec4::ZERO, steps(), &mut image));
        assert!(ripples.field.is_none());
    }
}
