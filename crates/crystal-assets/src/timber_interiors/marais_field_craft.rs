use anyhow::{Context, Result};
use serde::Deserialize;
use std::sync::LazyLock;
use super::{Collection, Interior};

const MAP:&str="MnGrandMaraisFieldStation";
#[derive(Deserialize)]
struct Fixture{
    at:[usize;2],
    source:String,
    palette:String,
    block:u16,
    finish:String,
}
static FIXTURES:LazyLock<Vec<Fixture>>=LazyLock::new(||{
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/revisions/1227-marais-field-craft/receipt.json"
    )).expect("native Marais field equipment")
});
pub(super) fn apply(
    art:&'static Collection,map:&str,bank:&str,width:usize,blocks:&[u16],room:&mut Interior,
)->Result<()>{
    if map!=MAP || width!=9 || room.cells.len()!=18*8{return Ok(())}
    let Some(plan)=crate::service_interiors::plan(MAP) else{return Ok(())};
    if plan.bank!=bank || plan.blocks!=blocks{return Ok(())}
    for group in FIXTURES.chunks_exact(4){
        if !group.iter().all(|r|{
            let [x,y]=r.at;
            let Some(c)=room.cells[y*18+x] else{return false};
            let old=c.classic();
            old.name==r.source && old.block==r.block
                && art.palettes.get(&r.palette).is_some_and(|p|std::ptr::eq(old.palette,p))
        }){continue}
        for r in group{
            let [x,y]=r.at;
            room.cells[y*18+x].as_mut().unwrap()
                .set_classic(art,&r.finish,&r.palette).context("Grand Marais shore field equipment")?;
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn marais_field_equipment_keeps_original_native_station_footprints()->Result<()>{
        let art=super::super::drawings()?;
        let plan=crate::service_interiors::plan(MAP).unwrap();
        assert_eq!((plan.width,plan.height),(9,4));
        let room=super::super::service::project(art,MAP,&plan.bank,9,&plan.blocks,&[])?.unwrap();
        assert_eq!(room.cells.iter().flatten().filter(|c|c.classic().name.starts_with("marais_field_craft_")).count(),20);
        for r in FIXTURES.iter(){
            let [x,y]=r.at;
            let c=room.cells[y*18+x].unwrap();
            assert_eq!(c.classic().name,r.finish);
            assert_eq!(c.block,r.block);
        }
        let mut wrong=plan.blocks.clone();wrong[0]^=1;
        assert!(super::super::service::project(art,MAP,&plan.bank,9,&wrong,&[])?.is_none());
        let mut altered=Interior{sheet:None,cells:vec![None;18*8]};
        for r in &FIXTURES[..4]{
            let [x,y]=r.at;
            altered.cells[y*18+x]=Some(art.classic_cell(&r.source,r.block,&r.palette).unwrap());
        }
        let r=&FIXTURES[0];let [x,y]=r.at;
        altered.cells[y*18+x]=Some(art.classic_cell("displayrock",r.block,&r.palette).unwrap());
        apply(art,MAP,&plan.bank,9,&plan.blocks,&mut altered)?;
        assert!(altered.cells.iter().flatten().all(|c|!c.classic().name.starts_with("marais_field_craft_")));
        Ok(())
    }
}
