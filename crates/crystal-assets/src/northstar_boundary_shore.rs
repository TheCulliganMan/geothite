//! The four camps share a single outdoor tile bank. The shoreline plan opens
//! new inlets and dry paths only on former forest blocks. Art variants inherit
//! both their collision and their renderer's relief from the underlying block.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};

use super::{Atlas, Scene, Sheet, grain, landscape_seed, write_sheet};
use crate::{CompiledGamePack, MapModule, authored_town_publication, northstar_cave_overhaul};

const BANK: &str = "mn_boundary_safari";
const PLAN: &str =
    include_str!("../../../planning/minnesota/revisions/boundary-v02/shoreline.json");
const ART: &str = include_str!("../../../planning/minnesota/revisions/boundary-v02/lake-art.json");
const FOREST: &str =
    include_str!("../../../planning/minnesota/revisions/scenery-v01/landscapes.json");
const BASE: &str = "MnBoundaryWaters";
const PINE: &str = "MnBoundarySafariC00R00";
const REED: &str = "MnBoundarySafariC00R02";
const GRANITE: &str = "MnBoundarySafariC01R00";
const QUIET: &str = "MnBoundarySafariC01R01";
const RETURN: &str = "MnBoundarySafariC01R02";

fn meadow(map: &mut MapModule, rows: &[String]) -> Result<()> {
    let w = usize::from(map.attributes.width);
    let h = usize::from(map.attributes.height);
    ensure!(
        w == 32 && h == rows.len() && map.script_block_changes.is_empty(),
        "unexpected site in {}",
        map.id
    );
    for (y, line) in rows.iter().enumerate() {
        ensure!(line.len() == w, "invalid shoreline width in {}", map.id);
        for (x, value) in line.bytes().enumerate() {
            let target = match value {
                b'.' => continue,
                b'~' => 0x35,
                b'+' => 1,
                b'o' => 2,
                _ => anyhow::bail!("unknown contour in {}", map.id),
            };
            let block = &mut map.blocks[y * w + x];
            ensure!(
                *block == 5 && x > 0 && y > 0 && x + 1 < w && y + 1 < h,
                "shore crossed a trail, map seam or fixture at {} ({x},{y})",
                map.id
            );
            *block = target;
        }
    }

    // Recut the banks after adding the waterways. Never exchange the buoy,
    // the end of the pier, or a connection for a decorative water block.
    let water = |b: u16| matches!(b, 0x35 | 0x54 | 0x55 | 0x58 | 0x59 | 0x76 | 0x79 | 0x7a);
    let wet: Vec<_> = map.blocks.iter().map(|&b| water(b) || b == 0x3a).collect();
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let i = y * w + x;
            if !water(map.blocks[i]) {
                continue;
            }
            map.blocks[i] = match (wet[i - w], wet[i - 1], wet[i + 1]) {
                (false, false, _) => 0x54,
                (false, true, false) => 0x55,
                (false, true, true) => 0x76,
                (true, false, _) => 0x58,
                (true, true, false) => 0x59,
                _ if !wet[i - w - 1] => 0x79,
                _ if !wet[i - w + 1] => 0x7a,
                _ => 0x35,
            };
        }
    }
    Ok(())
}

fn grove(name: &str, x: usize, y: usize, seed: u32) -> &'static str {
    let spot = grain(seed, x, y);
    let stand = grain(!seed, (x + spot % 2) / 3, (y + (spot >> 5) % 2) / 2);
    if name == GRANITE && x >= 23 && y >= 12 && !spot.is_multiple_of(5) {
        return "basalt";
    }
    match stand % 12 {
        0 if !spot.is_multiple_of(4) => "maple",
        1 | 2 => "birch",
        3 | 4 if name != PINE => "cedars",
        _ if spot.is_multiple_of(3) => "spruce",
        _ => "white-pines",
    }
}

/// Keep the original complete tree plots for the eight large 3D landmarks.
fn lookout(name: &str, x: usize, y: usize) -> bool {
    matches!(
        (name, x, y),
        (BASE, 13, 4)
            | (BASE, 25, 17)
            | (REED, 17, 3)
            | (PINE, 17, 13)
            | (GRANITE, 26 | 27, 18)
            | (QUIET, 20 | 21, 22)
    )
}

fn landscape(map: &MapModule) -> Scene {
    let name = map.id.as_str();
    let seed = landscape_seed(name);
    let w = usize::from(map.attributes.width);
    let mut layers = Vec::new();
    for (i, &id) in map.blocks.iter().enumerate() {
        let (x, y) = (i % w, i / w);
        let r = grain(seed, x, y);
        let ink = match id {
            5 if !lookout(name, x, y) => (0, 0, grove(name, x, y, seed)),
            0x35 if r.is_multiple_of(4) => (r % 3, (r >> 7) % 4, "eddy"),
            0x35 if r % 11 == 1 => (1, 1, "pads"),
            0x54 | 0x58 if r.is_multiple_of(3) => (1, 1, "catkin"),
            0x55 | 0x59 if r % 3 == 1 => (1, 1, "pads"),
            2 if r.is_multiple_of(7) => (1, 2, "trail"),
            _ => continue,
        };
        layers.push((x * 4 + ink.0, y * 4 + ink.1, ink.2.to_owned()));
    }
    // Coordinates in walking squares. The low embers sit inside the stones,
    // leaving the full interaction area of each stone and sign intact.
    let fire = match name {
        REED => Some((27, 6)),
        PINE => Some((29, 27)),
        GRANITE => Some((51, 40)),
        RETURN => Some((37, 0)),
        _ => None,
    };
    if let Some((x, y)) = fire {
        layers.push((2 * x, 2 * y, "hearth".into()));
    }
    if name == BASE {
        // Two red hulls pulled ashore alongside the outfitter and rest stop.
        layers.push((14 * 4, 6 * 4, "canoe".into()));
        layers.push((22 * 4, 19 * 4, "canoe".into()));
    }
    Scene {
        source: BANK.into(),
        private: None,
        surfaces: BTreeMap::new(),
        layers,
    }
}

fn palette(sheet: &mut Sheet, keep: &BTreeSet<u16>) -> Result<()> {
    // Only these seven exteriors use this sheet. Free the unrelated city
    // drawings while protecting the live blocks, Cut replacements and animation.
    let mut live = BTreeSet::from([0x20, 0x38, 0x40, 0x5b, 0x71, 0x72, 0xb1, 0xb5]);
    live.extend(sheet.shades.keys().copied());
    for (id, glyphs) in sheet.layout.as_chunks_mut::<16>().0.iter_mut().enumerate() {
        if keep.contains(&u16::try_from(id)?) {
            live.extend(glyphs.iter().copied());
        } else {
            glyphs.fill(0);
        }
    }
    sheet.available = (32..=254).filter(|id| !live.contains(id)).collect();
    let pine = [[151, 193, 95], [59, 132, 88], [27, 68, 62]];
    let granite = [[211, 192, 149], [128, 119, 108], [63, 73, 80]];
    for tile in [0x1e, 0x1f, 0x2e, 0x2f, 0x3e, 0x3f] {
        sheet.shades.insert(tile, pine);
    }
    for tile in [0x3b, 0x3d, 0x4b, 0x4c, 0x4d, 0x5c, 0x5d] {
        sheet.shades.insert(tile, granite);
    }
    sheet
        .shades
        .insert(0x14, [[106, 193, 198], [37, 121, 155], [26, 96, 133]]);
    sheet
        .shades
        .insert(4, [[177, 212, 105], [69, 142, 76], [32, 91, 55]]);
    sheet
        .shades
        .insert(5, [[146, 184, 92], [105, 165, 105], [47, 101, 76]]);
    sheet
        .shades
        .insert(6, [[219, 195, 137], [186, 157, 102], [137, 109, 88]]);
    Ok(())
}

pub(crate) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let plan: BTreeMap<String, Vec<String>> = serde_json::from_str(PLAN)?;
    let mut atlas: Atlas = serde_json::from_str(FOREST)?;
    let local: Atlas = serde_json::from_str(ART)?;
    atlas.motifs.extend(local.motifs);
    atlas.inks.extend(local.inks);
    for (name, motif) in &atlas.motifs {
        motif.check(&atlas.inks).with_context(|| name.clone())?;
    }
    let mut maps: Vec<_> = pack
        .data
        .maps
        .values()
        .filter(|map| map.attributes.tileset_name == BANK)
        .cloned()
        .collect();
    ensure!(
        maps.len() == 7 && plan.len() == 7,
        "unexpected users of the preserve atlas"
    );
    let mut keep = BTreeSet::from([
        0, 1, 2, 3, 4, 5, 0x35, 0x3f, 0x54, 0x55, 0x58, 0x59, 0x76, 0x79, 0x7a,
    ]);
    for map in &mut maps {
        keep.extend(map.blocks.iter().copied());
        keep.insert(u16::from(map.attributes.border_block));
        meadow(map, plan.get(&map.id).context("unmapped outdoor bank")?)?;
    }
    let home = maps
        .iter()
        .find(|map| map.id == BASE)
        .context("missing basecamp")?;
    let mut sheet = Sheet::open(pack, home, &landscape(home))?;
    palette(&mut sheet, &keep)?;
    let mut shapes = BTreeMap::new();
    for map in &mut maps {
        let scene = landscape(map);
        let original = map.blocks.clone();
        sheet
            .paint(map, &scene, &atlas)
            .with_context(|| map.id.clone())?;
        for (&from, &to) in original.iter().zip(&map.blocks) {
            if from != to {
                ensure!(
                    sheet.definition.collision[&format!("{from:02x}")]
                        == sheet.definition.collision[&format!("{to:02x}")],
                    "permission changed in {}",
                    map.id
                );
                if let Some(old) = shapes.insert(to, from) {
                    ensure!(old == from, "inconsistent sculpture");
                }
            }
        }
    }
    pack.runtime_files.insert(
        format!("data/tilesets/{BANK}_repaint.json"),
        serde_json::to_vec(&(BANK, shapes))?,
    );
    write_sheet(pack, BANK, sheet)?;
    for map in maps {
        northstar_cave_overhaul::validate_native_art(pack, &map)?;
        authored_town_publication::replace(pack, map)?;
    }
    Ok(())
}
