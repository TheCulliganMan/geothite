//! Exact records/lending room floor inlays; no collision or archive scripts.
use super::{Collection,Interior};
use anyhow::{Context,Result};
use serde::Deserialize;
use std::sync::LazyLock;
#[derive(Deserialize)]
struct Plan{map:String,bank:String,width:usize,height:usize,blocks:Vec<u16>,draw:Vec<Option<String>>}
static PLANS:LazyLock<Vec<Plan>>=LazyLock::new(||serde_json::from_str(include_str!("../../../../planning/minnesota/revisions/1228-capitol-archives/plans.json")).expect("exact Capitol records preimages"));
pub(super) fn apply(art:&'static Collection,map:&str,bank:&str,width:usize,blocks:&[u16],room:&mut Interior)->Result<()>{
    let Some(p)=PLANS.iter().find(|p|p.map==map&&p.bank==bank&&p.width==width&&p.blocks==blocks) else{return Ok(());};
    if room.cells.len()!=p.width*p.height*4{return Ok(());}
    for (i,drawing) in p.draw.iter().enumerate(){
        let Some(drawing)=drawing else{continue;};
        let (tile,palette)=drawing.split_once('|').context("Capitol inlay palette")?;
        if let Some(cell)=&mut room.cells[i]{cell.set_classic(art,tile,palette).context("Capitol aisle")?;}
        else{let(x,y)=(i%(width*2),i/(width*2));room.cells[i]=Some(art.classic_cell(tile,blocks[y/2*width+x/2],palette).context("archive source floor")?);}
    }
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn three_distinct_aisles_never_cover_their_source_threshold_or_chart(){
        assert_eq!(PLANS.len(),3);
        let counts:Vec<_>=PLANS.iter().map(|p|{
            assert_eq!((p.width,p.height),(8,6));
            assert_eq!(p.blocks.len(),48);
            for(i,v) in p.draw.iter().enumerate(){if v.is_some(){let(x,y)=(i%16,i/16);assert!(y<10&&x<8);assert_ne!((x,y),(5,3));assert!(!matches!((x,y),(10,4)|(10,5)));}}
            p.draw.iter().flatten().count()
        }).collect();assert_eq!(counts,vec![8,12,12]);
    }
}

