use super::{Collection, Interior};
use anyhow::{Context, Result};

fn role(map: &str) -> Option<&'static str> {
    Some(match map {
        "MnBoundaryWatersSurveyShelter"
        | "MnDetroitLakesRangerCabin"
        | "MnR12RangerHut"
        | "MnR17RangerHut"
        | "MnRainyRiverWarmingHut"
        | "MnTallTaleForestGate"
        | "MnBrainerdRangerStation" => "forest",
        "MnGrandMaraisFieldStation"
        | "MnDetroitLakesCanoeCabin"
        | "MnLeechLakeFisherHouse"
        | "MnR15LakeCabin"
        | "MnNorthShoreSmokehouse" => "shore",
        "MnBoundaryVisitorCenter"
        | "MnItascaGatehouse"
        | "MnR19DetroitGate"
        | "MnGymReviewHall"
        | "MnWinonaFieldStation"
        | "MnBemidjiHeritageHouse" => "civic",
        "MnGrandRapidsSurveyDepot" | "MnR02ToolShed" | "MnFairBarn" => "work",
        "MnBemidjiMart"
        | "MnBrainerdMart"
        | "MnStCloudMart"
        | "MnBrainerdOutfitter"
        | "MnFairDairy"
        | "MnNorthShorePieShop"
        | "MnBoundaryRootBeerCabin" => "shop",
        "MnR06NeedleCabin" | "MnRochesterClerkHouse" | "MnRochesterPatientHouse" => "home",
        _ => return None,
    })
}

// This is an exact native art ownership pass, not a collision or boundary
// classifier. New landmark illustrations and every stair, floor, device and
// doorway are excluded naturally by the original name and palette guards.
pub(super) fn apply(art: &'static Collection, map: &str, room: &mut Interior) -> Result<()> {
    let Some(role) = role(map) else { return Ok(()) };
    for slot in room.cells.iter_mut().flatten() {
        let cell = slot.classic();
        if !matches!(
            cell.name,
            "rangerWall"
                | "rangerLeft"
                | "rangerRight"
                | "rangerSill"
                | "keeperColumn"
                | "rangerWainscotL"
                | "rangerWainscotR"
        ) {
            continue;
        }
        let Some(palette) = ["fieldLodge", "fieldHarbor", "fieldBarn", "rangerStation"]
            .into_iter()
            .find(|p| {
                art.palettes
                    .get(*p)
                    .is_some_and(|v| std::ptr::eq(v, cell.palette))
            })
        else {
            continue;
        };
        slot.set_classic(
            art,
            &format!("fa_{role}_{}", cell.name),
            &format!("fa_{role}_{palette}"),
        )
        .context("native field architecture")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn field_architecture_variants_preserve_all_shared_fixture_roles() -> Result<()> {
        let art = super::super::drawings()?;
        let profiles: std::collections::BTreeMap<String, String> =
            serde_json::from_str(include_str!(
                "../../../../planning/minnesota/revisions/1227-field-architecture/profiles.json"
            ))?;
        assert_eq!(profiles.len(), 31);
        let mut variants = std::collections::HashSet::new();
        for (name, expected) in profiles {
            assert_eq!(role(&name), Some(expected.as_str()));
            for part in [
                "rangerWall",
                "rangerLeft",
                "rangerRight",
                "rangerSill",
                "keeperColumn",
                "rangerWainscotL",
                "rangerWainscotR",
            ] {
                let base = art.cell(part, 17, "fieldLodge").unwrap();
                let untouched = art.cell("spruceExitL", 29, "fieldLodge").unwrap();
                let mut room = Interior {
                    sheet: None,
                    cells: vec![Some(base), Some(untouched), None],
                };
                apply(art, &name, &mut room)?;
                let result = room.cells[0].unwrap();
                assert_eq!(result.name, base.name);
                assert_eq!(result.block, base.block);
                assert!(result.glyphs() == base.glyphs());
                assert!(result.classic().glyphs() != base.glyphs());
                assert_eq!(result.classic().name, format!("fa_{expected}_{part}"));
                assert!(room.cells[1].unwrap().glyphs() == untouched.glyphs());
                assert!(room.cells[2].is_none());
                variants.insert(result.classic().glyphs());
            }
        }
        assert_eq!(variants.len(), 42);
        Ok(())
    }
}
