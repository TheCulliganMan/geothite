//! Source-exact training court finish. All walkable floor and interaction
//! metadata remain exactly where the previous native contract placed them.
use super::{Collection,Interior};
use anyhow::{Context,Result};
use serde::Deserialize;
use std::sync::LazyLock;
#[derive(Deserialize)]
struct Plan {map:String,bank:String,blocks:Vec<u16>,draw:Vec<Option<String>>}
static PLANS:LazyLock<Vec<Plan>>=LazyLock::new(||serde_json::from_str(include_str!("../../../../planning/minnesota/revisions/1228-training-courts/plans.json")).expect("exact training court finish plans"));
pub(super) fn apply(art:&'static Collection,map:&str,bank:&str,width:usize,blocks:&[u16],room:&mut Interior)->Result<()> {
    let Some(p)=PLANS.iter().find(|p|p.map==map&&p.bank==bank&&width==8&&p.blocks==blocks) else{return Ok(());};
    if room.cells.len()!=p.draw.len(){return Ok(());}
    for (i,drawing) in p.draw.iter().enumerate() {
        let Some(drawing)=drawing else{continue;};
        let (tile,palette)=drawing.split_once('|').context("training court finish pair")?;
        if let Some(cell)=&mut room.cells[i]{cell.set_classic(art,tile,palette).context("training court cell")?;}
        else{let (x,y)=(i%16,i/16);room.cells[i]=Some(art.classic_cell(tile,blocks[y/2*8+x/2],palette).context("training court original cell")?);}
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_training_rooms_keep_all_source_stair_return_tiles() -> Result<()> {
        let art=super::super::drawings()?;
        let warps:[&[(usize,usize)];4]=[&[(3,2),(3,3)],&[(8,10),(8,11),(9,11)],&[(8,9),(8,11),(9,11)],&[(2,11),(3,11),(3,10)]];
        assert_eq!(PLANS.len(),4);
        for (p,warps) in PLANS.iter().zip(warps) {
            assert_eq!((p.blocks.len(),p.draw.len()),(48,192));
            for &(x,y) in warps{assert!(p.draw[y*16+x].is_none());}
            let mut room=Interior{sheet:None,cells:vec![None;192]};
            apply(art,&p.map,&p.bank,8,&p.blocks,&mut room)?;
            assert!(room.cells.iter().flatten().count()>60);
            let mut altered=p.blocks.clone();altered[0]=15;
            let mut safe=Interior{sheet:None,cells:vec![None;192]};
            apply(art,&p.map,&p.bank,8,&altered,&mut safe)?;
            assert!(safe.cells.iter().all(Option::is_none));
        }
        Ok(())
    }
}
