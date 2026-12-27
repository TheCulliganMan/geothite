//! Source-specific cinematic prop refinements. These draw below actors and
//! preserve every collision, event, warp and dynamic block replacement.
use super::{ResolvedRenderSource, Tile, decode};
use crate::bevy_shell::tileset_collision_tokens;
use std::sync::LazyLock;

macro_rules! painting {
     ($name:ident, $file:literal, $x:expr, $y:expr) => {
         static $name: LazyLock<Vec<Tile>> = LazyLock::new(|| decode(
             [$x * 32, $y * 32], include_bytes!(concat!("cinematic-panels/", $file, ".png"))
         ));
     };
 }
painting!(STUDIO1, "studio-1-off", 2, 2);
painting!(STUDIO1_LIT, "studio-1-on", 2, 2);
painting!(STUDIO2, "studio-2-off", 4, 2);
painting!(STUDIO2_LIT, "studio-2-on", 4, 2);
painting!(STUDIO3, "studio-3-off", 6, 2);
painting!(STUDIO3_LIT, "studio-3-on", 6, 2);
painting!(ORDER, "studio-order", 4, 1);
painting!(TX, "transmitter-desk-off", 3, 2);
painting!(TX_LIT, "transmitter-desk-on", 3, 2);
painting!(CARRIER, "transmitter-carrier-off", 4, 0);
painting!(CARRIER_LIT, "transmitter-carrier-on", 4, 0);
painting!(PORTRAIT, "manor-portrait", 5, 0);
painting!(STEAMER, "manor-steamer", 9, 3);
painting!(TOY, "manor-toy", 6, 4);
painting!(DRILL, "intake-1-off", 8, 5);
painting!(DRILL_LIT, "intake-1-on", 8, 5);
painting!(OUTLET, "intake-2-off", 10, 9);
painting!(OUTLET_LIT, "intake-2-on", 10, 9);
painting!(BYPASS, "intake-3-off", 6, 5);
painting!(BYPASS_LIT, "intake-3-on", 6, 5);
painting!(BOARD, "intake-board", 5, 0);

painting!(VALVE, "basin-valve-off", 7, 4);
painting!(VALVE_LIT, "basin-valve-on", 7, 4);
painting!(ECUT, "basin-ecut-off", 16, 17);
painting!(ECUT_LIT, "basin-ecut-on", 16, 17);
painting!(WSTART, "basin-wstart-off", 4, 12);
painting!(WSTART_LIT, "basin-wstart-on", 4, 12);
painting!(DRAIN, "basin-drain-off", 17, 10);
painting!(DRAIN_LIT, "basin-drain-on", 17, 10);
painting!(WINCH, "basin-winch-off", 37, 20);
painting!(WINCH_LIT, "basin-winch-on", 37, 20);
painting!(WEST, "basin-west-off", 12, 19);
painting!(WEST_LIT, "basin-west-on", 12, 19);
painting!(EAST, "basin-east-off", 36, 18);
painting!(EAST_LIT, "basin-east-on", 36, 18);
painting!(REEDS, "basin-reeds-off", 20, 4);
painting!(REEDS_LIT, "basin-reeds-on", 20, 4);
painting!(LAKE, "basin-lake-off", 28, 5);
painting!(LAKE_LIT, "basin-lake-on", 28, 5);
painting!(FLOAT_W, "basin-float-w-off", 23, 29);
painting!(FLOAT_W_LIT, "basin-float-w-on", 23, 29);
painting!(FLOAT_E, "basin-float-e-off", 25, 29);
painting!(FLOAT_E_LIT, "basin-float-e-on", 25, 29);

type Blocks<'a> = &'a [u16];
fn block(source: &ResolvedRenderSource<'_>, x: usize, y: usize) -> Option<u16> {
    let width = usize::from(source.map.attributes.width);
    if x >= width || y >= usize::from(source.map.attributes.height) {
        return None;
    }
    source.map.blocks.get(y * width + x).copied()
}
fn matches(
    source: &ResolvedRenderSource<'_>,
    [x, y]: [usize; 2],
    [w, h]: [usize; 2],
    ids: Blocks<'_>,
) -> bool {
    ids.len() == w * h
        && (0..h).all(|v| {
            (0..w).all(|u| {
                let id = ids[v * w + u];
                block(source, x + u, y + v) == Some(id)
                    && tileset_collision_tokens(source.tileset, id)
                        .is_some_and(|tokens| tokens.iter().all(|token| token == "WALL"))
            })
        })
}
fn add(
    out: &mut Vec<&'static Tile>,
    source: &ResolvedRenderSource<'_>,
    at: [usize; 2],
    size: [usize; 2],
    ids: Blocks<'_>,
    art: &'static LazyLock<Vec<Tile>>,
) {
    if matches(source, at, size, ids) {
        out.extend(art.iter());
    }
}

pub(super) fn tiles(source: &ResolvedRenderSource<'_>) -> Vec<&'static Tile> {
    let attrs = &source.map.attributes;
    let mut out = Vec::new();
    match (
        source.map.map_name.as_str(),
        attrs.tileset_name.as_str(),
        attrs.width,
        attrs.height,
    ) {
        ("MnIceStudio", "mn_ice_studio", 9, 7) => {
            for (x, off, on) in [
                (2, &STUDIO1, &STUDIO1_LIT),
                (4, &STUDIO2, &STUDIO2_LIT),
                (6, &STUDIO3, &STUDIO3_LIT),
            ] {
                // Native studio scripts replace the panel's 0x03 block with
                // 0x02 only after the corresponding authentic operation.
                add(&mut out, source, [x, 2], [1, 1], &[0x03], off);
                add(&mut out, source, [x, 2], [1, 1], &[0x02], on);
            }
            add(&mut out, source, [4, 1], [1, 1], &[0x18], &ORDER);
        }
        ("MnIceTransmitter", "mn_ice_transmitter", 9, 8) => {
            add(&mut out, source, [3, 2], [3, 1], &[0x1b, 0x1a, 0x1b], &TX);
            add(
                &mut out,
                source,
                [3, 2],
                [3, 1],
                &[0x06, 0x05, 0x06],
                &TX_LIT,
            );
            add(&mut out, source, [4, 0], [1, 2], &[0x0e, 0x18], &CARRIER);
            add(
                &mut out,
                source,
                [4, 0],
                [1, 2],
                &[0x23, 0x22],
                &CARRIER_LIT,
            );
        }
        ("MnDuluthManorGallery", "house", 13, 10) => {
            // Exact four-cell family portrait bay and the east ore model.
            // Each existing background-event face is preserved, not moved.
            add(&mut out, source, [5, 0], [2, 2], &[0x0a; 4], &PORTRAIT);
            add(&mut out, source, [9, 3], [2, 1], &[0x0a; 2], &STEAMER);
        }
        ("MnDuluthManorAttic", "house", 13, 10) => {
            add(&mut out, source, [6, 4], [1, 1], &[0x0a], &TOY);
        }
        ("MnBoundaryLanding", "mn_boundary_landing", 44, 36) => {
            add(&mut out, source, [7, 4], [1, 1], &[0x0b], &VALVE);
            add(&mut out, source, [7, 4], [1, 1], &[5], &VALVE_LIT);
        }
        ("MnBoundaryReservoir", "mn_boundary_reservoir", 44, 36) => {
            for (x, y, before, after, off, on) in [
                (16, 17, 0x06, 2, &ECUT, &ECUT_LIT),
                (4, 12, 0x0d, 3, &WSTART, &WSTART_LIT),
                (17, 10, 0x10, 3, &DRAIN, &DRAIN_LIT),
                (37, 20, 0x12, 3, &WINCH, &WINCH_LIT),
            ] {
                add(&mut out, source, [x, y], [1, 1], &[before], off);
                add(&mut out, source, [x, y], [1, 1], &[after], on);
            }
        }
        ("MnBoundaryCrossing", "mn_boundary_crossing", 50, 40) => {
            for (x, y, before, after, off, on) in [
                (12, 19, 0x17, 6, &WEST, &WEST_LIT),
                (36, 18, 0x16, 7, &EAST, &EAST_LIT),
                (20, 4, 0x14, 2, &REEDS, &REEDS_LIT),
                (28, 5, 0x15, 3, &LAKE, &LAKE_LIT),
                (23, 29, 0x18, 9, &FLOAT_W, &FLOAT_W_LIT),
                (25, 29, 0x19, 9, &FLOAT_E, &FLOAT_E_LIT),
            ] {
                add(&mut out, source, [x, y], [1, 1], &[before], off);
                add(&mut out, source, [x, y], [1, 1], &[after], on);
            }
        }
        ("MnBoundaryIntake", "mn_verdigrim_intake", 16, 12) => {
            // The actual stop, outlet and bypass blocks each preserve their
            // specific native completion face. Never paint adjacent water.
            for (x, y, id, off, on) in [
                (8, 5, 0x4d, &DRILL, &DRILL_LIT),
                (10, 9, 0x4e, &OUTLET, &OUTLET_LIT),
                (6, 5, 0x4f, &BYPASS, &BYPASS_LIT),
            ] {
                add(&mut out, source, [x, y], [1, 1], &[id], off);
                for done in [0x44, 0x45] {
                    add(&mut out, source, [x, y], [1, 1], &[done], on);
                }
            }
            add(&mut out, source, [5, 0], [5, 1], &[0x17; 5], &BOARD);
        }
        _ => {}
    }
    out
}

#[cfg(test)]
#[test]
fn cinematic_art_covers_exact_native_machine_footprints() {
    for (art, size) in [
        (&STUDIO1, 16),
        (&STUDIO2_LIT, 16),
        (&ORDER, 16),
        (&TX, 48),
        (&CARRIER_LIT, 32),
        (&PORTRAIT, 64),
        (&STEAMER, 32),
        (&TOY, 16),
        (&DRILL, 16),
        (&OUTLET_LIT, 16),
        (&BYPASS, 16),
        (&BOARD, 80),
        (&ECUT, 16),
        (&WINCH_LIT, 16),
        (&LAKE, 16),
        (&FLOAT_E_LIT, 16),
    ] {
        assert_eq!(art.len(), size);
        assert!(
            art.iter()
                .all(|tile| tile.pixels.iter().all(|pixel| pixel[3] == 255))
        );
    }
    for (a, b) in [
        (&STUDIO1, &STUDIO1_LIT),
        (&TX, &TX_LIT),
        (&DRILL, &DRILL_LIT),
        (&WEST, &WEST_LIT),
        (&DRAIN, &DRAIN_LIT),
    ] {
        assert!(a.iter().zip(b.iter()).any(|(a, b)| a.pixels != b.pixels));
    }
}
