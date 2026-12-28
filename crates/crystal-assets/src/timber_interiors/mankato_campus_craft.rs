use anyhow::{Context, Result};
use serde::Deserialize;
use std::sync::LazyLock;
use super::{Collection, Interior};

const MAP:&str="MnMankatoCampusHall";
const GROUPS:[&str;6]=["strata","fossil","riverChart","sampleFiles","bench","classLab"];
#[derive(Deserialize)]
struct Exhibit{
    at:[usize;2],
    source:String,
    palette:String,
    block:u16,
    finish:String,
    group:String,
}
static CASES: LazyLock<Vec<Exhibit>> = LazyLock::new(||{
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/revisions/1227-mankato-campus-craft/receipt.json"
    )).expect("native geology classroom art")
});
pub(super) fn apply(
    art:&'static Collection,map:&str,bank:&str,width:usize,blocks:&[u16],room:&mut Interior,
)->Result<()>{
    if map!=MAP || width!=12 || room.cells.len()!=24*12 {return Ok(())}
    let Some(plan)=crate::quality_interiors::plan(MAP) else{return Ok(())};
    if plan.bank!=bank || plan.blocks!=blocks{return Ok(())}
    for group in GROUPS{
        let drawings=CASES.iter().filter(|r|r.group==group);
        if !drawings.clone().all(|r|{
            let [x,y]=r.at;
            let Some(cell)=room.cells[y*24+x] else{return false};
            let old=cell.classic();
            old.name==r.source && old.block==r.block
                && art.palettes.get(&r.palette).is_some_and(|p|std::ptr::eq(old.palette,p))
        }){continue}
        for r in drawings{
            let [x,y]=r.at;
            room.cells[y*24+x].as_mut().unwrap().set_classic(art,&r.finish,&r.palette)
                .context("geology classroom exhibit art")?;
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn mankato_geology_classroom_keeps_native_exhibits_and_lecture_footprint()->Result<()>{
        let art=super::super::drawings()?;
        let plan=crate::quality_interiors::plan(MAP).unwrap();
        assert_eq!((plan.width,plan.height),(12,6));
        assert_eq!(plan.notes[0].at,[16,3]);
        let room=super::super::quality::project(art,MAP,&plan.bank,12,&plan.blocks,&[])?.unwrap();
        assert_eq!(room.cells.iter().flatten().filter(|c|c.classic().name.starts_with("mankato_craft_")).count(),28);
        for r in CASES.iter(){
            let [x,y]=r.at;
            let c=room.cells[y*24+x].unwrap();
            assert_eq!(c.classic().name,r.finish);
            assert_eq!(c.block,r.block);
        }
        let mut wrong=plan.blocks.clone();wrong[0]^=1;
        assert!(super::super::quality::project(art,MAP,&plan.bank,12,&wrong,&[])?.is_none());
        let mut altered=Interior{sheet:None,cells:vec![None;24*12]};
        for r in &CASES[..4]{
            let [x,y]=r.at;
            altered.cells[y*24+x]=Some(art.classic_cell(&r.source,r.block,&r.palette).unwrap());
        }
        let r=&CASES[0];let [x,y]=r.at;
        altered.cells[y*24+x]=Some(art.classic_cell("displayrock",r.block,&r.palette).unwrap());
        apply(art,MAP,&plan.bank,12,&plan.blocks,&mut altered)?;
        assert!(altered.cells.iter().flatten().all(|c|!c.classic().name.starts_with("mankato_craft_")));
        Ok(())
    }
}
