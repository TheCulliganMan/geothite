//! Check printed pixels against the actual map edition without opening a session.

use std::collections::BTreeSet;
use std::env;

use anyhow::{Context, Result};
use crystal_render_api::minnesota_places;

#[test]
#[ignore = "requires a 358-map Minnesota edition in CRYSTAL_RENDER_TEST_PACK"]
fn minnesota_prints_cover_every_map_and_keep_warps_clear() -> Result<()> {
    let path = env::var_os("CRYSTAL_RENDER_TEST_PACK").context("external Minnesota pack")?;
    let pack = crystal_assets::read_verified_compiled_game_pack(path)?;
    let data = pack.data();
    let mut count = 0;
    let mut gyms = 0;
    for (id, map) in data.maps.iter().filter(|(id, _)| id.starts_with("Mn")) {
        count += 1;
        let width = usize::from(map.attributes.width);
        let height = usize::from(map.attributes.height);
        let events = map
            .events
            .warps
            .iter()
            .map(|w| (w.x, w.y))
            .chain(map.events.bg_events.iter().map(|e| (e.x, e.y)))
            .chain(map.events.coord_events.iter().map(|e| (e.x, e.y)))
            .chain(map.objects.iter().map(|o| (o.x, o.y)))
            .collect::<BTreeSet<_>>();
        let mut painted = BTreeSet::new();
        minnesota_places::draw(id, &mut |print| {
            let columns = print.art.first().expect("print has rows").len();
            assert!(columns > 0 && columns.is_multiple_of(8), "{id} width");
            assert!(print.art.len().is_multiple_of(8), "{id} height");
            assert!(
                print.art.iter().all(|row| {
                    row.len() == columns && row.bytes().all(|c| matches!(c, b'.' | b'0'..=b'3'))
                }),
                "{id} malformed artwork"
            );
            assert!(
                print.x >= 0
                    && print.y >= 0
                    && print.x as usize * 16 + columns <= width * 32
                    && print.y as usize * 16 + print.art.len() <= height * 32,
                "{id} print outside map at ({}, {})",
                print.x,
                print.y
            );
            // Transparent margins may straddle furniture. Only ink occupies a tile.
            let mut inked = BTreeSet::new();
            print.runs(|left, right, y, ink| {
                assert!(left < right && ink < print.inks.len(), "{id} invalid run");
                for x in left / 16..=(right - 1) / 16 {
                    inked.insert((x as u16, y as u16 / 16));
                }
            });
            assert!(
                !inked.is_empty(),
                "{id} blank print at ({}, {})",
                print.x,
                print.y
            );
            assert!(painted.is_disjoint(&inked), "{id} overlapping floor art");
            painted.extend(inked);
        });
        // The eight gyms and their review hall use the pack's floor art.
        // A second floor print here would cover the puzzle markings.
        if id.ends_with("Gym") || id == "MnGymReviewHall" {
            assert!(painted.is_empty(), "{id} duplicate floor artwork");
            let sheet = &map.attributes.tileset_name;
            if id.ends_with("Gym") {
                gyms += 1;
                assert!(sheet.starts_with("mn_gym_"), "{id} missing gym sheet");
            }
            let files = pack.runtime_files();
            let layout = &files[&format!("data/tilesets/{sheet}_metatiles.bin")];
            let art = &files[&format!("gfx/tilesets/{sheet}.2bpp")];
            assert!(
                !art.is_empty() && art.len().is_multiple_of(16),
                "{id} glyphs"
            );
            assert!(
                map.blocks
                    .iter()
                    .all(|&b| usize::from(b) < layout.len() / 16),
                "{id} missing gym floor block"
            );
        } else {
            assert!(!painted.is_empty(), "{id} missing artwork");
        }
        let tileset = &data.tilesets[&map.attributes.tileset_name];
        for (x, y) in painted {
            assert!(
                !events.contains(&(x, y)),
                "{id} art covers an event at ({x},{y})"
            );
            assert!(
                !map.script_block_changes
                    .iter()
                    .any(|change| (change.x / 2, change.y / 2) == (x / 2, y / 2)),
                "{id} art on a scripted block at ({x},{y})"
            );
            let (x, y) = (usize::from(x), usize::from(y));
            let block = map.blocks[y / 2 * width + x / 2];
            let collision = &tileset.collision[&format!("{block:02x}")][y % 2 * 2 + x % 2];
            assert!(
                matches!(collision.as_str(), "FLOOR" | "WATER"),
                "{id} print on {collision} at ({x}, {y})"
            );
        }
    }
    assert_eq!(count, 358, "unexpected Minnesota map inventory");
    assert_eq!(gyms, 8, "unexpected number of pack-drawn gym floors");
    Ok(())
}
