//! Assemble each actor's vertical sheet once, in the installed portrait's
//! own palette. The cropped back and the full front have independent joints.
//! A cel always starts from the original inks, never the preceding drawing.

use bevy::asset::{AssetId, RenderAssetUsages};
use bevy::prelude::{Assets, Handle, Image, Rect, Vec2};

use super::choreography::{self, Action, Cel, Chart};
use super::eyes::Lid;
use super::{Element, Impact, bills, crests, expressions, eyes, strokes};
use crate::bevy_shell::double_motion::DoubleClip;
use crate::bevy_shell::composition_source_usage;

type Pixel = [u8; 4];

#[derive(Clone)]
pub(in crate::bevy_shell) struct Sheet {
    source: AssetId<Image>,
    handle: Handle<Image>,
    width: usize,
}

impl Sheet {
    pub(super) fn get<'a>(
        slot: &'a mut Option<Self>,
        source: &Handle<Image>,
        species: &str,
        back: bool,
        chart: &Chart,
        usage: RenderAssetUsages,
        images: &mut Assets<Image>,
    ) -> Option<&'a Self> {
        if slot.as_ref().is_none_or(|bank| bank.source != source.id()) {
            let image = images.get(source)?;
            let width = if back { 48 } else { 56 };
            if image.width() as usize != width || image.height() as usize != width {
                return None;
            }
            let original = image.data.as_deref()?;
            if original.len() != width * width * 4 {
                return None;
            }
            let original = original.as_chunks::<4>().0;
            let stance = Stance::new(original, width, back)?;
            // Only the doubles board is drawn. Its four partner strips are
            // sampled on the CPU, while singles draw the sheet directly.
            let mut strip = image.clone();
            strip.asset_usage = usage;
            let bytes = width * width * 4;
            let mut data = vec![0; bytes * Cel::STRIP.len()];
            data[..bytes].copy_from_slice(original.as_flattened());
            let parts = if back { chart.back } else { chart.front };
            let eyes = eyes::placement(species, back);
            let mut ink = vec![[0; 4]; width * width];
            let mut repairs = Vec::new();
            let frames = data.chunks_exact_mut(bytes);
            for (cel, dst) in Cel::STRIP.into_iter().zip(frames).skip(1) {
                ink.copy_from_slice(original);
                if cel.lid() != Lid::Open {
                    for eye in eyes {
                        eye.close(&mut ink, width, cel.lid());
                    }
                }
                if back {
                    crests::draw(species, cel, &mut ink, width);
                } else {
                    expressions::draw(species, cel, &mut ink, width);
                    bills::draw(species, cel, &mut ink, width);
                }
                let [a, b, lean, clearance] = chart.action.drawing(cel);
                let joints = [Joint::pose(parts[0], a), Joint::pose(parts[1], b)];
                let pixels = dst.as_chunks_mut::<4>().0;
                if a == 0 && b == 0 && lean == 0 {
                    pixels.copy_from_slice(&ink);
                } else {
                    draw_pose(&ink, pixels, width, joints, &stance, lean);
                    mend_outline(&ink, pixels, width, &mut repairs);
                }
                if !back && clearance > 0 {
                    let top = pixels.iter().position(|p| p[3] != 0).unwrap_or(0) / width;
                    // Only transparent rows wrap to the bottom.
                    pixels.rotate_left(top.min(clearance as usize) * width);
                }
                strokes::draw(chart.action, cel, pixels, width, back);
            }
            strip.texture_descriptor.size.height = (width * Cel::STRIP.len()) as u32;
            strip.data = Some(data);
            *slot = Some(Self {
                source: source.id(),
                handle: images.add(strip),
                width,
            });
        }
        slot.as_ref()
    }

    pub(super) fn region(&self, cel: Cel) -> (Handle<Image>, Rect) {
        let side = self.width as f32;
        let y = side * cel as usize as f32;
        (self.handle.clone(), Rect::new(0., y, side, y + side))
    }

    fn range(&self, cel: Cel) -> std::ops::Range<usize> {
        let bytes = self.width * self.width * 4;
        let start = cel as usize * bytes;
        start..start + bytes
    }

    pub(super) fn pixels<'a>(&self, cel: Cel, images: &'a Assets<Image>) -> Option<&'a [u8]> {
        images
            .get(&self.handle)?
            .data
            .as_deref()?
            .get(self.range(cel))
    }

    /// Resolve each partner separately, including staggered releases.
    /// The board uses the original picture's framing for every cel.
    pub(in crate::bevy_shell) fn partner(
        slot: &mut Option<Self>,
        source: &Handle<Image>,
        species: &str,
        position: usize,
        clip: &DoubleClip,
        images: &mut Assets<Image>,
    ) -> Option<(Handle<Image>, std::ops::Range<usize>)> {
        let (_, chart) = choreography::lookup(species)?;
        let cel = if clip.recall[position] && clip.progress() < 0.5 {
            Cel::Brace
        } else if clip.send_out[position] {
            chart.action.entry(clip.entry_progress(position)?)
        } else if clip.fainted[position] {
            Cel::Flinch
        } else if let Some(age @ 0..=10) = clip.hit_age(position) {
            let age = age as u8;
            clip.move_id
                .as_deref()
                .and_then(|id| Impact::for_move(clip.scene(), id, age))
                .unwrap_or(Impact {
                    age,
                    element: Element::Normal,
                    strong: false,
                })
                .reaction()
        } else if clip.actor == Some(position) && clip.move_id.is_some() {
            if let Some(program) = clip.program() {
                Cel::attack(program, clip.scene())
            } else if clip.animation.is_none() {
                // Unscripted strikes reach full extension at contact.
                Cel::gesture("STRIKE", clip.progress() * 0.5 / clip.impact().max(0.01))
            } else {
                Cel::Rest
            }
        } else {
            let millis = u64::from(clip.frame) * 1_000 / 60 + position as u64 * 397;
            chart.action.idle(millis, !eyes::placement(species, position >= 2).is_empty())
        };
        if cel == Cel::Rest {
            return None;
        }
        let sheet = Self::get(
            slot, source, species, position >= 2, chart, composition_source_usage(), images,
        )?;
        Some((sheet.handle.clone(), sheet.range(cel)))
    }
}

/// A handle to the same partner sheet used by the finite clips. Store
/// only the current exposure, never another copy of the picture data.
pub(in crate::bevy_shell) struct IdlePartner {
    sheet: Sheet,
    action: Action,
    blinks: bool,
    phase: u64,
    cel: Cel,
}

impl IdlePartner {
    pub(in crate::bevy_shell) fn new(
        slot: &mut Option<Sheet>,
        source: &Handle<Image>,
        species: &str,
        position: usize,
        images: &mut Assets<Image>,
    ) -> Option<Self> {
        let (_, chart) = choreography::lookup(species)?;
        let back = position >= 2;
        let sheet = Sheet::get(
            slot, source, species, back, chart, composition_source_usage(), images,
        )?;
        Some(Self {
            sheet: sheet.clone(),
            action: chart.action,
            blinks: !eyes::placement(species, back).is_empty(),
            phase: position as u64 * 397,
            cel: Cel::Rest,
        })
    }

    pub(in crate::bevy_shell) fn sample(&mut self, millis: Option<u64>) -> bool {
        let cel = millis.map_or(Cel::Rest, |t| self.action.idle(t + self.phase, self.blinks));
        let changed = self.cel != cel;
        self.cel = cel;
        changed
    }

    pub(in crate::bevy_shell) fn pixels<'a>(
        &self,
        images: &'a Assets<Image>,
    ) -> Option<(&'a [u8], &'a [u8])> {
        Some((
            self.sheet.pixels(Cel::Rest, images)?,
            self.sheet.pixels(self.cel, images)?,
        ))
    }
}

// A joint runs from a fixed socket to a moving tip. Orient the end of the
// part in its new direction as a rigid piece. Take up changes in reach
// along the shaft, keeping the width of a bill, petal or paw intact.
#[derive(Clone, Copy)]
struct Joint {
    origin: Vec2,
    axis: Vec2,
    length: f32,
    socket: f32,
    radius: f32,
    feather: f32,
    reach: Vec2,
    rotation: Vec2,
}

impl Joint {
    fn pose([x, y, tx, ty, radius, dx, dy]: [i8; 7], tenth: i8) -> Self {
        let origin = Vec2::new(f32::from(x), f32::from(y));
        let shaft = Vec2::new(f32::from(tx), f32::from(ty)) - origin;
        let travel = Vec2::new(f32::from(dx), f32::from(dy)) * (f32::from(tenth) * 0.1);
        let end = shaft + travel;
        let length = shaft.length().max(1.);
        let direction = shaft / length;
        // Limit foreshortening at the hinge, especially on small ears.
        // Rotate the end as one piece so its outside edge keeps its shape.
        let angle = shaft.perp_dot(end).atan2(shaft.dot(end)).clamp(-0.48, 0.48);
        let rotation = Vec2::from_angle(angle);
        let extension = (end.length() - length).clamp(-0.26 * length, 0.32 * length);
        let radius = f32::from(radius);
        Self {
            origin,
            axis: rotation.rotate(direction),
            length: length + extension,
            socket: 0.62 * length,
            radius: radius * 0.81,
            feather: (radius + 1.).max(travel.length() * 1.6),
            reach: direction * extension,
            rotation,
        }
    }

    // Project a destination pixel into the local coordinates of this part.
    // A short overlap at the socket closes the joint on the folded poses.
    fn displacement(self, point: Vec2) -> (Vec2, f32) {
        if self.rotation == Vec2::X && self.reach == Vec2::ZERO {
            return (Vec2::ZERO, 0.);
        }
        let relative = point - self.origin;
        let along = relative.dot(self.axis);
        if along <= 0. {
            return (Vec2::ZERO, 0.);
        }
        let across = relative.dot(self.axis.perp());
        let overhang = (along - self.length).max(0.);
        let distance = (across * across + overhang * overhang).sqrt();
        let falloff = (1. - (distance - self.radius) / self.feather).clamp(0., 1.);
        let smooth = |t: f32| {
            let t = t.min(1.);
            t * t * (3. - 2. * t)
        };
        let local = Vec2::new(
            relative.dot(self.rotation),
            relative.dot(self.rotation.perp()),
        );
        let turn = (relative - local) * (self.length / along).min(1.);
        let shift = turn + self.reach * smooth(along / self.length);
        (shift, falloff * smooth(along / self.socket))
    }
}

// A diagonal rotation can step over a one-pixel line. Close the missing
// ink only where an exposed fill meets an existing outline. Read from
// the uncorrected cel so repairs cannot grow from one pixel to the next.
fn mend_outline(original: &[Pixel], pixels: &mut [Pixel], width: usize, repairs: &mut Vec<usize>) {
    const INK: Pixel = [0, 0, 0, 255];
    for (i, pixel) in pixels.iter().enumerate() {
        if pixel[3] != 0 {
            continue;
        }
        let x = i % width;
        let mut line = false;
        let mut fill = false;
        let mut changed = original[i] != *pixel;
        for j in [
            (x > 0).then(|| i - 1),
            (x + 1 < width).then_some(i + 1),
            i.checked_sub(width),
            (i + width < pixels.len()).then_some(i + width),
        ]
        .into_iter()
        .flatten()
        {
            line |= pixels[j] == INK;
            fill |= pixels[j][3] != 0 && pixels[j] != INK;
            changed |= pixels[j] != original[j];
        }
        if line && fill && changed {
            repairs.push(i);
        }
    }
    for i in repairs.drain(..) {
        pixels[i] = INK;
    }
}

// Keep the stance fixed across all cels. A pivot at the toes lets the
// head lead a lunge without sliding the feet or stretching the face.
struct Stance {
    pivot: Vec2,
    radians: f32,
    back: bool,
}

impl Stance {
    fn new(source: &[Pixel], width: usize, back: bool) -> Option<Self> {
        let top = source.iter().position(|p| p[3] != 0)? / width;
        let base = source.iter().rposition(|p| p[3] != 0)? / width;
        let row = &source[base * width..(base + 1) * width];
        let left = row.iter().position(|p| p[3] != 0)?;
        let right = row.iter().rposition(|p| p[3] != 0)?;
        // Inverse sampling. The two banks face in opposite directions.
        let facing = if back { -1. } else { 1. };
        Some(Self {
            pivot: Vec2::new((left + right) as f32 * 0.5, base as f32),
            radians: facing / (base - top).max(24) as f32,
            back,
        })
    }
}

fn draw_pose(
    source: &[Pixel],
    target: &mut [Pixel],
    width: usize,
    joints: [Joint; 2],
    stance: &Stance,
    lean: i8,
) {
    let edge = (width - 1) as f32;
    let rotation = Vec2::from_angle(stance.radians * f32::from(lean));
    for (index, pixel) in target.iter_mut().enumerate() {
        let p = Vec2::new((index % width) as f32, (index / width) as f32);
        // Rotate the sockets and their attachments together. Sample the
        // source only once so a turn cannot blur a one-pixel outline.
        let relative = p - stance.pivot;
        let weight = (-relative.y / 6.).clamp(0., 1.);
        let turn = (relative - rotation.rotate(relative)) * weight;
        let (a, wa) = joints[0].displacement(p - turn);
        let (b, wb) = joints[1].displacement(p - turn);
        let mut delta = turn + (a * wa + b * wb) / (wa + wb).max(1.);
        if stance.back {
            // Never lift a cut-off shoulder away from the dialogue box.
            delta *= ((edge - p.y) / 7.).min(1.);
        }
        // Reserve the outside row for the contour on edge-to-edge art.
        let limit = |v: f32, d: f32| d.clamp(-0.65 * v, 0.65 * (edge - v));
        let x = (p.x - limit(p.x, delta.x)).round();
        let y = (p.y - limit(p.y, delta.y)).round();
        *pixel = if (0.0..=edge).contains(&x) && (0.0..=edge).contains(&y) {
            source[y as usize * width + x as usize]
        } else {
            [0; 4]
        };
    }
}
