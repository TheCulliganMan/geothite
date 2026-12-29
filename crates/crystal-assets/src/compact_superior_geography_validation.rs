//! Reject retired northern geometry without freezing unrelated map content.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use anyhow::{Context, Result, bail, ensure};

use crate::CompiledGamePack;

// The current installed Cedar lodge extends the original compact approach
// east by a source-qualified five-column strip. Keep the native coast bank
// requirement everywhere else; its extension has its own reviewed bank.
// The complete extension geometry/warps/ports/strip is checked separately
// by validate_cedar_extension, never inferred from dimensions alone.
fn compact_dimensions_and_bank(
    name: &str,
    actual: [u16; 2],
    expected: [u16; 2],
    tileset: &str,
) -> Result<Option<&'static str>> {
    let cedar_extension = name == "MnMaraisCedarApproach" && actual == [25, 12];
    ensure!(
        actual == expected || cedar_extension,
        "retired northern footprint: {name}"
    );
    let bank = if cedar_extension {
        Some("mn_mothlight_exterior")
    } else if name.starts_with("MnR11C") || name == "MnMaraisCedarApproach" {
        Some("mn_north_shore")
    } else {
        None
    };
    if let Some(bank) = bank {
        ensure!(
            tileset == bank,
            "North Shore and its Cedar approach must retain their reviewed warm native tileset: {name}"
        );
    }
    Ok(bank)
}

/// Requires the reviewed compact, warm North Shore and inland Gunflint layout.
///
/// Checks the exact R11/R12 chunk footprints, Grand Marais/Cedar dimensions,
/// their critical reciprocal connections and the warm coast's non-ICE terrain.
/// All connected Minnesota outdoor footprints must have consistent placements and no
/// overlaps. Legitimate grass, trainer, fishing, interior and cave revisions
/// remain possible; this does not freeze their cells or claim visual acceptance.
/// Intended as a pre/postcondition for current Minnesota publishers. It does
/// not mutate the pack or migrate retired geometry.
///
/// # Errors
/// Rejects missing/extra retired chunks, changed canonical dimensions or seams,
/// a winter/ICE coast, missing terrain definitions, inconsistent placement
/// cycles, unsupported connection directions or overlapping outdoor maps.
pub fn validate_compact_superior_geography(pack: &CompiledGamePack) -> Result<()> {
    ensure!(
        !pack.data.maps.contains_key("MnMaraisInlandNeck"),
        "retired Grand Marais inland neck cannot be current geography"
    );
    let coast = [
        ("MnR11C00R00", [32, 24]),
        ("MnR11C00R01", [32, 24]),
        ("MnR11C00R02", [32, 24]),
        ("MnR11C00R03", [32, 24]),
        ("MnR11C01R00", [4, 24]),
        ("MnR11C01R01", [24, 24]),
        ("MnR11C01R02", [24, 24]),
        ("MnR11C01R03", [24, 24]),
    ];
    let inland = [("MnR12C00R00", [32, 24]), ("MnR12C00R01", [32, 8])];
    for (prefix, expected) in [("MnR11C", coast.as_slice()), ("MnR12C", inland.as_slice())] {
        let actual = pack
            .data
            .maps
            .keys()
            .filter_map(|name| {
                let suffix = name.strip_prefix(prefix)?.as_bytes();
                (suffix.len() == 5
                    && suffix[2] == b'R'
                    && [0, 1, 3, 4].iter().all(|&i| suffix[i].is_ascii_digit()))
                .then_some(name.as_str())
            })
            .collect::<BTreeSet<_>>();
        ensure!(
            actual == expected.iter().map(|(name, _)| *name).collect(),
            "retired or missing compact {prefix} chunks"
        );
    }
    // Reuse the exact current publication contract: 25x12 Cedar geometry
    // is accepted only with its native lodge warps, east water/buoy strip
    // and reciprocal ports. Historical 20x12 remains the distinct old bank.
    crate::minnesota_geometry_publication::validate_cedar_extension(pack)?;
    for (name, size) in coast.into_iter().chain(inland).chain([
        ("MnGrandMarais", [20, 19]),
        ("MnMaraisCedarApproach", [20, 12]),
    ]) {
        let map = pack
            .data
            .maps
            .get(name)
            .context("canonical northern map missing")?;
        if let Some(bank) = compact_dimensions_and_bank(
            name,
            [map.attributes.width, map.attributes.height],
            size,
            &map.attributes.tileset_name,
        )? {
            // This is the actual selected native bank, including the precise
            // Mothlight extension. Every used, border, script-change block
            // still undergoes the unchanged no-ICE collision check.
            let definition = pack
                .data
                .tilesets
                .get(bank)
                .context("warm coast tileset")?;
            for block in map
                .blocks
                .iter()
                .copied()
                .chain(std::iter::once(u16::from(map.attributes.border_block)))
                .chain(map.script_block_changes.iter().map(|row| row.block_id))
            {
                let permissions = definition
                    .collision
                    .get(&format!("{block:02x}"))
                    .context("coast collision block")?;
                ensure!(
                    permissions.iter().all(|kind| kind != "ICE"),
                    "North Shore cannot contain ICE: {name}"
                );
            }
        }
    }
    for (from, direction, to, offset) in [
        ("MnR11C00R00", "east", "MnR11C01R00", 0),
        ("MnR11C01R00", "west", "MnR11C00R00", 0),
        ("MnR11C01R00", "east", "MnGrandMarais", 0),
        ("MnGrandMarais", "west", "MnR11C01R00", 0),
        ("MnGrandMarais", "north", "MnMaraisCedarApproach", -4),
        ("MnMaraisCedarApproach", "south", "MnGrandMarais", 4),
        ("MnMaraisCedarApproach", "west", "MnR12C00R01", 4),
        ("MnR12C00R01", "east", "MnMaraisCedarApproach", -4),
        ("MnR12C00R00", "south", "MnR12C00R01", 0),
        ("MnR12C00R01", "north", "MnR12C00R00", 0),
    ] {
        let edges = &pack.data.maps[from].attributes.connections;
        ensure!(
            edges
                .iter()
                .filter(|edge| edge.direction == direction)
                .count()
                == 1
                && edges.iter().any(|edge| edge.direction == direction
                    && edge.target_map == to
                    && edge.offset == offset),
            "canonical northern connection differs: {from} {direction}"
        );
    }
    validate_outdoor_placements(pack)
}

pub(crate) fn validate_outdoor_placements(pack: &CompiledGamePack) -> Result<()> {
    let maps = pack
        .data
        .maps
        .iter()
        .filter(|(name, map)| {
            name.starts_with("Mn")
                && matches!(
                    map.attributes.environment.as_deref(),
                    Some("TOWN" | "ROUTE" | "OUTDOOR")
                )
        })
        .map(|(name, map)| (name.as_str(), map))
        .collect::<BTreeMap<_, _>>();
    let mut positions = BTreeMap::new();
    for &root in maps.keys() {
        if positions.contains_key(root) {
            continue;
        }
        positions.insert(root, (0_i64, 0_i64));
        let mut todo = VecDeque::from([root]);
        let mut component = Vec::new();
        while let Some(name) = todo.pop_front() {
            component.push(name);
            let (x, y) = positions[name];
            let a = &maps[name].attributes;
            for edge in &a.connections {
                let target_name = edge.target_map.as_str();
                let Some(target) = maps.get(target_name) else {
                    continue;
                };
                let b = &target.attributes;
                let offset = i64::from(edge.offset);
                let at = match edge.direction.as_str() {
                    "north" => (x + offset, y - i64::from(b.height)),
                    "south" => (x + offset, y + i64::from(a.height)),
                    "west" => (x - i64::from(b.width), y + offset),
                    "east" => (x + i64::from(a.width), y + offset),
                    _ => bail!("unsupported exterior connection direction"),
                };
                if let Some(previous) = positions.get(target_name) {
                    ensure!(
                        *previous == at,
                        "inconsistent outdoor placement: {name}/{target_name}"
                    );
                } else {
                    positions.insert(target_name, at);
                    todo.push_back(target_name);
                }
            }
        }
        for (index, &name) in component.iter().enumerate() {
            let (x, y) = positions[name];
            let a = &maps[name].attributes;
            for &other in &component[index + 1..] {
                let (tx, ty) = positions[other];
                let b = &maps[other].attributes;
                ensure!(
                    x + i64::from(a.width) <= tx
                        || tx + i64::from(b.width) <= x
                        || y + i64::from(a.height) <= ty
                        || ty + i64::from(b.height) <= y,
                    "outdoor footprints overlap: {name}/{other}"
                );
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_cedar_bank_classifier_accepts_only_old_warm_or_current_reviewed_extension() -> Result<()> {
        let cedar = "MnMaraisCedarApproach";
        assert_eq!(
            compact_dimensions_and_bank(cedar, [20, 12], [20, 12], "mn_north_shore")?,
            Some("mn_north_shore")
        );
        assert_eq!(
            compact_dimensions_and_bank(cedar, [25, 12], [20, 12], "mn_mothlight_exterior")?,
            Some("mn_mothlight_exterior")
        );
        for (size, bank) in [
            ([20, 12], "mn_mothlight_exterior"),
            ([25, 12], "mn_north_shore"),
            ([25, 12], "mn_icefields"),
            ([25, 13], "mn_mothlight_exterior"),
            ([26, 12], "mn_mothlight_exterior"),
        ] {
            assert!(compact_dimensions_and_bank(cedar, size, [20, 12], bank).is_err());
        }
        assert!(compact_dimensions_and_bank(
            "MnR11C00R00", [25, 12], [32, 24], "mn_mothlight_exterior"
        ).is_err());
        assert!(compact_dimensions_and_bank(
            "MnR11C00R00", [32, 24], [32, 24], "mn_mothlight_exterior"
        ).is_err());
        assert_eq!(
            compact_dimensions_and_bank("MnR12C00R00", [32, 24], [32, 24], "mn_icefields")?,
            None,
            "inland winter bank remains independent of coastal warmth"
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires reviewed raw2801 pack in CRYSTAL_INSTALLED_STORY_RAW_PARENT"]
    fn compact_cedar_current_installed_extension_rejects_wrong_strip_bank_port_or_ice() -> Result<()> {
        const CEDAR: &str = "MnMaraisCedarApproach";
        const BANK: &str = "mn_mothlight_exterior";
        let path = std::env::var_os("CRYSTAL_INSTALLED_STORY_RAW_PARENT")
            .context("explicit installed raw parent")?;
        let mut current = crate::read_verified_compiled_game_pack(std::path::PathBuf::from(path))?;
        let original = current.data.maps[CEDAR].clone();
        assert_eq!((original.attributes.width, original.attributes.height), (25, 12));
        assert_eq!(original.attributes.tileset_name, BANK);
        assert_eq!(original.events.warps.len(), 12);
        // The real installed geometry, not a mocked 25x12 rectangle.
        crate::minnesota_geometry_publication::validate_cedar_extension(&current)?;
        validate_compact_superior_geography(&current)?;

        let mut wrong = original.clone();
        wrong.blocks[20] = 0x35;
        current.data.maps.insert(CEDAR.into(), wrong);
        assert!(validate_compact_superior_geography(&current).is_err(), "unreviewed extension strip");

        let mut wrong = original.clone();
        wrong.attributes.tileset_name = "mn_north_shore".into();
        current.data.maps.insert(CEDAR.into(), wrong);
        assert!(validate_compact_superior_geography(&current).is_err(), "wrong bank");

        let mut wrong = original.clone();
        wrong.attributes.width = 26;
        current.data.maps.insert(CEDAR.into(), wrong);
        assert!(validate_compact_superior_geography(&current).is_err(), "unreviewed width");

        let mut wrong = original.clone();
        wrong.attributes.connections[0].offset += 1;
        current.data.maps.insert(CEDAR.into(), wrong);
        assert!(validate_compact_superior_geography(&current).is_err(), "changed connecting port");

        let mut wrong = original.clone();
        wrong.events.warps.pop();
        current.data.maps.insert(CEDAR.into(), wrong);
        assert!(validate_compact_superior_geography(&current).is_err(), "missing lodge warp");

        current.data.maps.insert(CEDAR.into(), original.clone());
        let used = format!("{:02x}", original.blocks[0]);
        let collision = current.data.tilesets.get_mut(BANK)
            .context("installed Cedar bank")?.collision.get_mut(&used)
            .context("installed used Cedar collision")?;
        let previous = collision[0].clone();
        collision[0] = "ICE".into();
        assert!(validate_compact_superior_geography(&current).is_err(), "actual selected bank ICE");
        current.data.tilesets.get_mut(BANK).unwrap().collision.get_mut(&used).unwrap()[0] = previous;
        validate_compact_superior_geography(&current)?;

        // An unchanged valid Cedar does not relax other outdoor placements.
        let edge = current.data.maps.get_mut("MnR11C01R00").unwrap()
            .attributes.connections.iter_mut().find(|e| e.direction == "east").unwrap();
        edge.offset += 1;
        assert!(validate_compact_superior_geography(&current).is_err(), "other coast placement");
        Ok(())
    }
}
