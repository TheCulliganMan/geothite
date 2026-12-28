//! Exact room-specific floorplan finish, including live scripted switch and door
//! states. A different native block always defers to the pack's own art.
use anyhow::{Context, Result, ensure};

use super::super::{Collection, Interior};

pub(super) fn furnish(
    art: &'static Collection,
    map: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
    interior: &mut Option<Interior>,
) -> Result<bool> {
    let Some(plan) = crate::grand_arenas::plans()?.iter().find(|plan| {
        plan.id == map
            && plan.bank == bank
            && usize::from(plan.width) == width
            && plan.blocks.len() == blocks.len()
    }) else {
        return Ok(false);
    };
    let cols = width * 2;
    // Only the exact authored grid or a supported gate/signal callback is valid.
    if blocks
        .iter()
        .zip(&plan.blocks)
        .enumerate()
        .any(|(i, (&live, &authored))| {
            let cell = (i / width * 2) * cols + (i % width * 2);
            live != authored
                && !plan
                    .dynamic
                    .get(&cell)
                    .is_some_and(|rows| rows.contains_key(&live))
        })
    {
        return Ok(false);
    }
    let room = interior.get_or_insert_with(|| Interior {
        sheet: None,
        cells: vec![None; blocks.len() * 4],
    });
    ensure!(
        room.cells.len() == plan.cells.len(),
        "grand arena artwork extent {}",
        plan.id
    );
    for (i, cell) in room.cells.iter_mut().enumerate() {
        let (x, y) = (i % cols, i / cols);
        let block = blocks[y / 2 * width + x / 2];
        let tile = plan
            .dynamic
            .get(&i)
            .and_then(|drawings| drawings.get(&block))
            .unwrap_or(&plan.cells[i]);
        if tile == "native" {
            // Preserve the installed scenic/native drawing and all original
            // animation. This is essential to the lakes and greenhouse beds.
            continue;
        }
        let (tile, palette) = tile
            .split_once('|')
            .unwrap_or((tile.as_str(), plan.theme.as_str()));
        if let Some(base) = cell {
            base.set_classic(art, tile, palette)
                .with_context(|| format!("grand arena finish {} {x},{y}", plan.id))?;
        } else {
            *cell = Some(
                art.classic_cell(tile, block, palette)
                    .with_context(|| format!("grand arena tile {} {x},{y}", plan.id))?,
            );
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn champion_recessed_sconces_own_only_exact_blocked_wall_and_preserve_axis() -> Result<()> {
        const MAP: &str = "MnLeagueChampion";
        let plans = crate::grand_arenas::plans()?;
        let plan = plans.iter().find(|p| p.id == MAP).context("Champion plan")?;
        assert_eq!((plan.width,plan.height,plan.axis),(13,12,Some(12)));
        let mut wanted = std::collections::BTreeSet::new();
        for y in [4,10,16] {
            for x in [1,22] {
                for yy in y..y+2 {
                    for xx in x..x+3 {
                        assert_eq!(plan.blocks[yy/2*13+xx/2],0,"sconce is an actual blocked wall cell");
                        wanted.insert(yy*26+xx);
                    }
                }
            }
        }
        let mut exact = std::collections::BTreeSet::new();
        for (i,name) in plan.cells.iter().enumerate() {
            if name.starts_with("arenaChampionSconce") { exact.insert(i); }
        }
        assert_eq!(exact,wanted,"only the six existing wall alcoves may be refinished");
        assert_eq!(wanted.len(),36);
        // Every original axial walk square stays FLOOR; the original six
        // freestanding pillar blocks likewise remain open floor.
        for y in 4..22 {
            for x in [12,13] {assert_eq!(plan.blocks[y/2*13+x/2],0x10);}
        }
        for y in [2,5,8] {for x in [3,9] {assert_eq!(plan.blocks[y*13+x],0x10);}}
        let hall=plans.iter().find(|p|p.id=="MnLeagueHallOfFame").context("preferred restored Hall")?;
        assert!(!hall.cells.iter().any(|name| name.starts_with("arenaChampionSconce")));
        let art=crate::timber_interiors::drawings()?;
        let mut interior=None;
        assert!(furnish(art,MAP,&plan.bank,13,&plan.blocks,&mut interior)?);
        let interior=interior.unwrap();
        for i in &wanted {assert_eq!(interior.cells[*i].as_ref().unwrap().name,plan.cells[*i].as_str());}
        // Existing live north-gate override has the same exact artwork path;
        // the new sconces cannot replace any dynamic gate cell.
        let mut open=plan.blocks.clone();open[6]=0x0b;
        let mut live=None;
        assert!(furnish(art,MAP,&plan.bank,13,&open,&mut live)?);
        let live=live.unwrap();
        assert_eq!(live.cells[12].as_ref().unwrap().name,plan.dynamic[&12][&0x0b].as_str());
        for i in wanted {assert_eq!(live.cells[i].as_ref().unwrap().name,plan.cells[i].as_str());}
        Ok(())
    }
}
