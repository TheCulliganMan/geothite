//! Player-facing original pixel plan for the department store, lighthouses
//! and trail checkpoints. Exact raw geometry is shared with the runtime
//! installer; a different or older block layout keeps its native art.
use anyhow::{Context, Result, ensure};

use super::{Collection, Interior};

/// Whether a map has an authored landmark room. The renderer uses this
/// registry for DUNGEON-tagged heritage interiors, so added tower levels
/// cannot be silently omitted by a separate name allowlist.
pub fn has_landmark_plan(map: &str) -> bool {
    crate::landmark_rooms::plan(map).is_some()
}

pub(super) fn project(
    art: &'static Collection,
    map: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
) -> Result<Option<Interior>> {
    let Some(plan) = crate::landmark_rooms::plan(map) else {
        return Ok(None);
    };
    if plan.bank != bank
        || usize::from(plan.width) != width
        || plan.blocks.len() != blocks.len()
        || !plan.blocks.iter().zip(blocks).all(|(&a, &b)| a == b)
    {
        return Ok(None);
    }
    ensure!(
        plan.draw.len() == blocks.len() * 4,
        "landmark art geometry {map}"
    );
    let cols = width * 2;
    let cells = plan
        .draw
        .iter()
        .enumerate()
        .map(|(i, finish)| {
            let Some(finish) = finish else {
                return Ok(None);
            };
            let (tile, palette) = finish.split_once('|').context("landmark art pair")?;
            let (x, y) = (i % cols, i / cols);
            let block = blocks[y / 2 * width + x / 2];
            Ok(Some(art.classic_cell(tile, block, palette).with_context(
                || format!("landmark art {map}/{tile}/{palette}"),
            )?))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Some(Interior { sheet: None, cells }))
}

#[cfg(test)]
mod tests {
    use super::has_landmark_plan;
    use crate::{landmark_rooms::plan, timber_interiors::resolve};

    #[test]
    fn split_rock_lantern_deck_repaints_only_its_exact_native_footprints() -> anyhow::Result<()> {
        const NAME: &str = "MnR11SplitRockLighthouseLantern";
        const RAW: [u16; 56] = [
            0x3e,0x3e,0x29,0x29,0x29,0x29,0x3e,0x3e,
            0x3e,0x09,0x27,0x27,0x27,0x27,0x3e,0x3e,
            0x3e,0x27,0x27,0x3e,0x3e,0x27,0x27,0x3e,
            0x3e,0x27,0x27,0x3e,0x3e,0x27,0x27,0x3e,
            0x3e,0x27,0x27,0x27,0x27,0x27,0x3e,0x3e,
            0x3e,0x3e,0x27,0x27,0x27,0x27,0x3e,0x3e,
            0x3e,0x3e,0x3e,0x3e,0x3e,0x3e,0x3e,0x3e,
        ];
        let p=plan(NAME).expect("exact old tower geometry");
        assert_eq!((p.width,p.height,p.bank.as_str()),(8,7,"lighthouse"));
        assert_eq!(p.blocks.as_slice(),&RAW);
        let keep=[
            ((2,2),"lmLighthouseSplitf089fed4a981|lmSplitRockKeepersDesign"),
            ((3,2),"lmHistoricMasonry1|lmHistoricStone"),
            ((2,3),"lmLighthouseSplit0371224bd486|lmSplitRockKeepersDesign"),
            ((3,3),"lmLighthouseSplitb76e2a00949f|lmSplitRockKeepersDesign"),
            ((12,8),"lmLighthouseSplite029eb6fd009|lmSplitRockKeepersDesign"),
            ((13,8),"lmLighthouseSplit27ba02440aad|lmSplitRockKeepersDesign"),
            ((12,9),"fieldSuperiorC|fieldLodge"),
            ((13,9),"fieldSuperiorD|fieldLodge"),
        ];
        let mut deck=std::collections::BTreeSet::new();
        for (i,drawing) in p.draw.iter().enumerate() {
            let at=(i%16,i/16);
            let finish=drawing.as_deref().expect("whole lantern deck authored");
            if let Some((_,expected))=keep.iter().find(|(pos,_)|*pos==at) {
                assert_eq!(finish,*expected,"original stairs/telescope at {at:?}");
            } else {
                assert!(finish.starts_with("lmSplitRockDeck") && finish.ends_with("|lmSplitRockLanternDeck"));
                deck.insert(finish);
            }
        }
        assert!(deck.len()>=180,"whole-room art should not collapse to stock repeating tiles");
        for (x,y) in [(2,10),(3,11),(12,2),(13,3),(12,10),(13,11),(7,7)] {
            assert_eq!(RAW[y/2*8+x/2],0x3e,"physical fixture stays inside blocked footprint");
        }
        let projected=resolve(NAME,"lighthouse",8,&RAW,&[])?.expect("actual native projection");
        assert_eq!(projected.cells.len(),224);
        assert!(projected.cells.iter().all(Option::is_some));
        let mut altered=RAW;
        altered[1]=0x27;
        assert!(super::project(crate::timber_interiors::drawings()?,NAME,"lighthouse",8,&altered)?.is_none(),"unreviewed source must not receive the deck");
        Ok(())
    }

    #[test]
    fn grand_marais_keeper_quarters_preserve_two_native_stairs_and_furniture_footprints() -> anyhow::Result<()> {
        const NAME:&str="MnGrandMaraisLighthouseQuarters";
        const RAW:[u16;48]=[
            62,62,62,41,41,62,62,62,
            62,9,39,39,39,39,9,62,
            62,62,62,39,39,62,62,62,
            62,62,39,39,39,39,62,62,
            62,62,62,39,39,62,62,62,
            62,62,62,62,62,62,62,62,
        ];
        let p=plan(NAME).expect("modern harbor quarters");
        assert_eq!((p.width,p.height,p.bank.as_str()),(8,6,"lighthouse"));
        assert_eq!(p.blocks.as_slice(),&RAW);
        for ((x,y),tile) in [
            ((2,2),"lmLighthouseMarais96ad591d67fb"),
            ((3,2),"lmLighthouseMarais29f88bd401be"),
            ((2,3),"lmLighthouseMaraisf4a1b1807283"),
            ((3,3),"lmLighthouseMaraise1ddb74574f2"),
            ((12,2),"lmLighthouseMarais0d1b1a086a25"),
            ((13,2),"lmLighthouseMarais4775a3e229a7"),
            ((12,3),"lmLighthouseMaraisc33de3c36678"),
            ((13,3),"lmLighthouseMarais5fda6a6cfb0f"),
        ] {
            assert_eq!(RAW[y/2*8+x/2],9);
            assert_eq!(p.draw[y*16+x].as_deref().unwrap(),format!("{tile}|lmMaraisKeepersDesign"));
        }
        let mut total=0;
        for (i,d) in p.draw.iter().enumerate() {
            let Some(d)=d else{continue};
            if d.starts_with("lmMaraisQuarters") {
                let (x,y)=(i%16,i/16);
                assert!(matches!(RAW[y/2*8+x/2],39|41|62));
                total+=1;
            }
        }
        assert_eq!(total,114);
        // These composed fixtures are entirely in the original blocked
        // footprints, including the existing keeper log interaction desk.
        for (x,y) in [(3,4),(10,4),(12,4),(10,8),(4,8)] {
            for yy in y..y+2 {
                for xx in x..x+2 {
                    assert_eq!(RAW[yy/2*8+xx/2],62);
                    assert!(p.draw[yy*16+xx].as_deref().unwrap().starts_with("lmMaraisQuarters"));
                }
            }
        }
        let projected=resolve(NAME,"lighthouse",8,&RAW,&[])?.expect("authored keeper quarters");
        assert_eq!(projected.cells.len(),192);
        assert!(projected.cells.iter().all(Option::is_some));
        let mut altered=RAW;altered[9]=39;
        assert!(super::project(crate::timber_interiors::drawings()?,NAME,"lighthouse",8,&altered)?.is_none());
        Ok(())
    }

    #[test]
    fn grand_marais_harbor_deck_owns_only_exact_native_footprints() -> anyhow::Result<()> {
        const NAME: &str = "MnGrandMaraisLighthouseLantern";
        const RAW: [u16;49] = [
            0x3e,0x3e,0x29,0x29,0x29,0x29,0x3e,
            0x3e,0x09,0x27,0x27,0x27,0x27,0x3e,
            0x3e,0x27,0x27,0x3e,0x27,0x27,0x3e,
            0x3e,0x27,0x27,0x27,0x27,0x27,0x3e,
            0x3e,0x3e,0x27,0x27,0x27,0x3e,0x3e,
            0x3e,0x3e,0x27,0x27,0x27,0x3e,0x3e,
            0x3e,0x3e,0x3e,0x3e,0x3e,0x3e,0x3e,
        ];
        let p=plan(NAME).expect("existing harbor deck geometry");
        assert_eq!((p.width,p.height,p.bank.as_str()),(7,7,"lighthouse"));
        assert_eq!(p.blocks.as_slice(),&RAW);
        let keep=[
            ((2,2),"lmLighthouseMarais96ad591d67fb"),
            ((3,2),"lmLighthouseMarais29f88bd401be"),
            ((6,4),"lmLighthouseMarais0f3aa9f4b38f"),
            ((7,4),"lmLighthouseMarais206aa0a666cd"),
            ((6,5),"lmLighthouseMarais22adf69cd2a7"),
            ((7,5),"lmLighthouseMarais17e4dbcc8cad"),
            ((10,8),"lmLighthouseMarais1565d5be5872"),
            ((11,8),"lmLighthouseMarais473f41f11b19"),
            ((10,9),"lmLighthouseMarais1a800e1683c1"),
            ((11,9),"lmLighthouseMarais4bb857e5e07b"),
        ];
        let mut deck=std::collections::BTreeSet::new();
        for (i,drawing) in p.draw.iter().enumerate() {
            let (x,y)=(i%14,i/14);
            let finish=drawing.as_deref().expect("whole operating deck authored");
            if let Some((_,tile))=keep.iter().find(|(at,_)|*at==(x,y)) {
                assert_eq!(finish,format!("{tile}|lmMaraisKeepersDesign"),"existing interaction fixture {x},{y}");
            } else {
                assert!(finish.starts_with("lmMaraisDeck") && finish.ends_with("|lmMaraisHarborDeck"));
                deck.insert(finish);
            }
        }
        assert!(deck.len()>=130,"distinct native harbor construction tiles");
        for (x,y) in [(3,10),(3,11),(10,10),(10,11),(6,4),(7,5),(10,8)] {
            assert_eq!(RAW[y/2*7+x/2],0x3e,"existing blocked fixture at {x},{y}");
        }
        assert_eq!(RAW[1*7+1],0x09,"existing return stairs");
        assert_eq!(RAW[4],0x29,"existing harbor panel");
        let projected=resolve(NAME,"lighthouse",7,&RAW,&[])?.expect("actual harbor projection");
        assert_eq!(projected.cells.len(),196);
        assert!(projected.cells.iter().all(Option::is_some));
        let mut changed=RAW;
        changed[1]=0x27;
        assert!(super::project(crate::timber_interiors::drawings()?,NAME,"lighthouse",7,&changed)?.is_none());
        Ok(())
    }

    #[test]
    fn cedar_portage_checkpoint_preserves_exact_native_passage_and_exhibits() -> anyhow::Result<()> {
        const NAME: &str = "MnGrandMaraisShoreGate";
        const RAW: [u16;30] = [
            0x48,0x49,0x4a,0x4b,0x48,
            0x4c,0x4d,0x4e,0x4f,0x4c,
            0x50,0x4c,0x4c,0x4c,0x51,
            0x4c,0x4c,0x4c,0x4c,0x4c,
            0x48,0x4c,0x4c,0x4c,0x48,
            0x48,0x48,0x48,0x48,0x48,
        ];
        let p=plan(NAME).expect("exact Cedar Portage checkpoint");
        assert_eq!((p.width,p.height,p.bank.as_str()),(5,6,"gate"));
        assert_eq!(p.blocks.as_slice(),&RAW);
        let mut unique=std::collections::BTreeSet::new();
        for (i,draw) in p.draw.iter().enumerate() {
            let (x,y)=(i%10,i/10);
            let finish=draw.as_deref().expect("all native checkpoint courses drawn");
            match (x,y) {
                (2..=7,0) => assert_eq!(finish,format!("lmFine_MnGrandMaraisShoreGate_gate_title_{}_0|landmarkBlue",x-2)),
                (0,4|5) => assert_eq!(finish,"rangerDoorL|fieldHarbor"),
                (9,4|5) => assert_eq!(finish,"rangerDoorR|fieldHarbor"),
                _ => { assert!(finish.starts_with("lmCedarPortage") && finish.ends_with("|lmCedarPortageDeck")); unique.insert(finish); }
            }
        }
        assert!(unique.len()>=100,"distinct timber, fittings and route boards");
        let rack_cells=[(0,0),(1,0),(0,1),(1,1),(8,0),(9,0),(8,1),(9,1)];
        let rack_art: std::collections::BTreeSet<_>=rack_cells.iter().map(|&(x,y)| {
            assert_eq!(RAW[y/2*5+x/2],0x48,"original upper solid wall");
            p.draw[y*10+x].as_deref().expect("wall fixture")
        }).collect();
        assert_eq!(rack_art.len(),8,"wall-mounted equipment is not repeated decoration");
        for (x,y) in [(0,8),(1,9),(8,8),(9,9),(3,10),(6,10)] {
            assert_eq!(RAW[y/2*5+x/2],0x48,"existing blocked display {x},{y}");
        }
        assert_eq!(RAW[10],0x50,"left native warp mat");
        assert_eq!(RAW[14],0x51,"right native warp mat");
        let resolved=resolve(NAME,"gate",5,&RAW,&[])?.expect("native checkpoint projection");
        assert_eq!(resolved.cells.len(),120);
        assert!(resolved.cells.iter().all(Option::is_some));
        let mut changed=RAW;
        changed[0]=0x4c;
        assert!(super::project(crate::timber_interiors::drawings()?,NAME,"gate",5,&changed)?.is_none());
        Ok(())
    }

    #[test]
    fn tm_showroom_uses_exact_native_counter_and_blocked_merchandise_ownership() -> anyhow::Result<()> {
        const NAME: &str = "MnMinneapolisDepartmentStore5F";
        const BANK: &str = "mn_shop_minneapolisdepartmentstore5f";
        const RAW: [u16;84] = [
            0x03,0x42,0x03,0x43,0x44,0x45,0x01,0x03,0x00,0x00,0x00,0x00,0x00,0x00,
            0x04,0x46,0x47,0x04,0x04,0x04,0x04,0x04,0x04,0x04,0x04,0x04,0x04,0x00,
            0x04,0x04,0x04,0x1a,0x1b,0x04,0x04,0x04,0x04,0x00,0x00,0x04,0x04,0x00,
            0x04,0x04,0x04,0x40,0x41,0x04,0x04,0x04,0x04,0x04,0x00,0x00,0x04,0x00,
            0x04,0x00,0x00,0x04,0x04,0x00,0x04,0x04,0x04,0x04,0x04,0x00,0x04,0x00,
            0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
        ];
        let p=plan(NAME).expect("exact existing TM department");
        assert_eq!((p.width,p.height,p.bank.as_str()),(14,6,BANK));
        assert_eq!(p.blocks.as_slice(),&RAW);
        let claims = |x:usize,y:usize| {
            let runner=((16..=17).contains(&x)&&(2..=7).contains(&y))
                ||(x<=3 && (2..=3).contains(&y));
            let counter=((6..=9).contains(&x)&&(y==4||y==6)) || ((x==6||x==9)&&y==5);
            let merch=[(18,4,4,2),(20,6,4,2),(22,8,2,2),(2,8,4,2),(10,8,2,2)]
                .iter().any(|&(xx,yy,w,h)|x>=xx&&x<xx+w&&y>=yy&&y<yy+h);
            let wall=((x==26||x==27)&&(2..=9).contains(&y))||y>=10;
            if merch||wall { assert_eq!(RAW[y/2*14+x/2],0x00); }
            runner||counter||merch||wall
        };
        let mut unique=std::collections::BTreeSet::new();
        let mut owned=0;
        for(i,drawing) in p.draw.iter().enumerate(){
            let (x,y)=(i%28,i/28);
            let new=drawing.as_deref().is_some_and(|finish|finish.starts_with("lmTmShowroom"));
            assert_eq!(new,claims(x,y),"exact source-owned display {x},{y}");
            if new {
                owned+=1;
                unique.insert(drawing.as_deref().unwrap());
            }
        }
        assert_eq!(owned,134);
        assert!(unique.len()>=50,"distinct merchandise and real demo consoles");
        assert_eq!(p.draw.iter().filter(|d|d.is_none()).count(),20);
        // Two existing interior service-floor quads and original warp/stair
        // fallback are not replaced by a decorative cabinet.
        assert!(!claims(7,5)&&!claims(8,5)&&!claims(6,1)&&!claims(7,1));
        let resolved=resolve(NAME,BANK,14,&RAW,&[])?.expect("native showroom art");
        assert_eq!(resolved.cells.len(),336);
        for (i,cell) in resolved.cells.iter().enumerate() {
            if claims(i%28,i/28) { assert!(cell.is_some()); }
        }
        let mut changed=RAW;
        changed[0]=0x04;
        assert!(super::project(crate::timber_interiors::drawings()?,NAME,BANK,14,&changed)?.is_none());
        Ok(())
    }

    #[test]
    fn all_six_lighthouse_levels_are_registered_and_project_native_art() -> anyhow::Result<()> {
        for name in [
            "MnGrandMaraisLighthouse",
            "MnGrandMaraisLighthouseQuarters",
            "MnGrandMaraisLighthouseLantern",
            "MnR11SplitRockLighthouse",
            "MnR11SplitRockLighthouseQuarters",
            "MnR11SplitRockLighthouseLantern",
        ] {
            assert!(
                has_landmark_plan(name),
                "missing landmark renderer registration {name}"
            );
            let p = plan(name).expect("native tower plan");
            let room = resolve(name, &p.bank, usize::from(p.width), &p.blocks, &[])?
                .expect("projected lighthouse visuals");
            assert_eq!(room.cells.len(), p.blocks.len() * 4);
            assert!(
                room.cells.iter().filter(|cell| cell.is_some()).count() > room.cells.len() / 2,
                "blank stock room {name}"
            );
        }
        assert!(!has_landmark_plan("MnUnrelatedDungeon"));
        Ok(())
    }
}
