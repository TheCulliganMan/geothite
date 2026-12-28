//! Shared department floor wayfinding on exact new public-wing flooring.
//! The original landmark drawings, service stock and all scripts remain.
use super::{Collection,Interior};
use anyhow::{Context,Result};
use serde::Deserialize;
use std::sync::LazyLock;
#[derive(Deserialize)]
struct Plan{map:String,bank:String,width:usize,height:usize,blocks:Vec<u16>,draw:Vec<Option<String>>}
static PLANS:LazyLock<Vec<Plan>>=LazyLock::new(||serde_json::from_str(include_str!("../../../../planning/minnesota/revisions/1228-department-venues/plans.json")).expect("exact department finish plans"));
pub(super) fn apply(art:&'static Collection,map:&str,bank:&str,width:usize,blocks:&[u16],room:&mut Interior)->Result<()>{
    let Some(p)=PLANS.iter().find(|p|p.map==map&&p.bank==bank&&p.width==width&&p.blocks==blocks) else{return Ok(());};
    if room.cells.len()!=p.width*p.height*4{return Ok(());}
    for (i,drawing) in p.draw.iter().enumerate(){
        let Some(drawing)=drawing else{continue;};
        let (tile,palette)=drawing.split_once('|').context("department wayfinding pair")?;
        if let Some(cell)=&mut room.cells[i]{cell.set_classic(art,tile,palette).context("department wayfinding")?;}
        else{let(x,y)=(i%(width*2),i/(width*2));room.cells[i]=Some(art.classic_cell(tile,blocks[y/2*width+x/2],palette).context("department source floor")?);}
    }
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn actual_five_floor_landmark_preimages_and_stair_locations(){
        assert_eq!(PLANS.len(),5);
        for p in PLANS.iter(){
            let native=crate::landmark_rooms::plan(&p.map).unwrap();
            assert_eq!(p.blocks,native.blocks);
            assert_eq!((p.width,p.height),(14,6));
            assert_eq!(p.bank,native.bank);
            for (i,v) in p.draw.iter().enumerate(){
                if v.is_some(){let(x,y)=(i%28,i/28);assert!(matches!(x,16|17)&&(2..=7).contains(&y));assert_eq!(p.blocks[y/2*14+x/2],4);}
            }
        }
    }
}
