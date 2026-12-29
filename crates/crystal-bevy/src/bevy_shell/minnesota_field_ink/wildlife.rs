//! Cosmetic, non-interactive Pokémon in tall grass and open lake water.
//! Both views draw on the same encounter slots, local zone and story gates.
#[cfg(feature = "voxel-view")]
pub(in crate::bevy_shell) mod sightings;
use std::collections::BTreeMap;

use image::RgbaImage;

use super::super::{BevyRuntimeShell, pokemon_overworld_art};
use super::landscape::variation;
use super::scenery::{Field, Pen, Window};

// Small silhouettes from active Northwoods families only. In particular,
// uncurated pack species, generic menu icons and guest packs cannot supply
// an arbitrary extra actor just by appearing in an encounter slot.
const SWIMMERS: &[&str] = &[
    "LOOBIT", "YODELOON", "TAPDUCK", "DARTDUCK", "CHORIP", "HISSIP", "SCUTLET",
    "JIGLET", "PIKELING", "RILLBOW", "RONDIVE", "PINGLET", "CLINKLAW",
];
const FORAGERS: &[&str] = &[
    "NIBBIN", "CACHEEK", "PINIT", "BRISTUB", "VELVAWN", "PODLET", "DRIPTIP", "DEWDANT",
    "TESSLARV", "TUSSNIP", "WADEBUD", "TAPDUCK", "PIPBOOM", "OATLET", "BLUESTIP",
    "CRISPIP", "FLAPIP", "PASQUIB", "CHORIP", "MAYQUIP", "RUSTLEBEE", "CROOKIT",
    "OWLETCH", "SMOULDEN", "HATCHRUSH", "MOTHOSAIC", "LATCHQUILL", "RIMEPELT", "PATCHEBEE",
    "DAKOTASKIP", "VANECHICK", "BURROWBILL", "SNOWPIP", "MIDGEBIT",
];

#[derive(Default)]
pub(super) struct Album {
    banks: BTreeMap<&'static str, Option<RgbaImage>>,
}

pub(super) struct Range {
    x: i32,
    y: i32,
    length: i32,
    seed: usize,
    water: bool,
}

impl Range {
    pub(super) fn at(field: &Field<'_>, x: i32, y: i32, cell: &str) -> Option<Self> {
        let water = cell == "WATER";
        let name = field.map.map_name.as_str();
        // Reserve the shipping channel, the scripted island calls and
        // the launch with its story partner. Stay out of fishing tackle.
        if matches!(name, "MnDuluth" | "MnGrandMarais" | "MnLeechLake" | "MnBrainerd")
            || name.starts_with("MnBoundarySafari")
            || !name.starts_with("MnR") && !matches!(name,
                "MnBoundaryWaters" | "MnLakeItasca" | "MnMilleLacs" | "MnDetroitLakes")
        {
            return None;
        }
        let seed = variation(x, y);
        // A world-anchored sampling lattice sets a minimum distance between
        // Pokémon. A single patch can support only one run per rank.
        if water {
            if x % 9 != (variation(y, 27) % 7) as i32 || y % 7 != 3 || seed % 3 == 1 {
                return None;
            }
            if matches!(name, "MnMilleLacs" | "MnDetroitLakes" | "MnBoundaryWaters" | "MnR15C00R00")
                && matches!(y, 17 | 24 | 31)
            {
                return None;
            }
        } else if y % 2 != 0 || seed % 3 == 0 || field.cell(x - 1, y) == Some(cell) {
            return None;
        }
        let limit = if water { 5 } else { 4 };
        let span = (0..limit).take_while(|&dx| {
            field.cell(x + dx, y) == Some(cell)
                && !field.reserved(x + dx, y)
                && (!water || [y - 1, y + 1].into_iter().all(|v| field.cell(x + dx, v) == Some(cell)))
        }).count();
        let minimum = if water { 4 } else { 2 };
        if span < minimum {
            return None;
        }
        Some(Self { x, y, length: (span as i32 - 1) * 16, seed, water })
    }

    fn species(
        &self,
        shell: &BevyRuntimeShell,
        snapshot: &crystal_runtime::RuntimeShellSnapshot,
        morning: bool,
        night: bool,
        visit: usize,
    ) -> Option<&'static str> {
        let data = shell.shell.runtime().data();
        let wild = data.wild_encounters.get(&snapshot.overworld.map_name)?;
        let table = if self.water {
            wild.water.as_ref()
        } else {
            wild.zone_at(self.x as i16, self.y as i16).map(|z| &z.grass).or(wild.grass.as_ref())
        };
        let table = table?;
        let slots = if night {
            &table.night
        } else if morning {
            &table.morning
        } else {
            &table.day
        };
        let choices = if self.water { SWIMMERS } else { FORAGERS };
        let offset = self.seed.wrapping_add(visit) % choices.len();
        choices.iter().cycle().skip(offset)
            .take(choices.len()).find(|&&id| {
                slots.iter().any(|slot| slot.species == id)
                    && (crystal_assets::StarterHabitats::starter(id).is_none()
                        || !super::super::regional_dex_areas::starter_habitats(snapshot).locked(id))
            }).copied()
    }

    pub(super) fn paint(
        &self,
        shell: &BevyRuntimeShell,
        album: &mut Album,
        morning: bool,
        window: Window,
        tick: usize,
        put: &mut Pen<'_>,
    ) {
        // Arrive, cross the patch and return to cover. Leave a quiet interval
        // between visits so an empty bank can surprise the player next time.
        // This uses the same world clock as the water, even across camera pans.
        let pace = if self.water { 2 } else { 3 };
        let stride = (self.length + pace - 1) / pace;
        let half = stride + 17;
        let duration = (half * 2 + 8) as usize;
        let cycle = duration + 48 + self.seed % 72;
        let local = tick.wrapping_add(self.seed);
        let age = local % cycle;
        if age >= duration {
            return;
        }
        let Some((revision, snapshot)) = &shell.cached_snapshot else { return };
        if *revision != shell.snapshot_revision {
            return;
        }
        let Some(species) = self.species(shell, snapshot, morning, window.night, local / cycle) else {
            return;
        };
        let bank = album.banks.entry(species).or_insert_with(|| {
            let id = pokemon_overworld_art::sprite_id_if_present(&shell.asset_root, species)?;
            pokemon_overworld_art::read_source(&shell.asset_root, &id).ok().flatten()
        });
        let Some(art) = bank else { return };
        let phase = age.saturating_sub(8) as i32;
        let east = phase < half;
        let t = phase % half;
        let moving = age >= 8 && t < stride;
        let distance = (t * pace).min(self.length);
        let x = self.x * 16 + if east { distance } else { self.length - distance };
        let y = self.y * 16 + if self.water {
            [0, 1, 2, 2, 1, 0, -1, -2, -2, -1][(phase / 3 % 10) as usize]
        } else {
            0
        };
        let player = &snapshot.overworld.tile;
        let near = (i32::from(player.x) * 16 - x).abs().max((i32::from(player.y) * 16 - y).abs());
        // Dip at the far end or sink into the grass as the player nears.
        let hide = if age < 8 {
            16 - age as i32 * 2
        } else if !east {
            (9 - (duration - age) as i32).max(0) * 2
        } else if !moving {
            (8 - (t - stride - 8).abs()) * 2
        } else {
            0
        };
        let depth = hide.max((34 - near).clamp(0, 16));
        if self.water {
            let spread = if depth > 4 { depth / 3 } else { phase % 3 };
            for u in -8..=8_i32 {
                let arc = (8 - u.abs()) / 3;
                put(x + 8 + u, y + 13 + arc, window.tint(0x204e76), 145);
                if u.abs() > 3 {
                    put(x + 8 + u + u.signum() * spread, y + 12 + arc, window.tint(0xc7fffb), 200);
                }
            }
        }
        if depth >= 16 {
            return;
        }
        let glance = !moving && t >= stride + 6;
        use crystal_assets::minnesota_small_sprite::FieldPose;
        let pose = if moving {
            let distance = (t * pace).max(0) as f32 / 16.0;
            FieldPose::travel(distance.fract(), distance as i32 % 2 == 1)
        } else {
            FieldPose::Rest
        };
        let frame = pose.frame(if glance { 0 } else { 2 });
        for row in 0..16 {
            let v = row + depth - if self.water { 0 } else { 2 };
            // Use a ragged grass silhouette over the feet, or a level
            // waterline across the lowest part of a paddling sprite.
            for col in 0..16 {
                let cutoff = if self.water { 13 } else { 12 + ((col + x) % 3) };
                if v > cutoff {
                    continue;
                }
                let src_x = if east && !glance { 15 - col } else { col };
                let pixel = art.get_pixel(src_x as u32, (frame * 16 + row as usize) as u32);
                if pixel[3] == 0 {
                    continue;
                }
                let [r, g, b, _] = pixel.0;
                put(x + col, y + v, window.tint(u32::from_be_bytes([0, r, g, b])), 255);
            }
        }
    }
}
