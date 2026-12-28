use anyhow::{Context, Result};
use serde::Deserialize;
use std::sync::LazyLock;
use super::{Collection, Interior};

const MAP: &str = "MnStCloudStoneWorks";
#[derive(Deserialize)]
struct Fixture {
    at: [usize;2],
    source: String,
    palette: String,
    block: u16,
    finish: String,
}
static FIXTURES: LazyLock<Vec<Fixture>> = LazyLock::new(||{
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/revisions/1227-stoneworks-craft/receipt.json"
    )).expect("original stone works fixtures")
});
pub(super) fn apply(
    art:&'static Collection,map:&str,bank:&str,width:usize,blocks:&[u16],room:&mut Interior,
)->Result<()>{
    if map!=MAP || width!=10 || room.cells.len()!=200 {return Ok(())}
    let Some(plan)=crate::service_interiors::plan(MAP) else{return Ok(())};
    if plan.bank != bank || plan.blocks != blocks {return Ok(())}
    for pair in FIXTURES.chunks_exact(4){
        if !pair.iter().all(|r|{
            let [x,y]=r.at;
            let Some(cell)=room.cells[y*20+x] else{return false};
            let old=cell.classic();
            old.name==r.source && old.block==r.block &&
                art.palettes.get(&r.palette).is_some_and(|p|std::ptr::eq(old.palette,p))
        }){continue}
        for r in pair{
            let [x,y]=r.at;
            room.cells[y*20+x].as_mut().unwrap().set_classic(art,&r.finish,&r.palette)
                .context("stone works original craft")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn stoneworks_gray_rose_granite_and_cutting_fixtures_keep_native_footprint()->Result<()>{
        let art=super::super::drawings()?;
        let plan=crate::service_interiors::plan(MAP).unwrap();
        assert_eq!((plan.width,plan.height),(10,5));
        let room=super::super::service::project(art,MAP,&plan.bank,10,&plan.blocks,&[])?.unwrap();
        let changed:Vec<_>=room.cells.iter().flatten().filter(|c|c.classic().name.starts_with("stoneworks_")).collect();
        assert_eq!(changed.len(),24);
        for r in FIXTURES.iter(){
            let [x,y]=r.at;
            let c=room.cells[y*20+x].unwrap();
            assert_eq!(c.block,2);
            assert!(c.classic_only());
            assert_eq!(c.classic().name,r.finish);
        }
        let mut bad=plan.blocks.clone();bad[0]^=1;
        assert!(super::super::service::project(art,MAP,&plan.bank,10,&bad,&[])?.is_none());
        // A single different owner must reject the entire 2x2 fixture.
        let mut altered=Interior{sheet:None,cells:vec![None;200]};
        for r in &FIXTURES[..4]{
            let [x,y]=r.at;
            altered.cells[y*20+x]=Some(art.classic_cell(&r.source,r.block,&r.palette).unwrap());
        }
        let r=&FIXTURES[0];let [x,y]=r.at;
        altered.cells[y*20+x]=Some(art.classic_cell("displaygear",2,&r.palette).unwrap());
        apply(art,MAP,&plan.bank,10,&plan.blocks,&mut altered)?;
        assert!(altered.cells.iter().flatten().all(|c|!c.classic().name.starts_with("stoneworks_")));
        Ok(())
    }
}
