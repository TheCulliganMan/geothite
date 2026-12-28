//! Source-exact venue finish. Cut, Headbutt, battle badges, buoy
//! mechanisms, deep/wading water and all warps keep their native art.
use super::{Collection,Interior};
use anyhow::{Context,Result};
use serde::Deserialize;
use std::sync::LazyLock;
#[derive(Deserialize)]
struct Plan{map:String,bank:String,width:usize,height:usize,blocks:Vec<u16>,roles:String,draw:Vec<Option<String>>}
static PLANS:LazyLock<Vec<Plan>>=LazyLock::new(||serde_json::from_str(include_str!("../../../../planning/minnesota/revisions/1228-northern-gyms/plans.json")).expect("exact northern gym plans"));
pub(super) fn project(art:&'static Collection,map:&str,bank:&str,width:usize,blocks:&[u16])->Result<Option<Interior>>{
    let Some(p)=PLANS.iter().find(|p|p.map==map&&p.bank==bank&&p.width==width&&p.blocks.len()==blocks.len()) else{return Ok(None);};
    // Every static paint cell is source-authenticated independently, so
    // cut hedges / lit trials elsewhere cannot disable the new architecture.
    let mut cells=vec![None;p.width*p.height*4];
    for (i,drawing) in p.draw.iter().enumerate() {
        let Some(drawing)=drawing else{continue;};
        let (x,y)=(i%(width*2),i/(width*2));let at=y/2*width+x/2;
        if blocks[at]!=p.blocks[at]||!matches!(p.roles.as_bytes()[i],b'W'|b'R'|b'F'){continue;}
        let (tile,palette)=drawing.split_once('|').context("northern venue pair")?;
        cells[i]=Some(art.classic_cell(tile,blocks[at],palette).context("north venue source tile")?);
    }
    Ok(Some(Interior{sheet:None,cells}))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn both_native_venues_keep_all_interactive_source_art()->Result<()>{
        let art=super::super::drawings()?;
        assert_eq!(PLANS.len(),2);
        for p in PLANS.iter() {
            let room=project(art,&p.map,&p.bank,p.width,&p.blocks)?.unwrap();
            let protect:&[(usize,usize)]=if p.map=="MnBemidjiGym"{&[(4,19),(5,19),(4,17),(1,15),(1,10),(8,2),(3,12),(7,6)]}else{&[(8,13),(9,13),(8,12),(12,12),(1,9),(16,6),(5,4),(4,5),(10,5),(11,4)]};
            for &(x,y) in protect{assert!(room.cells[y*p.width*2+x].is_none());}
            assert!(room.cells.iter().flatten().count()>60);
            // Changing the source block never manufactures an overlay.
            let mut variant=p.blocks.clone();
            let i=p.draw.iter().position(Option::is_some).unwrap();let at=i/(p.width*4)*p.width+i%(p.width*2)/2;
            variant[at]=255;let changed=project(art,&p.map,&p.bank,p.width,&variant)?.unwrap();assert!(changed.cells[i].is_none());
        }
        Ok(())
    }
}
