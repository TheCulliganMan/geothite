//! Exact five independently stocked Duluth shop rooms. The native source
//! projection stays authoritative outside the reviewed finish cells.
use super::{Collection,Interior};
use anyhow::{Context,Result};
use serde::Deserialize;
use std::sync::LazyLock;
#[derive(Deserialize)]
struct Plan {map:String,bank:String,blocks:Vec<u16>,draw:Vec<Option<String>>}
static PLANS:LazyLock<Vec<Plan>>=LazyLock::new(||serde_json::from_str(include_str!("../../../../planning/minnesota/revisions/1228-duluth-shops/plans.json")).expect("exact Duluth stock plan"));
pub(super) fn apply(art:&'static Collection,map:&str,bank:&str,width:usize,blocks:&[u16],room:&mut Interior)->Result<()> {
    let Some(p)=PLANS.iter().find(|p|p.map==map && p.bank==bank && width==7 && p.blocks==blocks) else{return Ok(());};
    if room.cells.len()!=p.draw.len(){return Ok(());}
    for (i,draw) in p.draw.iter().enumerate() {
        let Some(draw)=draw else{continue;};
        let (tile,palette)=draw.split_once('|').context("Duluth retail finish pair")?;
        if let Some(cell)=&mut room.cells[i] {
            cell.set_classic(art,tile,palette).context("Duluth retail finish")?;
        }else{
            let (x,y)=(i%14,i/14);
            room.cells[i]=Some(art.classic_cell(tile,blocks[y/2*7+x/2],palette).context("Duluth retail source tile")?);
        }
    }
    // Two large, original authored illustrations instead of repeated stock
    // icons, mounted entirely on the native rear wall/shelf footprint.
    let display:&[(&str,usize,usize)]=match map {
        "MnDuluthDockSupplies"=> &[("dlCargoA",2,3),("dlCargoB",3,3),("dlGaugesA",10,3),("dlGaugesB",11,3)],
        "MnDuluthHillSupplies"=> &[("dlLockerA",2,3),("dlLockerB",3,3),("dlLockerA",10,3),("dlLockerB",11,3)],
        "MnDuluthLakeOutfitter"=> &[("dlChartA",8,2),("dlChartB",9,2),("dlChartC",8,3),("dlChartD",9,3)],
        "MnDuluthPointOutfitter"=> &[("dlSkiffA",8,2),("dlSkiffB",9,2),("dlSkiffC",8,3),("dlSkiffD",9,3)],
        _=> &[("dlLockerA",10,3),("dlLockerB",11,3),("dlGaugesA",2,3),("dlGaugesB",3,3)]
    };
    for &(tile,x,y) in display {
        let at=y*14+x;
        if let Some(cell)=&mut room.cells[at] {cell.set_classic(art,tile,"duluthPort").context("Duluth original display")?;}
        else {room.cells[at]=Some(art.classic_cell(tile,blocks[y/2*7+x/2],"duluthPort").context("Duluth original display")?);}
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_five_exact_native_shop_drawings_preserve_every_exit() -> Result<()> {
        let art=super::super::drawings()?;
        assert_eq!(PLANS.len(),5);
        for p in PLANS.iter() {
            assert_eq!(p.blocks.len(),42);
            assert_eq!(p.draw.len(),168);
            for (x,y) in [(6,10),(7,10),(6,11),(7,11),(3,5),(5,5)]{
                // NPC and approach are still floor finish only; exit
                // art untouched. Source block is never changed.
                if y>=10 {assert!(p.draw[y*14+x].is_none());}
            }
            let mut room=Interior{sheet:None,cells:vec![None;168]};
            apply(art,&p.map,&p.bank,7,&p.blocks,&mut room)?;
            assert!(room.cells.iter().flatten().count()>=60);
            let mut wrong=p.blocks.clone();wrong[0]=43;
            let mut other=Interior{sheet:None,cells:vec![None;168]};
            apply(art,&p.map,&p.bank,7,&wrong,&mut other)?;
            assert!(other.cells.iter().all(Option::is_none));
        }
        Ok(())
    }
}
