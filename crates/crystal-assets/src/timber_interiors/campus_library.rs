use anyhow::{Context, Result};
use serde::Deserialize;
use std::sync::LazyLock;
use super::{Collection, Interior};

const MAP:&str="MnStCloudCampusLibrary";
const GROUPS:[&str;6]=["atlas","studyA","studyB","shelf","annexDesk","catalogue"];
#[derive(Deserialize)]
struct Furnishing{
    at:[usize;2],
    source:String,
    palette:String,
    block:u16,
    finish:String,
    group:String,
}
static CASES: LazyLock<Vec<Furnishing>> = LazyLock::new(||{
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/revisions/1227-campus-library/receipt.json"
    )).expect("native campus library furnishings")
});

pub(super) fn apply(
    art:&'static Collection,map:&str,bank:&str,width:usize,blocks:&[u16],room:&mut Interior,
)->Result<()>{
    if map!=MAP || width!=11 || room.cells.len()!=22*10 {return Ok(())}
    let Some(plan)=crate::quality_interiors::plan(MAP) else{return Ok(())};
    if plan.bank != bank || plan.blocks != blocks {return Ok(())}
    for group in GROUPS{
        let furniture=CASES.iter().filter(|r|r.group==group);
        if !furniture.clone().all(|r|{
            let [x,y]=r.at;
            let Some(c)=room.cells[y*22+x] else{return false};
            let old=c.classic();
            old.name==r.source && old.block==r.block
                && art.palettes.get(&r.palette).is_some_and(|p|std::ptr::eq(old.palette,p))
        }){continue}
        // Existing quality-interior geometry and source-authenticated complete
        // furniture only. No opening, interaction or new model ownership.
        for r in furniture{
            let [x,y]=r.at;
            room.cells[y*22+x].as_mut().unwrap()
                .set_classic(art,&r.finish,&r.palette).context("campus furniture craft")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn campus_library_crafted_tables_and_annex_keep_original_native_owners()->Result<()>{
        let art=super::super::drawings()?;
        let plan=crate::quality_interiors::plan(MAP).unwrap();
        assert_eq!((plan.width,plan.height),(11,5));
        assert_eq!(plan.notes[0].at,[14,3]);
        let mut room=super::super::quality::project(art,MAP,&plan.bank,11,&plan.blocks,&[])?.unwrap();
        let before=room.cells.clone();
        apply(art,MAP,&plan.bank,11,&plan.blocks,&mut room)?;
        let mut count=0;
        for (i,(a,b)) in before.iter().zip(&room.cells).enumerate(){
            match (*a,*b){
                (Some(a),Some(b))=>{
                    assert_eq!(a.block,b.block);
                    assert_eq!(a.classic_only(),b.classic_only());
                    if b.classic().name.starts_with("campus_craft_"){
                        count+=1;
                        let r=CASES.iter().find(|r|r.at==[i%22,i/22]).unwrap();
                        assert_eq!(a.classic().name,r.source);
                        assert_eq!(b.classic().name,r.finish);
                        assert_eq!(b.block,2);
                    }else{assert_eq!(a.classic().name,b.classic().name);}
                }
                (None,None)=>{}
                _=>panic!("campus case footprint changed"),
            }
        }
        assert_eq!(count,28);
        let mut denied=Interior{sheet:None,cells:before};
        let r=&CASES[0];
        let [x,y]=r.at;
        denied.cells[y*22+x]=Some(art.classic_cell("readingLamp",2,&r.palette).unwrap());
        apply(art,MAP,&plan.bank,11,&plan.blocks,&mut denied)?;
        assert_eq!(denied.cells.iter().flatten().filter(|c|c.classic().name.starts_with("campus_craft_")).count(),24);
        Ok(())
    }
}
