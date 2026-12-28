use std::collections::BTreeMap;
use std::sync::LazyLock;
use anyhow::{Context,Result,ensure};
use super::{Collection,Interior};

const SOURCE:&str=include_str!("../../../../planning/minnesota/revisions/1227-household-variety/profiles.json");
static PROFILES:LazyLock<BTreeMap<String,String>>=LazyLock::new(||serde_json::from_str(SOURCE).expect("explicit native household roles"));

fn replacement(profile:&str,source:&str,x:usize,y:usize)->Option<String>{
    if matches!(source,"travelChest"|"mixedBooks"|"sideboard"|"receiver"|"lantern"){
        return Some(format!("hv_{source}_{profile}"));
    }
    if matches!(source,"oakBoard"|"oakShade"|"oakJoin"|"oakShadeJoin"|"pine"|"pineLight"|"ash"|"ashLight"|"dlCrown"|"dlFront"|"dlFoot"){
        // Leave quiet untouched intervals, matching edges and original grain.
        // The deterministic phase is local to the native room, not the camera.
        if (x*3+y*5+(x/3)*2)%7>2{return None}
        let finish=match profile{
            "water"|"garden"|"craft"=>"water",
            "civic"=>"civic",
            _=>"domestic",
        };
        return Some(format!("hv_{source}_{finish}_{}",(x+2*y)%3));
    }
    None
}

/// Apply only to the exact pre-existing geometric artwork owner in an explicit
/// reviewed map identity. Original Cell.block, modeled fixture identity,
/// palette, placement, priority and underlying unpainted cells stay intact.
/// The classic renderer's original collision-equivalence guard remains last.
pub(super) fn apply(art:&'static Collection,map:&str,width:usize,room:&mut Interior)->Result<()>{
    let Some(profile)=PROFILES.get(map) else{return Ok(())};
    ensure!(width>0&&room.cells.len().is_multiple_of(width*2),"household art extent {map}");
    let cols=width*2;
    let rows=room.cells.len()/cols;
    for (i,cell) in room.cells.iter_mut().enumerate(){
        let Some(cell)=cell else{continue};
        let old=cell.classic();
        // Chair foreground pixels are an independent priority layer; never
        // replace their backing or disturb the old interaction silhouette.
        if old.overhang().is_some(){continue}
        let (x,y)=(i%cols,i/cols);
        // At the outside of a room leave the original dry floor/threshold
        // artwork untouched, even if it is a plain board rather than a mat.
        if matches!(old.name,"oakBoard"|"oakShade"|"oakJoin"|"oakShadeJoin"|"pine"|"pineLight"|"ash"|"ashLight")
            && (x==0||y==0||x+1==cols||y+1==rows){continue}
        let Some(name)=replacement(profile,old.name,x,y) else{continue};
        let target=art.tiles.get(&name).with_context(||format!("household tile {name}"))?;
        if target.rows==old.tile.rows && target.inks==old.tile.inks {continue}
        cell.set_finish(art,&name,old.palette).with_context(||format!("household finish {map}/{name}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::timber_interiors::drawings;
    #[test]
    fn household_style_roles_are_distinct_and_preserve_native_semantic_cells()->Result<()>{
        assert_eq!(PROFILES.len(),128);
        let art=drawings()?;
        for protected in ["MnDuluthManorHall","MnMinneapolisDispatcherHouse","MnIcemythServicePassage","MnRyansHouse","MnMinneapolisPulseLab","MnMinneapolisDeviceWorks"]{
            assert!(!PROFILES.contains_key(protected));
        }
        let styles=["domestic","water","civic","craft","hospitality","garden"];
        for base in ["travelChest","mixedBooks","sideboard","receiver","lantern"]{
            let original=art.cell(base,0x15,"pine").context("native furnishing")?;
            let mut distinct=std::collections::BTreeSet::new();
            for style in styles{
                let map=PROFILES.iter().find(|(_,role)|role.as_str()==style).unwrap().0;
                let mut room=Interior{sheet:None,cells:vec![Some(original),None,Some(original),None]};
                apply(art,map,1,&mut room)?;
                let model=room.cells[0].unwrap();let classic=model.classic();
                assert_eq!(model.block,original.block);
                assert_eq!(model.name,base,"existing model owner");
                assert!(model.glyphs()==original.glyphs());
                assert_eq!(classic.name,format!("hv_{base}_{style}"));
                assert!(classic.glyphs()!=original.glyphs());
                assert!(distinct.insert(classic.tile.rows.clone()),"distinct storage/shelf drawing per role");
                assert!(room.cells[1].is_none());
            }
        }
        for base in ["oakBoard","oakShade","oakJoin","oakShadeJoin","pine","pineLight","ash","ashLight","dlCrown","dlFront","dlFoot"]{
            let old=art.tiles.get(base).unwrap();
            for style in ["domestic","water","civic"]{
                for phase in 0..3{
                    let target=art.tiles.get(&format!("hv_{base}_{style}_{phase}")).unwrap();
                    assert_eq!(target.inks,old.inks);
                    assert_eq!((&target.rows[0],&target.rows[15]),(&old.rows[0],&old.rows[15]));
                    for y in 0..16{assert_eq!((target.rows[y].as_bytes()[0],target.rows[y].as_bytes()[15]),(old.rows[y].as_bytes()[0],old.rows[y].as_bytes()[15]));}
                }
            }
        }
        Ok(())
    }
}
