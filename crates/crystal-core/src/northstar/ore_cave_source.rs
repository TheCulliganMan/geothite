//! Exact native iron gallery wall inlays. The LCD draws these as two mineral
//! seams and suspended turquoise lanterns; they must not become generic
//! wooden posts when their structural donor is the plain cave $50 ceiling.
pub const ROOM: &str = "MnR10Cave1F";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Ore, Lantern }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face { North, East, South, West }
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub block: [i32; 2],
    pub id: u16,
    pub kind: Kind,
    pub face: Face,
    // Eight-pixel glyph offsets along the exposed face, avoiding a blocked
    // neighboring half-block. The backing remains the actual source wall.
    pub offset: f32,
}
pub const SITES: &[Site] = &[
    Site {block:[8,3],id:0x63,kind:Kind::Ore,face:Face::South,offset:0.8},
    Site {block:[1,20],id:0x68,kind:Kind::Ore,face:Face::North,offset:0.},
    Site {block:[14,9],id:0x60,kind:Kind::Lantern,face:Face::West,offset:0.9},
    Site {block:[12,12],id:0x60,kind:Kind::Lantern,face:Face::South,offset:0.9},
    Site {block:[12,14],id:0x60,kind:Kind::Lantern,face:Face::North,offset:-0.9},
    Site {block:[4,16],id:0x60,kind:Kind::Lantern,face:Face::West,offset:0.},
    Site {block:[14,17],id:0x60,kind:Kind::Lantern,face:Face::North,offset:0.9},
];

pub fn signature(id:u16)->Option<[u16;16]> {
    Some(match id {
        0x60 => [0xf8,0xf2,0xf1,0xf8,0xf8,0xf0,0xef,0xf8,0xf8,0xee,0xed,0xf8,0xf8,0xec,0xec,0xf8],
        0x63 => [0xeb,0xcd,0xcc,0xe8,0xcb,0xca,0xc9,0xc8,0xc7,0xc6,0xc5,0xc4,0xdf,0xc3,0xc2,0xdc],
        0x68 => [0x98,0x97,0x96,0x95,0x94,0x93,0x92,0x91,0x90,0x8f,0x8e,0x8d,0x8c,0x8b,0x8a,0xdc],
        _=>return None,
    })
}

pub fn matches(map:&str, bank:&str, x:i32,y:i32,id:u16,glyph:u16)->bool {
    map==ROOM && bank=="cave"
        && SITES.iter().any(|s|s.id==id && s.block==[x.div_euclid(4),y.div_euclid(4)])
        && signature(id).is_some_and(|v|v[(y.rem_euclid(4)*4+x.rem_euclid(4)) as usize]==glyph)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_real_inlays_and_exposed_lanterns_keep_native_source() {
        assert_eq!(SITES.iter().filter(|s|s.kind==Kind::Ore).count(),2);
        assert_eq!(SITES.iter().filter(|s|s.kind==Kind::Lantern).count(),5);
        for site in SITES {
            for (i,g) in signature(site.id).unwrap().into_iter().enumerate() {
                let x=site.block[0]*4+i as i32%4;
                let y=site.block[1]*4+i as i32/4;
                assert!(matches(ROOM,"cave",x,y,site.id,g));
                assert!(!matches(ROOM,"cave",x,y,site.id,0x16));
                assert!(!matches("MnR10CaveB1F","cave",x,y,site.id,g));
                assert!(!matches(ROOM,"cave",x+128,y,site.id,g));
            }
        }
    }
}

