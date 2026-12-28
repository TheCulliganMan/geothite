use anyhow::{Context, Result};
use serde::Deserialize;
use std::sync::LazyLock;
use super::{Collection, Interior};

const MAP: &str = "MnMinneapolisFoundryMuseum";
#[derive(Deserialize)]
struct Exhibit {
    at: [usize; 2],
    source: String,
    palette: String,
    block: u16,
    finish: String,
}
static EXHIBITS: LazyLock<Vec<Exhibit>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/revisions/1227-foundry-museum/receipt.json"
    )).expect("original foundry museum exhibits")
});

pub(super) fn apply(
    art: &'static Collection, map: &str, bank: &str,
    width: usize, blocks: &[u16], room: &mut Interior,
) -> Result<()> {
    if map != MAP || width != 18 || room.cells.len() != 36 * 24 {
        return Ok(());
    }
    let Some(plan) = art.minneapolis.get(MAP) else { return Ok(()) };
    if !plan.fits(bank, width, blocks) {
        return Ok(());
    }
    // An entire existing 2x2 artifact case must match its original drawings,
    // source palette, and metatile owner. Never repaint another geometry or
    // replace only part of a model.
    for case in EXHIBITS.chunks_exact(4) {
        let match_owner = |r: &Exhibit| {
            let [x,y]=r.at;
            let Some(cell) = room.cells[y*36+x] else { return false };
            let old=cell.classic();
            old.name == r.source && old.block == r.block
                && art.palettes.get(&r.palette).is_some_and(|p| std::ptr::eq(old.palette,p))
        };
        if !case.iter().all(match_owner) { continue }
        for r in case {
            let [x,y]=r.at;
            room.cells[y*36+x].as_mut().unwrap().set_classic(art,&r.finish,&r.palette)
                .context("foundry craft drawing")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn foundry_exhibit_art_preserves_exact_native_museum_case_owners() -> Result<()> {
        let art = super::super::drawings()?;
        let original: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../planning/minnesota/revisions/rooms-v01/minneapolis.json"
        ))?;
        let blocks: Vec<u16> = original[MAP]["blocks"].as_array().unwrap().iter()
            .flat_map(|row| row.as_array().unwrap().iter())
            .map(|id| id.as_u64().unwrap() as u16).collect();
        let plan = art.minneapolis.get(MAP).unwrap();
        assert!(plan.fits("facility", 18, &blocks));
        let mut room = plan.project(art, MAP, None).unwrap();
        let old = room.cells.clone();
        apply(art, MAP, "facility", 18, &blocks, &mut room)?;
        assert_eq!(EXHIBITS.len(),40);
        let mut count=0;
        for (before,after) in old.iter().zip(&room.cells) {
            match (*before,*after) {
                (Some(a),Some(b)) => {
                    assert_eq!(a.block,b.block);
                    assert_eq!(a.name,b.name);
                    assert!(a.glyphs()==b.glyphs());
                    if b.has_finish(){count+=1;assert!(b.classic().name.starts_with("foundry_craft_"));}
                }
                (None,None) => {}
                _ => panic!("foundry geometry changed"),
            }
        }
        assert_eq!(count,40);
        let mut changed = Interior { sheet: None, cells: old };
        let r=&EXHIBITS[1];
        let [x,y]=r.at;
        changed.cells[y*36+x]=Some(art.cell("displaygear",2,&r.palette).unwrap());
        apply(art, MAP, "facility", 18, &blocks, &mut changed)?;
        assert_eq!(changed.cells.iter().flatten().filter(|c| c.has_finish()).count(),36);
        Ok(())
    }
}
