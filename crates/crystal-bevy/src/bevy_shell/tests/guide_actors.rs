//! Read the same Bevy entities as the LCD. The terrain camera covers a wider
//! area than the runtime object roster, so sample the roster independently.
use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use bevy::prelude::{App, Assets, Handle, Image, Sprite, Transform, Visibility};
use crystal_core::map::ObjectEvent;
use crystal_core::world::map::Direction;
use image::{RgbaImage, imageops};
use serde_json::{Value, json};

use super::{STEP, Section, digest, write_png};
use crate::bevy_shell::{
    BevyRuntimeShell, CLASSIC_SCROLL_HALO_TILES, PLAYFIELD_LEFT, PLAYFIELD_TOP, RenderedViewport,
    SOURCE_TILE_SIZE, TILE_SIZE, VisibleObjectSprite, mark_runtime_snapshot_dirty,
    minnesota_grass_priority, player_field,
};

struct Stamp {
    info: Value,
    depth: f32,
    pixels: RgbaImage,
    left: i32,
    top: i32,
}

// Opponents use a native blackout image on entry and the ordinary trainer
// front for withdrawal and results. The overhand throw belongs to the player.
pub(super) fn trainer_motion(
    runtime: &crystal_runtime::CrystalRuntime,
    out: &Path,
) -> Result<Value> {
    use crate::bevy_shell::{
        BATTLE_SLIDING_INTRO_FRAMES, BattlePortraitTravel, RenderedTilesetArt,
        VisibleTrainerExitAnimation, battle_sliding_intro_art, northstar_cast,
    };
    use crystal_core::battle::turn::BattleSide;
    use crystal_core::timing::GB_FRAME_DURATION_MS;
    use std::collections::BTreeSet;

    let names = runtime
        .data()
        .trainers
        .trainers
        .iter()
        .filter(|(key, _)| key.starts_with("MN_"))
        .map(|(key, trainer)| runtime.trainer_portrait(key, &trainer.trainer_class))
        .collect::<BTreeSet<_>>();
    ensure!(!names.is_empty(), "empty regional portrait roster");
    let root = runtime.materialize_runtime_files()?;
    let mut cache = RenderedTilesetArt::default();
    let mut images = Assets::default();
    let mut sheet = RgbaImage::new(560, 56 * (names.len() as u32).div_ceil(10));
    let mut fronts = RgbaImage::new(sheet.width(), sheet.height());
    for (i, name) in names.iter().enumerate() {
        let id = format!("battle-trainer:{name}");
        let entry = battle_sliding_intro_art(&mut cache, &root, &mut images, &id)?;
        let front = northstar_cast::battle_frame(&mut cache, &root, &id, &mut images)?;
        let frame = raster(&images, &front.handle, false)?;
        ensure!(frame.dimensions() == (56, 56), "unexpected portrait {name}");
        imageops::replace(&mut fronts, &frame, (i % 10 * 56) as i64, (i / 10 * 56) as i64);
        let pixels = raster(&images, &entry.handle, false)?;
        ensure!(pixels.dimensions() == (56, 56), "unexpected entry {name}");
        imageops::replace(
            &mut sheet,
            &pixels,
            (i % 10 * 56) as i64,
            (i / 10 * 56) as i64,
        );
    }
    let file = "trainer-entrance.png";
    write_png(&out.join(file), sheet)?;
    let portraits = out.join("trainer-portraits.png");
    write_png(&portraits, fronts)?;
    let intro = (0..BATTLE_SLIDING_INTRO_FRAMES)
        .map(|i| BattlePortraitTravel::Northstar.intro(i).1)
        .collect::<Vec<_>>();
    let mut exit = VisibleTrainerExitAnimation {
        side: BattleSide::Enemy,
        frame: 0,
        send_out_after: true,
    };
    let withdrawal = (0..exit.total_frames())
        .map(|i| {
            exit.frame = i;
            96 + (BattlePortraitTravel::Northstar.exit_offset(&exit)
                / (TILE_SIZE / SOURCE_TILE_SIZE as f32))
                .round() as i32
        })
        .collect::<Vec<_>>();
    let result = (0..64)
        .map(|i| BattlePortraitTravel::Northstar.result_x(i))
        .collect::<Vec<_>>();
    Ok(
        json!({"schema":1,"file":file,"sha256":digest(&out.join(file))?,"portraits":names,
        "frontSha256":digest(&portraits)?,
        "columns":10,"cell":56,"width":160,"tickMs":GB_FRAME_DURATION_MS,
        "introX":intro,"exitX":withdrawal,"resultX":result,"throw":null}),
    )
}

pub(super) struct Layer {
    canvas: RgbaImage,
    stamps: Vec<Stamp>,
    missing: BTreeMap<String, String>,
    previews: BTreeMap<String, Value>,
    sources: BTreeMap<String, Value>,
    atlas: Atlas,
}

#[derive(Default)]
pub(super) struct Atlas(Vec<RgbaImage>);

fn raster(images: &Assets<Image>, handle: &Handle<Image>, flip: bool) -> Result<RgbaImage> {
    let src = images.get(handle).context("missing sprite")?;
    let mut img = RgbaImage::from_raw(
        src.width(),
        src.height(),
        src.data.clone().context("CPU sprite")?,
    )
    .context("RGBA sprite")?;
    if flip {
        imageops::flip_horizontal_in_place(&mut img);
    }
    Ok(img)
}

impl Layer {
    pub(super) fn new(w: i32, h: i32) -> Self {
        Self {
            canvas: RgbaImage::new((w * STEP) as u32, (h * STEP) as u32),
            stamps: Vec::new(),
            missing: BTreeMap::new(),
            previews: BTreeMap::new(),
            sources: BTreeMap::new(),
            atlas: Atlas::default(),
        }
    }
}

impl Atlas {
    fn rect(&mut self, img: RgbaImage) -> [u32; 4] {
        let (w, h) = img.dimensions();
        let i = self
            .0
            .iter()
            .position(|f| *f == img)
            .unwrap_or_else(|| {
                self.0.push(img);
                self.0.len() - 1
            }) as u32;
        [i % 16 * 64, i / 16 * 64, w, h]
    }

    fn poses(&mut self, actor: &VisibleObjectSprite, images: &Assets<Image>) -> Result<Value> {
        self.capture(&actor.directional_frames, actor.strides.as_ref(), images)
    }

    pub(super) fn capture(
        &mut self,
        frames: &[(Handle<Image>, Option<Handle<Image>>, Option<Handle<Image>>)],
        strides: Option<&player_field::VerticalStrides>,
        images: &Assets<Image>,
    ) -> Result<Value> {
        let mut poses = json!({});
        let directions = [
            Direction::Down,
            Direction::Left,
            Direction::Up,
            Direction::Right,
        ];
        for (dir, (stand, walk, other)) in directions.into_iter().zip(frames) {
            let idle = self.rect(raster(images, stand, false)?);
            let mut frames = vec![idle];
            if let Some(walk) = walk {
                let a = self.rect(raster(images, walk, false)?);
                let mirror = other.is_none() && matches!(dir, Direction::Up | Direction::Down);
                let (second, flip) = player_field::stride(
                    other.as_ref().unwrap_or(walk),
                    mirror,
                    strides,
                    dir,
                );
                let b = self.rect(raster(images, second, flip)?);
                if a != idle || b != idle {
                    frames.push(a);
                    if a != b {
                        frames.extend([idle, b]);
                    }
                }
            }
            poses[serde_json::to_value(dir)?.as_str().context("direction")?] = json!(frames);
        }
        Ok(poses)
    }

    pub(super) fn save(&self, path: &Path) -> Result<()> {
        let mut sheet = RgbaImage::new(16 * 64, 64 * (self.0.len() as u32).div_ceil(16));
        for (i, img) in self.0.iter().enumerate() {
            ensure!(img.width() <= 64 && img.height() <= 64, "pose too large");
            imageops::replace(&mut sheet, img, (i % 16 * 64) as i64, (i / 16 * 64) as i64);
        }
        write_png(path, sheet)
    }
}

impl Layer {
    pub(super) fn collect(
        &mut self,
        section: &Section,
        app: &mut App,
        objects: &[ObjectEvent],
    ) -> Result<()> {
        let mut pending = vec![true; objects.len()];
        for (i, object) in objects.iter().enumerate() {
            if crystal_assets::link_club::is_link_peer_proxy(&section.map,object) {
                pending[i]=false;
                self.missing.insert(format!("{}:object:{}",section.map,i+1),"connected-peer-only".into());
            }

            self.sources.insert(
                format!("{}:object:{}", section.map, i + 1),
                json!({
                    "script":object.script, "local":[object.x,object.y], "sprite":object.sprite,
                    "movement":object.spritemovedata,"schedule":[object.hram_x,object.hram_y]
                }),
            );
        }
        let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
        let clock = *app.world().resource::<super::NativeRtcSource>();
        let (hidden, shown) = {
            let w = app
                .world()
                .resource::<BevyRuntimeShell>()
                .shell
                .session()
                .overworld();
            (
                w.hidden_object_identifiers.clone(),
                w.shown_object_identifiers.clone(),
            )
        };
        for slot in 0..objects.len() {
            if !pending[slot] {
                continue;
            }
            let name = &section.map;
            let id = format!("{name}:object:{}", slot + 1);
            let mut preview = false;
            {
                let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
                let w = shell.shell.session_mut().overworld_mut();
                w.hidden_object_identifiers.clone_from(&hidden);
                w.shown_object_identifiers.clone_from(&shown);
                ensure!(
                    w.objects[slot].script == objects[slot].script,
                    "source mismatch {id}"
                );
                let tile = w.object_runtime_tile_checked(slot, &w.objects[slot])?;
                super::guide_camera(w, tile);
                w.begin_map_object_setup();
                w.finish_map_object_setup()?;
                if !w.object_struct_is_visible(slot) {
                    let reason = if !w.is_object_visible(&w.objects[slot]) {
                        "runtime-hidden"
                    } else {
                        "not-loaded"
                    };
                    self.missing.insert(id.clone(), reason.into());
                    if let Some(key) = w.objects[slot].object_identifier.clone() {
                        w.hidden_object_identifiers.remove(&key);
                        w.shown_object_identifiers.insert(key);
                        w.begin_map_object_setup();
                        w.finish_map_object_setup()?;
                    }
                    if !w.object_struct_is_visible(slot) {
                        pending[slot] = false;
                        continue;
                    }
                    preview = true;
                }
                mark_runtime_snapshot_dirty(&mut shell);
            }
            // Render a new stationary scene. A camera jump cannot retain
            // entity indices from the previous local object roster.
            let shell = app
                .world_mut()
                .remove_resource::<BevyRuntimeShell>()
                .context("shell")?;
            *app = super::menu_render_test_app(shell);
            app.insert_resource(clock);
            app.update();
            app.update();
            let mut query = app
                .world_mut()
                .query::<(&VisibleObjectSprite, &Sprite, &Transform, &Visibility)>();
            let world = app.world();
            let shell = world.resource::<BevyRuntimeShell>();
            ensure!(shell.last_error.is_none(), "{id}: {:?}", shell.last_error);
            // Fullscreen adds distant actors after the cached gameplay
            // snapshot. Resolve the identical presentation slot order.
            let mut snapshot = shell
                .cached_snapshot
                .as_ref()
                .context("object snapshot")?
                .1
                .clone();
            crate::bevy_shell::object_presentation::expand_shared(&mut snapshot, shell)?;
            let view = world.resource::<RenderedViewport>();
            ensure!(view.map_name.as_deref() == Some(name), "wrong map {id}");
            let (vx, vy) = view.viewport_origin.context("actor viewport")?;
            let images = world.resource::<Assets<Image>>();
            let priority = images
                .get(view.map_priority_texture.as_ref().context("priority")?)
                .context("priority pixels")?;
            for (actor, sprite, tr, visibility) in query.iter(world) {
                let i = *snapshot
                    .visible_object_slots
                    .get(actor.object_index)
                    .context("visible object slot")?;
                ensure!(
                    actor.object_identifier == objects[i].object_identifier,
                    "sprite identity {name}/{i}"
                );
                let design = actor.field_design.map(|look| look.source);
                if preview {
                    if i == slot {
                        let frames = self.atlas.poses(actor, images)?;
                        self.previews.insert(
                            id.clone(),
                            json!({"frames":frames,"facing":actor.world_facing,"design":design}),
                        );
                    }
                    continue;
                }
                if !pending[i] || *visibility == Visibility::Hidden {
                    continue;
                }
                let w = shell.shell.session().overworld();
                let tile = actor
                    .object_identifier
                    .as_ref()
                    .and_then(|id| snapshot.visible_object_runtime_tiles.get(id))
                    .copied()
                    .unwrap_or(w.object_runtime_tile_checked(i, &w.objects[i])?);
                let size = sprite.custom_size.context("object bounds")?;
                let width = (size.x / scale).round() as u32;
                let height = (size.y / scale).round() as u32;
                let left = i32::from(vx) * SOURCE_TILE_SIZE as i32
                    + ((tr.translation.x - size.x / 2. - PLAYFIELD_LEFT) / scale).round() as i32;
                let top = i32::from(vy) * SOURCE_TILE_SIZE as i32
                    + ((PLAYFIELD_TOP - tr.translation.y - size.y / 2.) / scale).round() as i32;
                // Do not stamp a distant actor whose body extends beyond this camera's
                // priority texture. Fullscreen can retain object sprites at its fringe;
                // a cropped mask must not become a permanently head-only map stamp.
                // Leave the actor pending for its own centered camera below.
                let mask_left = i32::from(vx - CLASSIC_SCROLL_HALO_TILES) * SOURCE_TILE_SIZE as i32;
                let mask_top = i32::from(vy - CLASSIC_SCROLL_HALO_TILES) * SOURCE_TILE_SIZE as i32;
                if !actor.above_priority
                    && (left < mask_left || top < mask_top
                        || left + width as i32 > mask_left + priority.width() as i32
                        || top + height as i32 > mask_top + priority.height() as i32)
                {
                    continue;
                }
                let mut pixels = raster(images, &sprite.image, sprite.flip_x)?;
                if pixels.dimensions() != (width, height) {
                    pixels =
                        imageops::resize(&pixels, width, height, imageops::FilterType::Nearest);
                }
                let tint = sprite.color.to_srgba();
                let person = minnesota_grass_priority::regional_person(actor, sprite);
                for (x, y, pixel) in pixels.enumerate_pixels_mut() {
                    for (c, t) in pixel
                        .0
                        .iter_mut()
                        .zip([tint.red, tint.green, tint.blue, tint.alpha])
                    {
                        *c = (f32::from(*c) * t).round() as u8;
                    }
                    let px = left + x as i32;
                    let py = top + y as i32;
                    if !(0..section.width * STEP).contains(&px)
                        || !(0..section.height * STEP).contains(&py)
                    {
                        pixel[3] = 0;
                    } else if person
                        && y < minnesota_grass_priority::HUMAN_ROWS as u32
                        && minnesota_grass_priority::tall_grass(
                            w, (px / STEP) as i16, (py / STEP) as i16,
                        )
                    {
                        // The LCD redraws this part of the person over the blades.
                        continue;
                    } else if !actor.above_priority {
                        let sx = px
                            - i32::from(vx - CLASSIC_SCROLL_HALO_TILES) * SOURCE_TILE_SIZE as i32;
                        let sy = py
                            - i32::from(vy - CLASSIC_SCROLL_HALO_TILES) * SOURCE_TILE_SIZE as i32;
                        if sx < 0
                            || sy < 0
                            || sx >= priority.width() as i32
                            || sy >= priority.height() as i32
                        {
                            pixel[3] = 0;
                            continue;
                        }
                        let alpha = priority.data.as_ref().context("priority")?
                            [(sy as usize * priority.width() as usize + sx as usize) * 4 + 3];
                        pixel[3] = (u16::from(pixel[3]) * u16::from(255 - alpha) / 255) as u8;
                    }
                }
                let key = format!("{name}:object:{}", i + 1);
                pending[i] = false;
                if !pixels.pixels().any(|p| p[3] != 0) {
                    self.missing.insert(key, "occluded".into());
                    continue;
                }
                let left = left + section.x * STEP;
                let top = top + section.y * STEP;
                let x = i32::from(tile.x) + section.x;
                let y = i32::from(tile.y) + section.y;
                ensure!(
                    (left - x * STEP).abs() <= STEP
                        && (top + height as i32 - (y + 1) * STEP).abs() <= STEP,
                    "anchor {key} {left},{top} {x},{y}"
                );
                let frames = self.atlas.poses(actor, images)?;
                let info = json!({
                    "id":key, "x":x, "y":y, "bounds":[left,top,width,height],
                    "facing":actor.world_facing, "frames":frames, "design":design
                });
                self.stamps.push(Stamp {
                    info,
                    pixels,
                    left,
                    top,
                    depth: tr.translation.z,
                });
            }
            if preview {
                pending[slot] = false;
            } else if pending[slot] {
                self.missing.insert(id, "no-rendered-sprite".into());
                pending[slot] = false;
            }
        }
        Ok(())
    }

    pub(super) fn publish(mut self, out: &Path, slug: &str, period: &str) -> Result<Value> {
        self.stamps.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        let visible = self.stamps.len();
        let mut sprites = Vec::new();
        for stamp in self.stamps {
            imageops::overlay(
                &mut self.canvas,
                &stamp.pixels,
                stamp.left.into(),
                stamp.top.into(),
            );
            sprites.push(stamp.info);
        }
        let mut data = json!({"schema":1,"visible":visible,"total":visible+self.missing.len(),"sprites":sprites,"excluded":self.missing,"file":null,"atlas":null});
        data["previews"] = json!(self.previews);
        if period == "day" {
            data["sources"] = json!(self.sources);
        }
        if !self.atlas.0.is_empty() {
            let file = format!("{slug}-actors-{period}.png");
            let atlas = format!("{slug}-poses-{period}.png");
            if visible > 0 {
                write_png(&out.join(&file), self.canvas)?;
                data["file"] = json!(file);
                data["sha256"] = json!(digest(&out.join(&file))?);
            }
            self.atlas.save(&out.join(&atlas))?;
            data["atlas"] = json!(atlas);
            data["atlasSha256"] = json!(digest(&out.join(&atlas))?);
        }
        Ok(data)
    }
}
