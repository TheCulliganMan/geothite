use anyhow::{Context, Result};
use serde::Deserialize;
use std::{collections::BTreeMap,sync::LazyLock};
use super::{Collection, Interior};

#[derive(Deserialize)]
struct Fixture {
    at:[usize;2],
    source:String,
    palette:String,
    block:u16,
    finish:String,
    group:String,
}
static CASES: LazyLock<BTreeMap<String,Vec<Fixture>>> = LazyLock::new(||{
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/revisions/1227-union-hall-craft/receipt.json"
    )).expect("native harbor crew furniture")
});
pub(super) fn apply(
    art:&'static Collection,map:&str,bank:&str,width:usize,blocks:&[u16],room:&mut Interior,
)->Result<()>{
    let Some(records)=CASES.get(map) else{return Ok(())};
    let Some(plan)=crate::quality_interiors::plan(map) else{return Ok(())};
    if plan.bank!=bank || usize::from(plan.width)!=width || plan.blocks!=blocks || room.cells.len()!=blocks.len()*4{
        return Ok(())
    }
    let stride=width*2;
    let groups:std::collections::BTreeSet<_>=records.iter().map(|r|r.group.as_str()).collect();
    for group in groups{
        let cases=records.iter().filter(|r|r.group==group);
        if !cases.clone().all(|r|{
            let [x,y]=r.at;
            let Some(c)=room.cells[y*stride+x] else{return false};
            let old=c.classic();
            old.name==r.source && old.block==r.block
                && art.palettes.get(&r.palette).is_some_and(|p|std::ptr::eq(old.palette,p))
        }){continue}
        for r in cases{
            let [x,y]=r.at;
            room.cells[y*stride+x].as_mut().unwrap()
                .set_classic(art,&r.finish,&r.palette).context("harbor union hall furniture")?;
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn duluth_union_hall_meeting_and_crew_archive_keep_original_native_footprints()->Result<()>{
        let art=super::super::drawings()?;
        for (map,count,note) in [
            ("MnDuluthUnionHall1F",24,[16,3]),
            ("MnDuluthUnionHall2F",20,[2,13]),
        ]{
            let plan=crate::quality_interiors::plan(map).unwrap();
            assert_eq!(plan.notes[0].at,note);
            let width=usize::from(plan.width);
            let room=super::super::quality::project(art,map,&plan.bank,width,&plan.blocks,&[])?.unwrap();
            assert_eq!(room.cells.iter().flatten().filter(|c|c.classic().name.starts_with("union_craft_")).count(),count);
            for r in &CASES[map]{
                let [x,y]=r.at;
                let cell=room.cells[y*width*2+x].unwrap();
                assert_eq!(cell.classic().name,r.finish);
                assert_eq!(cell.block,10);
                assert!(cell.classic_only());
            }
            let mut wrong=plan.blocks.clone();wrong[0]^=1;
            assert!(super::super::quality::project(art,map,&plan.bank,width,&wrong,&[])?.is_none());
            // A mixed replacement cannot be installed on just one half.
            let records=&CASES[map];
            let group=&records[0].group;
            let mut altered=Interior{sheet:None,cells:vec![None;plan.blocks.len()*4]};
            for r in records.iter().filter(|r|&r.group==group){
                let [x,y]=r.at;
                altered.cells[y*width*2+x]=Some(art.classic_cell(&r.source,r.block,&r.palette).unwrap());
            }
            let r=&records[0];let [x,y]=r.at;
            altered.cells[y*width*2+x]=Some(art.classic_cell("readingLamp",r.block,&r.palette).unwrap());
            apply(art,map,&plan.bank,width,&plan.blocks,&mut altered)?;
            assert!(altered.cells.iter().flatten().all(|c|!c.classic().name.starts_with("union_craft_")));
        }
        Ok(())
    }
}
