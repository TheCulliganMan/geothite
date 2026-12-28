//! Source-authenticated decoration of three dynamically materialized lower
//! caves. Existing movement and script-controlled spillway never change.
use super::{Collection,Interior};
use anyhow::{Context,Result};
use serde::Deserialize;
use std::sync::LazyLock;
#[derive(Deserialize)]
struct Plan{map:String,bank:String,width:usize,height:usize,blocks:Vec<u16>,roles:String,draw:Vec<Option<String>>}
static PLANS:LazyLock<Vec<Plan>>=LazyLock::new(||serde_json::from_str(include_str!("../../../../planning/minnesota/revisions/1228-lower-geology/plans.json")).expect("exact lower cave geology"));
pub fn has_plan(name:&str)->bool {PLANS.iter().any(|p|p.map==name)}
pub(super) fn project(art:&'static Collection,map:&str,bank:&str,width:usize,blocks:&[u16])->Result<Option<Interior>>{
    let Some(p)=PLANS.iter().find(|p|p.map==map&&p.bank==bank&&p.width==width&&p.blocks.len()==blocks.len()) else{return Ok(None);};
    if !p.blocks.iter().zip(blocks).enumerate().all(|(i,(&a,&b))|a==b||
        (p.map=="MnR13CaveB1F"&&i/width==6&&(11..=13).contains(&(i%width))&&b==111)){
        return Ok(None);
    }
    let mut cells=vec![None;p.width*p.height*4];
    for (i,drawing) in p.draw.iter().enumerate(){
        let Some(drawing)=drawing else{continue;};
        let (x,y)=(i%(width*2),i/(width*2));
        let at=y/2*width+x/2;
        let role=p.roles.as_bytes()[at];
        if !matches!(role,b'I'|b'S')||blocks[at]!=p.blocks[at]{continue;}
        let (tile,palette)=drawing.split_once('|').context("lower geology pair")?;
        cells[i]=Some(art.classic_cell(tile,blocks[at],palette).context("lower cave source mineral cell")?);
    }
    Ok(Some(Interior{sheet:None,cells}))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn untouched_special_blocks_and_dynamic_gate_preserve_native_art()->Result<()>{
        let art=super::super::drawings()?;
        assert_eq!(PLANS.len(),3);
        for p in PLANS.iter(){
            assert_eq!(p.blocks.len(),p.width*p.height);
            let room=project(art,&p.map,&p.bank,p.width,&p.blocks)?.unwrap();
            for (i,cell) in room.cells.iter().enumerate(){
                let at=i/(p.width*4)*p.width+i%(p.width*2)/2;
                if cell.is_some(){assert!(matches!(p.roles.as_bytes()[at],b'I'|b'S'));}
                if matches!(p.blocks[at],7|72|80|96|15|0x47|0x34){assert!(cell.is_none());}
            }
            let mut altered=p.blocks.clone();altered[0]=2;
            assert!(project(art,&p.map,&p.bank,p.width,&altered)?.is_none());
            if p.map=="MnR13CaveB1F" {
                for x in 11..=13{altered[6*p.width+x]=111;}
                altered[0]=p.blocks[0];
                let opened=project(art,&p.map,&p.bank,p.width,&altered)?.unwrap();
                assert_eq!(opened.cells.iter().flatten().count(),room.cells.iter().flatten().count());
            }
        }
        Ok(())
    }
}
