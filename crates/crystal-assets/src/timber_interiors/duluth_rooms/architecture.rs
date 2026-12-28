use super::{Cell, Collection};
use anyhow::{Context, Result};

fn role(name: &str) -> Option<&'static str> {
    Some(match name {
        "BoatBuilder" | "OreWarehouse1F" | "OreWarehouse2F" | "TrainingAnnex"
        | "MaritimeCoop3F" | "QuarryPractice" => "industrial",
        "DockSupplies" | "HillSupplies" | "LakeOutfitter" | "PointOutfitter" | "ToolExchange"
        | "MaritimeCoop1F" | "MaritimeCoop2F" => "retail",
        "HistoryHouse" | "ReadingHall1F" | "ReadingHall2F" | "UnionHall1F" | "UnionHall2F"
        | "WeatherStudy1F" | "WeatherStudy2F" | "HillRanger" | "BoatClub1F" | "BoatClub2F" => {
            "civic"
        }
        "FisherCottage" | "ForemanHome" | "HillGardenHouse" | "LakesideHome"
        | "PointGardenHome" | "PotteryHouse" | "SandHouse" | "SlipHouse" | "TerraceHome" => {
            "domestic"
        }
        "BeachShelter" | "CommunityKitchen" | "HillsideHostel1F" | "HillsideHostel2F"
        | "LookoutLodge1F" | "LookoutLodge2F" | "SailorClub1F" | "SailorClub2F" => "hospitality",
        _ => return None,
    })
}

// The frame must already have been authored by Duluth's original exact
// shell/frame routines. This is not a room-edge heuristic. Door mats, stair
// landings, windows, the unpainted bank, and every other fixture are untouched.
pub(super) fn finish(
    art: &'static Collection,
    name: &str,
    cells: &mut [Option<Cell>],
) -> Result<()> {
    let Some(role) = role(name) else {
        return Ok(());
    };
    let original = art
        .palettes
        .get("duluthPort")
        .context("native Duluth palette")?;
    for cell in cells.iter_mut().flatten() {
        let classic = cell.classic();
        if !std::ptr::eq(classic.palette, original) {
            continue;
        }
        let part = match classic.name {
            "dlCrown" => "Crown",
            "dlFront" => "Front",
            "dlFoot" => "Foot",
            "dlPostL" => "PostL",
            "dlPostR" => "PostR",
            _ => continue,
        };
        cell.set_classic(art, &format!("df_{role}_{part}"), &format!("df_{role}"))
            .context("Duluth architecture owner")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duluth_architecture_keeps_original_frame_ownership_and_every_threshold() -> Result<()> {
        let art = super::super::super::drawings()?;
        let profiles: std::collections::BTreeMap<String, String> =
            serde_json::from_str(include_str!(
                "../../../../../planning/minnesota/revisions/1227-duluth-architecture/profiles.json"
            ))?;
        assert_eq!(profiles.len(), 40);
        let mut variants = std::collections::HashSet::new();
        for (map, wanted) in profiles {
            let name = map.strip_prefix("MnDuluth").unwrap();
            assert_eq!(role(name), Some(wanted.as_str()));
            for part in ["Crown", "Front", "Foot", "PostL", "PostR"] {
                let base = format!("dl{part}");
                let original = art.cell(&base, 17, "duluthPort").unwrap();
                let only = art.classic_cell(&base, 17, "duluthPort").unwrap();
                let threshold = art.cell("indigoExitL", 19, "timberHarbor").unwrap();
                let mut cells = [Some(original), Some(only), Some(threshold), None];
                finish(art, name, &mut cells)?;
                let finished = cells[0].unwrap();
                assert_eq!(finished.name, original.name);
                assert_eq!(finished.block, original.block);
                assert!(finished.glyphs() == original.glyphs());
                assert!(finished.classic().glyphs() != original.glyphs());
                assert_eq!(finished.classic().name, format!("df_{wanted}_{part}"));
                assert_eq!(cells[1].unwrap().classic().name, finished.classic().name);
                assert!(cells[1].unwrap().classic_only());
                assert!(cells[2].unwrap().glyphs() == threshold.glyphs());
                assert_eq!(cells[2].unwrap().name, threshold.name);
                assert!(cells[3].is_none());
                variants.insert(finished.classic().glyphs());
            }
        }
        assert_eq!(variants.len(), 25);
        let original = art.cell("dlFront", 17, "duluthPort").unwrap();
        let mut untouched = [Some(original)];
        finish(art, "HarborWorkshop", &mut untouched)?;
        assert!(untouched[0].unwrap().classic().glyphs() == original.glyphs());
        Ok(())
    }
}
