//! Keep the same floor contract from tree placement through surface shading.
//! A complete tree can use a different drawing family from its native soil.

use super::{CellShape, GridGeometry, GroundMaterial, SolidKind, TreePlacement};
use super::{VisualTile, VisualTileSource, ground_material, shape_for_source};
use crate::mesh::minnesota_route_art::formal_lawn_source;

pub(super) fn imported(map: &str) -> bool {
    matches!(map, "MnR02C00R00" | "MnR04C00R00" | "MnR15C00R00")
}

fn native_lawn(map: &str, sample: &VisualTileSource) -> bool {
    match (map, sample.tileset_id.as_ref()) {
        ("MnR04C00R00", "park" | "mn_river_park") => formal_lawn_source(sample),
        ("MnR02C00R00", "kanto" | "mn_prairie_kanto")
        | ("MnR15C00R00", "kanto" | "mn_shiner_narrows") => {
            ground_material(sample) == Some(GroundMaterial::Lawn)
        }
        _ => false,
    }
}

pub(super) fn sample(
    map: &str,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grid: &GridGeometry,
    plot: TreePlacement,
) -> Option<usize> {
    let mut sites = cells.iter().zip(shapes).enumerate().filter(|(_, (tile, shape))| {
        !tile.priority
            && matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
            && native_lawn(map, &tile.source)
    });
    // Both park pigments finish as one continuous lawn. Preserve the
    // first valid sample without walking the entire park for every pine.
    if map == "MnR04C00R00" {
        return sites.next().map(|(i, _)| i);
    }
    sites
        .min_by_key(|(i, _)| {
            (i / grid.width).abs_diff(plot.row) + (i % grid.width).abs_diff(plot.column)
        })
        .map(|(i, _)| i)
}

pub(super) fn under_canopy(
    map: &str,
    owner: Option<&str>,
    plot: &VisualTileSource,
    sample: &VisualTileSource,
) -> bool {
    if plot.tileset_id.as_ref() != "johto" {
        return false;
    }
    match (owner, plot.metatile_id) {
        (Some("johto/tree" | "winter/pine"), 5) => native_lawn(map, sample),
        (Some("northstar/mixed-forest-stand"), 0xe6..=0xf3) => {
            // The stand builder selects a level lawn from its own map.
            // Both the city and the rural sheets use the same turf glyph.
            native_lawn(map, sample)
                || (sample.tileset_id.as_ref() == "johto_modern"
                    && sample.tile_index == 5
                    && crate::minnesota::outdoors(map))
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::{bank_lawn, under_canopy};
    use crate::mesh::tests::source_with_tile;

    #[test]
    fn both_park_pigments_require_a_claimed_crown() {
        let tree = source_with_tile(5, 0, 0, 0x1e);
        for (block, glyph) in [(4, 1), (2, 2)] {
            let mut turf = source_with_tile(block, 0, 0, glyph);
            turf.tileset_id = "park".into();
            for owner in ["johto/tree", "winter/pine", "northstar/mixed-forest-stand"] {
                let mut plot = tree.clone();
                if owner == "northstar/mixed-forest-stand" {
                    plot.metatile_id = 0xe6;
                }
                assert!(under_canopy("MnR04C00R00", Some(owner), &plot, &turf));
                assert!(!under_canopy("MnR02C00R00", Some(owner), &plot, &turf));
                assert!(!under_canopy("MnR04C00R00", None, &plot, &turf));
            }
        }
    }

    #[test]
    fn a_ledge_can_lend_lawn_to_a_tree_without_repainting_the_ledge() {
        let plot = source_with_tile(5, 0, 0, 0x1e);
        let mut bank = source_with_tile(0x57, 0, 0, 5);
        assert!(bank_lawn(Some("johto/tree"), &plot, &bank));
        assert!(!bank_lawn(None, &bank, &bank));
        bank.tileset_id = "johto_modern".into();
        assert!(!bank_lawn(Some("johto/tree"), &plot, &bank));
    }
}

// A grove at grade can borrow the lawn painted on a ledge. The donor's
// own material is rock at that elevation. Apply only its turf pigment to
// the claimed level footprint, leaving the actual ledge intact.
pub(super) fn bank_lawn(
    owner: Option<&str>,
    plot: &VisualTileSource,
    sample: &VisualTileSource,
) -> bool {
    matches!(owner, Some("johto/tree" | "winter/pine" | "world-exterior/kanto_canopy"
        | "world-exterior/cut_tree" | "johto/flowers" | "johto/tall_grass"))
        && plot.tileset_id == sample.tileset_id
        && matches!(
            (sample.tileset_id.as_ref(), sample.tile_index),
            ("johto" | "johto_modern", 5) | ("kanto", 0x2c)
        )
        && matches!(shape_for_source(sample), CellShape::RaisedTop { solid: SolidKind::Bank, .. })
}
