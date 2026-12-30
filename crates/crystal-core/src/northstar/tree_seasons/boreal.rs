//! Original Boreal regional native painter species, shared by the exact
//! Bemidji private e3 woodland's projected modern front-half roots.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum BorealTree{Tamarack,Aspen,Birch,Cedar,Spruce,WhitePine,Fir,JackPine}
pub fn boreal_tree(pick:usize,broad:u32)->BorealTree {
    use BorealTree::*;
    if broad<2&&pick<5{[Tamarack,Aspen,Birch,Tamarack,Cedar][pick]}
    else{[Spruce,WhitePine,Tamarack,Fir,Cedar,JackPine,Spruce,WhitePine,Cedar][pick%9]}
}
fn hash(x:i32,y:i32)->u32 {
    let mut h=(x as u32).wrapping_mul(0x85eb_ca6b)^(y as u32).wrapping_mul(0xc2b2_ae35)^0x7149_c1bf;
    h^=h>>16;h=h.wrapping_mul(0x7feb_352d);h^=h>>15;h=h.wrapping_mul(0x846c_a68b);h^(h>>16)
}
fn salt(map_family:&str)->i32{(map_family.bytes().fold(2166136261u32,|a,b|(a^u32::from(b)).wrapping_mul(16777619))%4093)as i32}
// Actual native 24x24 city private e3..e8 05 complete all-WALL crown.
#[rustfmt::skip]
const BEMIDJI:[u32;24]=[
0xffefff,0xffafff,0xfc0e03,0xfc0c8b,0xfc0c8b,0xfc0c03,0xffec83,0xfce403,
0xcce003,0xcc019b,0x8e6003,0xce619b,0x0,0xc00007,0x7,0xf07,
0x2f0f,0xf0f,0x30f,0xf,0x607,0x27ff,0x2fff,0x6fff,
];
// Exact private all-WALL crown recipes 8c/8d/96/98/99/9a/9f/a2 on
// the two east Route14 source maps. Native projection proves complete
// drawings and aliases them to Johto05, not a new map/collision owner.
#[rustfmt::skip]
const EAST_NORTH:[u32;24]=[
0xffff,0xffff,0xf9ff,0xc17f,0xc0bf,0x8018,0x8000,0x8000,
0x8040,0x8123,0xc117,0xe127,0x8606,0x0,0x8037,0x9017,
0xf000,0xf001,0xf401,0xfe00,0xfe01,0xfde1,0xf803,0xf803,
];
#[rustfmt::skip]
const EAST_SOUTH:[u32;8]=[0x8003,0x8001,0x8081,0x8001,0x8001,0xc001,0x8201,0xffff];

// Rainy River Icefields: exact private 49/4a/56..59/5b/5c native
// complete all-WALL crowns authenticated by classic late-thaw signatures.
// Actual clear tree bank is mixed Boreal, not permanent winter needles;
// lake, shoreline ice spikes, grass and warming hut are not included.
#[rustfmt::skip]
const RAINY_RIVER:[u32;24]=[
0xffffffff,0xcf9ffef9,0x81076029,0xc0070d09,0xca00002d,0x8a2b8029,0x98038021,0xd82c0023,
0xc12c000b,0xc060000f,0xe10001e7,0xe4600183,0xe1000783,0xe0000703,0xc0003703,0xc4002007,
0xc001c5c7,0xe001d007,0xe0001807,0xe00670a3,0xe83cf03b,0xefc1fe23,0x41ff0f,0xffffffff,
];

// Use the same full, all-WALL native crowns as the authored shore bank.
// Exclude mixed rock/forest cells and every trail, grass and shore tile.
const ELY_PASS: [[u8; 39]; 38] =
    include!("../../../../../planning/minnesota/regions/arrowhead/ely.rs");

// Route1 Driftless source: eight exact all-WALL private native 9d..9f/
// c8..cb crown recipes (a5/a6/b0..b5), earlier southern style 0.
#[rustfmt::skip]
const DRIFTLESS:[u32;20]=[
0xffffffff,0xfffffe07,0xffffe183,0xfffb4001,0xfff88001,0xd2d00003,0xc8400087,0x80400007,
0x80400043,0xb0400041,0xb0838029,0x80044051,0x3000800,0xe30c616b,0xf80e8067,0xf001401f,
0xf8210001,0xf0018001,0xe300e001,0xfffffc01,
];

// Route18's paired lake-edge sheets use the same earlier southern style 2
// for exact original b3/b4/b5/c5/c8..cf full-WALL f0..fe crown recipes.
// Water, buoy, walkable stone lips and mixed shore foliage are excluded.
#[rustfmt::skip]
const MILLE_WEST:[u32;44]=[
0xffffffff,0x7c3ffa39,0x3807a013,0x30040003,0x120109,0x400,0x1c01,0x3000001b,
0x1000080b,0x13,0x11,0x13,0x17,0x87,0xd,0x1,0x40000005,0x1,0x3,0x3,0x0,0x0,0x0,0x0,
0x1,0x1,0x1,0x1,0x1,0x28003,0x86007,0x18400f,0x8010001f,0x4001f,0x1000f,0x7,0xc0000007,0xf,0x3f,0xff,0x7ff,0xf801ffff,0xf1e3c78f,0xffffffff,
];
#[rustfmt::skip]
const MILLE_EAST:[u32;44]=[
0xff,0x85,0x80,0x80,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
0x80,0x80,0x80,0x80,0x80,0x80,0x80,0x80,0x81,0x83,0x82,0x80,0x80,0xc0,0xe0,0xf8,0xff,0xff,0xf8,0xff,
];

// Three Bluff Trail sections: actual complete all-WALL private crown
// recipes in mn_outdoor_headwaters_stairs and mn_headwaters, all f0..fe.
// Their earlier classic southern painter uses style 1, not regional River.
#[rustfmt::skip]
const BLUFF_NORTH:[u32;24]=[
0xf3fefff,0x3e2fe7,0x3c0383,0x300101,0xe788001,0x811e801,0x800ec11,0x8048381,
0x818443,0xd18427,0x118005,0x10038011,0x1e180019,0x1c20000f,0xfc6000df,0xf820401f,
0xe008e01f,0xc10a000f,0xc302f81f,0xc100f01f,0xc000f81f,0xe0303f7f,0xf87fbb7f,0xffff807f,
];
#[rustfmt::skip]
const BLUFF_MIDDLE:[u32;24]=[
0xffffbfff,0xfffcbfff,0xfcf000ff,0xfc10003f,0xd003002f,0xc000001f,0x813c001f,0x80c0000f,
0x81c00091,0x83d82015,0xc1d8001d,0xe1900c11,0xf0080017,0xf0000011,0xf8000015,0xfc01003d,
0xfe000631,0x30000b1,0x390105,0x180305,0x3bd707,0x7,0x5fff7ff,0xffff7ff,
];
#[rustfmt::skip]
const BLUFF_SOUTH:[u32;8]=[0xfffe7ff,0x81403ff,0x80022ff,0x80000f7,0xff3e000,0xe01fd,0x7f,0xfe0f47f];

// Connected Pine and Lakes routes use the same earlier classic style-2
// crown family on actual f0..fe full-WALL source recipes, adjacent to
// preserved rail, cliff, lake and undergrowth plots.
#[rustfmt::skip]
const PINES_NORTH:[u32;24]=[
0xff9fffff,0xc381d81f,0xe380c00f,0xfb100007,0xf8080207,0xf0b80007,0xe0040007,0xc5c0088f,
0x8dcc7f6f,0xc48c003f,0xcdcc003f,0x85140c3f,0x840c043f,0x844c0007,0xc4000007,0xc0000007,
0xe3800000,0x80002000,0xd7820000,0xd3820000,0xd1800000,0xfc000000,0xfce00000,0xfde00001,
];
#[rustfmt::skip]
const PINES_SOUTH:[u32;20]=[
0xdd600001,0xc0080009,0xe1380007,0xe33803f9,0xe3381845,0xa2180001,0x80080001,0xc30c0001,
0xc2080001,0xc0000001,0xdce80013,0xf0680001,0xc05c0001,0x80382803,0xc0183807,0xc018382f,0xe018380f,0xf038383f,0xf878303f,0xfff83eff,
];
#[rustfmt::skip]
const LAKES_NORTH:[u32;24]=[
0xfffffbff,0xa701f383,0x96013201,0xd4000001,0xc0580001,0x97ff0061,0xb4000021,0xa4000003,
0xfc0000e7,0x80000e9f,0x80000e87,0x80000c07,0x800e81,0xe91,0x28018f1,0x821,0x809,0x9,0x9,0xc01,0x80b,0xb,0x300000f7,0x300000ff,
];
#[rustfmt::skip]
const LAKES_SOUTH:[u32;24]=[
0x30ff,0x301f,0x3033,0x3021,0x30c1,0x83,0xc07,0x18000c03,0x1,0x11,0x1,0xc01,0xc01,0x1,0x1c41,0x1,
0xf8001c01,0xf803a001,0xf8030001,0xf8022001,0xffe86001,0xffe3f003,0xfff7f21f,0xfffffbff,
];

// Headwaters uses the earlier southern stand painter (style 2), NOT the
// regional Boreal salt. Preserve that precise source-defined family choice.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum HeadwatersTree{Birch,Oak,Maple,WhitePine,Spruce,Fir}
#[rustfmt::skip]
const HEADWATERS_NW:[u32;24]=[
0xffffefff,0xe0206fdf,0xc003081f,0x8803f803,0x3f003,0x38000007,0x38000007,0xf80c0007,
0xf80c0007,0xb0000007,0x20000007,0x7,0x7,0x7,0x100003,0x100007,0x7,0x1,0x1,0x1,0x601,0x80f01,0xfa0c3fa1,0xfe0fffff,
];
#[rustfmt::skip]
const HEADWATERS_SW:[u32;24]=[
0xfe007fff,0xb80007f9,0xb800034f,0x6800000b,0x1e409,0x12007,0x1c007,0x10cef,
0x1d83,0x2dfb,0x1df3,0x1dff,0x5ff,0x21bf,0x713f,0x79ff,0xcb0,0x30190,0x30000,0x100000,0x180026,0x7ff107ee,0x7fff07be,0x0,
];
#[rustfmt::skip]
const HEADWATERS_NE:[u32;24]=[
0xff,0xdf,0x87,0x85,0x84,0x88,0x80,0x8f,0x8f,0xcf,0xee,0xe4,0xe0,0xc0,0x88,0x88,0x88,0x80,0x80,0x84,0x90,0xc1,0xe1,0xff,
];
#[rustfmt::skip]
const HEADWATERS_SE:[u32;24]=[
0xff,0xab,0xc5,0x88,0x83,0x80,0x80,0x80,0xe0,0xe0,0xe0,0xe0,0xe0,0xc0,0xc0,0x0,0x0,0x0,0x0,0x0,0x6,0x2,0x2,0x0,
];
fn southern_variation(x:i32,y:i32)->usize{
    let n=(x as u32).wrapping_mul(0x9e37_79b9)^(y as u32).wrapping_mul(0x85eb_ca6b);
    ((n^(n>>16)).wrapping_mul(0x7feb_352d)>>16)as usize
}
pub fn headwaters_kind(col:i32,row:i32)->HeadwatersTree{ southern_kind(col,row,2) }
fn southern_kind(col:i32,row:i32,style:u8)->HeadwatersTree{
    use HeadwatersTree::*;
    let local=southern_variation(col,row);
    let stand=southern_variation(col.div_euclid(5),row.div_euclid(6));
    let broad=match style{0=>stand%8<3,1=>stand%5==1,_=>stand%7==1};
    if broad&&local%5!=0 {
        if local%4==0{Birch}else if local%2==0{Oak}else{Maple}
    }else{[WhitePine,Spruce,Fir][local%3]}
}
pub fn headwaters_half(map:&str,p:[i32;2])->Option<HeadwatersTree>{
    if p[0]%2!=0||p[1]%4!=0{return None;}
    let(width,rows,chart,style):(i32,&[u32],[i32;2],u8)=match map{
        "MnR01C00R00"=>(32,&DRIFTLESS,[0,0],0),
        "MnR18C00R00"=>(32,&MILLE_WEST,[0,0],2),"MnR18C01R00"=>(8,&MILLE_EAST,[128,0],2),
        "MnR05C00R00"=>(32,&BLUFF_NORTH,[0,0],1),"MnR05C00R01"=>(32,&BLUFF_MIDDLE,[0,96],1),
        "MnR05C00R02"=>(32,&BLUFF_SOUTH,[0,192],1),
        "MnR06C00R00"=>(32,&PINES_NORTH,[0,0],2),"MnR06C00R01"=>(32,&PINES_SOUTH,[0,96],2),
        "MnR07C00R00"=>(32,&LAKES_NORTH,[0,0],2),"MnR07C00R01"=>(32,&LAKES_SOUTH,[0,96],2),
        "MnR08C00R00"=>(32,&HEADWATERS_NW,[0,0],2),"MnR08C00R01"=>(32,&HEADWATERS_SW,[0,96],2),
        "MnR08C01R00"=>(8,&HEADWATERS_NE,[128,0],2),"MnR08C01R01"=>(8,&HEADWATERS_SE,[128,96],2),
        _=>return None,
    };
    let(x,y)=(p[0].div_euclid(4),p[1].div_euclid(4));
    if (0..width).contains(&x)&&(0..rows.len()as i32).contains(&y)&&rows[y as usize]&(1<<x)==0{return None;}
    Some(southern_kind((p[0]+chart[0]).div_euclid(2),(p[1]+chart[1]).div_euclid(2)+1,style))
}

// West Itasca Trail native late-thaw full crown recipes. All 18 exact
// originals are authenticated by the classic private donor hash and roles.
#[rustfmt::skip]
const ITASCA_WEST_NORTH:[u32;24]=[
0xfffe0000,0xfe3e7ffe,0xfe3e0fee,0xfe3e0906,0xfe3e0002,0x300e6002,0x700e1002,0x70020006,
0x30020006,0xe0020006,0xf802030e,0xf8000072,0xf83f1d00,0x7e0f2326,0x3e080246,0x70394046,
0x763c600e,0x863c400e,0xc01a000a,0x20,0x8c380034,0xfc79c000,0xfc79c03a,0xfc780000,
];
#[rustfmt::skip]
const ITASCA_WEST_SOUTH:[u32;8]=[
0xfc780000,0xfe3f0010,0xfe3e0000,0xfe3e0000,0xfe360000,0xfe3e0040,0xfe1e1de0,0xfffe0000,
];

// Iron Descent west: exact all-WALL 8a/ae/ee/f0/fb/fe original
// complete private crowns, covered by the classic thaw-bank tree glyph run.
#[rustfmt::skip]
const IRON_DESCENT:[u32;20]=[
0xffffffff,0xe1ffc41f,0xe1ffc09f,0xe1e0002f,0xe1200000,0xc1200040,0x1200400,0x180000b,
0x3,0x1,0x1,0xe000001,0xe000001,0x6000001,0xe000007,0xe000007,0x387f,0x1e003f,0x1f013f,0x1fffff,
];

// East Tamarack native thaw-bank crowns: exact existing stock aliases
// 8a/b3 plus fifteen complete c1..df packed crown recipes. The classic
// late-thaw painter authenticates the native glyph signatures before drawing.
#[rustfmt::skip]
const TAMARACK_EAST_NORTH:[u32;24]=[
0x3ffff,0x7e07f800,0x7e07f800,0x7e07f800,0x7001f800,0x7001e000,0x4001e000,0x40000000,
0x78000000,0x6800001c,0x63000002,0x63600006,0x23003c02,0x3002000,0x2382000,0x3a0000,
0x7a0180,0x100,0x0,0x20000,0x40020000,0x63023003,0x63023003,0x230e7,
];
#[rustfmt::skip]
const TAMARACK_EAST_SOUTH:[u32;8]=[
0x238e7,0x25e30c3,0x431e1001,0x231e0001,0x621e3001,0x621e3801,0x67de3e01,0x3ffff,
];

// Native west Tamarack Trail complete private all-WALL crowns:
// 90/91/9e..a3 with every glyph in the classic d4..df/ec..f7 tree run.
#[rustfmt::skip]
const TAMARACK_NORTH:[u32;24]=[
0xffffffff,0x1fc01ff9,0x1fc01ff9,0x1fc01ff9,0x7c007f9,0x7c00781,0x7000001,0x7000001,
0x1,0x3,0x3,0x3,0xf,0x6007,0x3,0xfe4e1,0x89085,0x304a7,0xa0003,0x8000f,0x2000000d,0xc0000001,0xdf080000,0xff080001,
];
#[rustfmt::skip]
const TAMARACK_SOUTH:[u32;8]=[
0xff080001,0xff0f78bb,0xff080001,0xfe080001,0xfe0c0001,0xfe0c0001,0xfe0e9fc1,0xffffffff,
];

// Iron Range: all four connected native sheets. Exact private complete
// WALL recipes 91/92/a5..aa, using only original cf..de crown glyphs.
#[rustfmt::skip]
const IRON_NW:[u32;24]=[
0xffffffff,0xfffc7cff,0xffdd707f,0xfc0e003f,0xa00e001f,0xe000f,0xc2007,0xc2387,
0x1c3807,0x63807,0x3080f,0x30803,0xc20c01,0xc20443,0x420443,0x400441,
0x438461,0x18441,0x18c43,0x38f43,0x38703,0x3e3,0xc58ae3,0xdd8a43,
];
#[rustfmt::skip]
const IRON_SW:[u32;12]=[
0xff0d8801,0x4098600,0x40807af,0x40004af,0x384004a3,0xff000e03,
0xe00e0e01,0xc0078c01,0x80078e01,0xc00ffc01,0xc00ff803,0xffffffff,
];
#[rustfmt::skip]
const IRON_NE:[u32;24]=[
0xffffffff,0x8007ffff,0x800fffff,0x801f7fff,0x8070ffff,0x8000ff10,0x8080c710,0x8080c410,
0xc060c41f,0xe03e041f,0xe03c8460,0x6cb587e0,0x8800c00,0x80787800,0x80000000,0x82000000,
0x87000040,0xc1818040,0xe0090040,0xf0000040,0xf8406c58,0xf8402ee8,0xf9e06e60,0xffffe000,
];
#[rustfmt::skip]
const IRON_SE:[u32;12]=[
0xffffcc7f,0xffff007f,0xfeff8030,0xfc1e0070,0xf0080000,0xe0000005,
0xf1800003,0xe0038003,0xf0018003,0xf801e007,0xfd83f007,0xffffffff,
];

// Exact Gunflint native complete WALL recipes 5a/5b/6d..72:
// all 16 glyphs lie in the original private ca..d9 crown run.
#[rustfmt::skip]
const GUNFLINT_NORTH:[u32;24]=[
0xffffffff,0xfbffffff,0xfc3ffcc7,0xfc07e087,0xf800c087,0xc000c107,0xc000c11f,0xc001013f,
0xc000017f,0xc000087f,0xf0002e7f,0xe080000f,0xc00001cf,0x800001c1,0x94000000,0x8c000309,
0x8c000001,0x84018041,0xc0000041,0xe00bed81,0xe80c21ff,0xf821807f,0xf87da03f,0xe07c001f,
];
#[rustfmt::skip]
const GUNFLINT_SOUTH:[u32;8]=[
0xc020001f,0xcc0c001f,0x843f0023,0x19900c1,0xbb808001,0xff018001,0xff91fe01,0xffffffff,
];

// Actual Route17 private complete border-pines source families.
// Native projection already proves the source bank and complete original
// drawing before converting the geometry donor to Johto05. These exact
// masks exclude every mixed rock, winter ice marker, path, grass and water.
// The middle map's separate 9c..a9 source Crown blocks are NOT admitted by
// the classic regional tree predicate; keep that authored family separate.
#[rustfmt::skip]
const BORDER_NORTH:[u32;24]=[
0xfffbffff,0xfcfbfc07,0xfc3b9c03,0xfc220007,0xfc810007,0xf3008003,0xc020000f,0xc2602003,
0x87fa0001,0x83cb03c1,0xc0000061,0xc0782021,0xc0382001,0x82002003,0x8010000b,0xc010000f,
0xecf80e0f,0xfe08070f,0xffec071f,0xff470787,0xffef8707,0xffeac107,0xfe20000f,0xfe2fffdf,
];
#[rustfmt::skip]
const BORDER_CENTRAL:[u32;24]=[
0xfe2fdf4f,0xfe0bc82f,0xfc00482b,0xfc07400b,0xfc000009,0xfc000089,0xf80800b1,0xf8b802f1,
0xf1fb00e1,0xf1c30041,0xf08b8023,0xe12a0007,0x2020187,0x61a018f,0x1a008f,0x2051f,
0x83f,0x7f,0x3e0,0x6e0,0x0,0x0,0x0,0x0,
];
#[rustfmt::skip]
const BORDER_SOUTH:[u32;8]=[
0xfffe0fff,0xfffe7283,0xf2500001,0xc0006001,0xc0006101,0xe0006301,0xe58007c3,0xfffeffff,
];

// The separate native 9c..a9 spruce/rounded cedar donor is NOT altered
// by classic regional ink. Its actual source pixels visibly retain
// needles in both clear and snowy art. These exact middle-map half masks
// distinguish the eight full-WALL recipes:
// 5d/6d/70/71 = left pointed spruce, right rounded cedar;
// 5e/6b/6c/6f = two pointed spruce. Shifted rows carry the same crown
// contours one 8px row down, not a different species.
#[rustfmt::skip]
const ALT_SPRUCE:[u64;24]=[
0,0,0,0,0,0,0,0,0,0,0,0,
0x5740000000000000,0xfd40000000000000,0xfd5fc00000000000,0xff775f0000000000,
0xfc00400000000000,0xfcf44dc000000000,0xfcc403f55000015f,0x7cc4f3fd5cc0015f,
0x5c0403f55030057f,0xf4c5ff577000075f,0xfff57f5ff40007ff,0xfff57dfffc0007ff,
];
#[rustfmt::skip]
const ALT_CEDAR:[u64;24]=[
0,0,0,0,0,0,0,0,0,0,0,0,
0xa880000000000000,0x280000000000000,0x2a0000000000000,0x88a00000000000,
0x800000000000,0x8820000000000,0x8000aa00002a0,0x80080002a00002a0,
0xa008000aa0000a80,0x80a00a8800008a0,0xa80a008000800,0xa820000000800,
];

pub fn alternate_crown(map:&str,p:[i32;2])->Option<BorealTree>{
    if map!="MnR17C00R01"||!(0..128).contains(&p[0])||!(0..96).contains(&p[1])
        ||p[0]%2!=0||p[1]%4!=0{return None;}
    let bit=1u64<<(p[0]/2);
    let row=(p[1]/4)as usize;
    if ALT_SPRUCE[row]&bit!=0 {Some(BorealTree::Spruce)}
    else if ALT_CEDAR[row]&bit!=0{Some(BorealTree::Cedar)}
    else{None}
}

pub fn half_at(map:&str,p:[i32;2])->Option<BorealTree>{
    if let Some(tree)=alternate_crown(map,p){return Some(tree);}
    if p[0].rem_euclid(2)!=0||p[1].rem_euclid(4)!=0{return None;}
    let (width,rows,chart,map_family):(i32,&[u32],[i32;2],&str)=match map{
        "MnRainyRiverIcefields"=>(32,&RAINY_RIVER,[0,0],"MnRainyRiverIcefields"),
        "MnElyShorePass" => {
            let block=ELY_PASS.get(p[1].div_euclid(4) as usize)
                .and_then(|row|row.get(p[0].div_euclid(4) as usize));
            if block.is_some_and(|&b| !matches!(b, 0x8f|0x90|0xa2..=0xa7)) {return None;}
            (0,&[],[0,0],"MnElyShorePass")
        },
        "MnBemidji"=>(24,&BEMIDJI,[0,0],"MnBemidji"),
        "MnR10C00R00"=>(32,&IRON_DESCENT,[0,0],"MnR10"),
        "MnR20C01R00"=>(32,&TAMARACK_EAST_NORTH,[128,0],"MnR20"),
        "MnR20C01R01"=>(32,&TAMARACK_EAST_SOUTH,[128,96],"MnR20"),
        "MnR20C00R00"=>(32,&TAMARACK_NORTH,[0,0],"MnR20"),
        "MnR20C00R01"=>(32,&TAMARACK_SOUTH,[0,96],"MnR20"),
        "MnR09C00R00"=>(32,&IRON_NW,[0,0],"MnR09"),
        "MnR09C00R01"=>(32,&IRON_SW,[0,96],"MnR09"),
        "MnR09C01R00"=>(32,&IRON_NE,[128,0],"MnR09"),
        "MnR09C01R01"=>(32,&IRON_SE,[128,96],"MnR09"),
        "MnR12C00R00"=>(32,&GUNFLINT_NORTH,[0,0],"MnR12"),
        "MnR12C00R01"=>(32,&GUNFLINT_SOUTH,[0,96],"MnR12"),
        "MnR14C00R00"=>(32,&ITASCA_WEST_NORTH,[0,0],"MnR14"),
        "MnR14C00R01"=>(32,&ITASCA_WEST_SOUTH,[0,96],"MnR14"),
        "MnR14C01R00"=>(16,&EAST_NORTH,[128,0],"MnR14"),
        "MnR14C01R01"=>(16,&EAST_SOUTH,[128,96],"MnR14"),
        "MnR17C00R00"=>(32,&BORDER_NORTH,[0,0],"MnR17"),
        "MnR17C00R01"=>(32,&BORDER_CENTRAL,[0,96],"MnR17"),
        "MnR17C00R02"=>(32,&BORDER_SOUTH,[0,192],"MnR17"),
        _=>return None,
    };
    let(x,y)=(p[0].div_euclid(4),p[1].div_euclid(4));
    if (0..width).contains(&x)&&(0..rows.len()as i32).contains(&y)&&rows[y as usize]&(1<<x)==0{return None;}
    // Classic regional canopies hash the continuous map-chart coordinate
    // in 16px movement squares, not a restarted seed at the map boundary.
    let(col,row)=((p[0]+chart[0]).div_euclid(2),(p[1]+chart[1]).div_euclid(2)+1);
    let salt=salt(map_family);
    Some(boreal_tree((hash(col+salt,row-salt)%9)as usize,hash(col.div_euclid(5)+salt,row.div_euclid(6)-salt)%7))
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn rainy_river_actual_late_thaw_crowns_keep_native_boreal_species(){
    let mut count=0;
    for y in 0..24{for x in 0..32{for side in [0,2]{
        let p=[x*4+side,y*4];let owned=RAINY_RIVER[y as usize]&(1<<x)!=0;
        let (col,row)=(p[0]/2,p[1]/2+1);let s=salt("MnRainyRiverIcefields");
        let expected=owned.then(||boreal_tree((hash(col+s,row-s)%9)as usize,hash(col.div_euclid(5)+s,row.div_euclid(6)-s)%7));
        assert_eq!(half_at("MnRainyRiverIcefields",p),expected);count+=usize::from(owned);
    }}}
    assert_eq!(count,622);
    assert!(half_at("MnRainyRiverWarmingHut",[0,0]).is_none());
 }

 #[test]fn route18_complete_riparian_crowns_match_original_paired_chart(){
    let mut counts=[0;2];
    for(i,map,w,rows,x_offset)in[(0,"MnR18C00R00",32,&MILLE_WEST,0),(1,"MnR18C01R00",8,&MILLE_EAST,128)]{
        for y in 0..44{for x in 0..w{for side in [0,2]{
            let p=[x*4+side,y*4];let owned=rows[y as usize]&(1<<x)!=0;
            let expected=owned.then(||headwaters_kind((p[0]+x_offset)/2,p[1]/2+1));
            assert_eq!(headwaters_half(map,p),expected);counts[i]+=usize::from(owned);
        }}}
    }
    assert_eq!(counts,[538,138]);
    assert_eq!(headwaters_half("MnR18C00R00",[128,0]),headwaters_half("MnR18C01R00",[0,0]));
    assert!(headwaters_half("MnMilleLacs",[0,0]).is_none());
 }

 #[test]fn pines_and_lakes_actual_source_crown_halves_keep_southern_style_two_and_joins(){
    let mut counts=[0;4];
    for(i,map,rows,y_offset)in[(0,"MnR06C00R00",&PINES_NORTH[..],0),(1,"MnR06C00R01",&PINES_SOUTH[..],96),
        (2,"MnR07C00R00",&LAKES_NORTH[..],0),(3,"MnR07C00R01",&LAKES_SOUTH[..],96)]{
        for y in 0..rows.len()as i32{for x in 0..32{for side in [0,2]{
            let p=[x*4+side,y*4];let owned=rows[y as usize]&(1<<x)!=0;
            let expected=owned.then(||headwaters_kind(p[0]/2,(p[1]+y_offset)/2+1));
            assert_eq!(headwaters_half(map,p),expected);counts[i]+=usize::from(owned);
        }}}
    }
    assert_eq!(counts,[506,410,378,376]);
    assert_eq!(headwaters_half("MnR06C00R00",[124,96]),headwaters_half("MnR06C00R01",[124,0]));
    assert_eq!(headwaters_half("MnR07C00R00",[0,96]),headwaters_half("MnR07C00R01",[0,0]));
 }

 #[test]fn driftless_native_private_crowns_match_original_southern_style_zero(){
    let mut count=0;let mut different=0;
    for y in 0..20{for x in 0..32{for side in [0,2]{
        let p=[x*4+side,y*4];let owned=DRIFTLESS[y as usize]&(1<<x)!=0;
        let(col,row)=(p[0]/2,p[1]/2+1);
        let expected=owned.then(||southern_kind(col,row,0));
        assert_eq!(headwaters_half("MnR01C00R00",p),expected);count+=usize::from(owned);
        if let Some(kind)=expected{different+=usize::from(kind!=headwaters_kind(col,row));}
    }}}
    assert_eq!(count,504);assert!(different>50);
    assert!(headwaters_half("MnR01Cave1F",[0,0]).is_none());
 }

 #[test]fn bluff_three_native_sheets_keep_original_southern_style_one(){
    let mut counts=[0;3];let mut different=0;
    for(i,map,rows,y_offset)in[(0,"MnR05C00R00",&BLUFF_NORTH[..],0),(1,"MnR05C00R01",&BLUFF_MIDDLE[..],96),(2,"MnR05C00R02",&BLUFF_SOUTH[..],192)]{
        for y in 0..rows.len()as i32{for x in 0..32{for side in [0,2]{
            let p=[x*4+side,y*4];let owned=rows[y as usize]&(1<<x)!=0;
            let (col,row)=(p[0]/2,(p[1]+y_offset)/2+1);
            let expected=owned.then(||southern_kind(col,row,1));
            assert_eq!(headwaters_half(map,p),expected);counts[i]+=usize::from(owned);
            if let Some(kind)=expected{different+=usize::from(kind!=headwaters_kind(col,row));}
        }}}
    }
    assert_eq!(counts,[570,600,216]);assert!(different>50);
    assert_eq!(headwaters_half("MnR05C00R00",[0,96]),headwaters_half("MnR05C00R01",[0,0]));
    assert_eq!(headwaters_half("MnR05C00R01",[0,96]),headwaters_half("MnR05C00R02",[0,0]));
 }

 #[test]fn ely_pass_private_crowns_use_its_own_boreal_source_not_shore_route_hash(){
    let mut count=0;
    for y in 0..38{for x in 0..39{for side in [0,2]{
        let p=[x*4+side,y*4];let owned=matches!(ELY_PASS[y as usize][x as usize],0x8f|0x90|0xa2..=0xa7);
        let (col,row)=(p[0]/2,p[1]/2+1);let s=salt("MnElyShorePass");
        let expected=owned.then(||boreal_tree((hash(col+s,row-s)%9)as usize,hash(col.div_euclid(5)+s,row.div_euclid(6)-s)%7));
        assert_eq!(half_at("MnElyShorePass",p),expected);count+=usize::from(owned);
    }}}
    assert_eq!(count,920);
 }

 #[test]fn headwaters_all_four_sheets_match_southern_style_two_source_chart(){
    let mut counts=[0;4];
    let mut kinds=[0;6];
    for(i,map,width,rows,chart)in[(0,"MnR08C00R00",32,&HEADWATERS_NW,[0,0]),(1,"MnR08C00R01",32,&HEADWATERS_SW,[0,96]),
        (2,"MnR08C01R00",8,&HEADWATERS_NE,[128,0]),(3,"MnR08C01R01",8,&HEADWATERS_SE,[128,96])]{
        for y in 0..24{for x in 0..width{for side in [0,2]{
            let p=[x*4+side,y*4];let owned=rows[y as usize]&(1<<x)!=0;
            let(col,row)=((p[0]+chart[0])/2,(p[1]+chart[1])/2+1);
            let expected=owned.then(||headwaters_kind(col,row));
            assert_eq!(headwaters_half(map,p),expected);
            if let Some(kind)=expected{counts[i]+=1;kinds[kind as usize]+=1;}
        }}}
    }
    assert_eq!(counts,[388,450,170,96]);
    assert!(kinds.iter().all(|n|*n>0),"{kinds:?}");
    assert_eq!(headwaters_half("MnR08C00R00",[128,0]),headwaters_half("MnR08C01R00",[0,0]));
    assert_eq!(headwaters_half("MnR08C00R00",[0,96]),headwaters_half("MnR08C00R01",[0,0]));
 }

 #[test]fn west_itasca_thaw_crowns_match_original_boreal_chart_across_east_sheet(){
    let mut counts=[0;2];
    for (i,map,rows,offset) in [(0,"MnR14C00R00",&ITASCA_WEST_NORTH[..],0),(1,"MnR14C00R01",&ITASCA_WEST_SOUTH[..],96)]{
        for y in 0..rows.len()as i32{for x in 0..32{for side in [0,2]{
            let p=[x*4+side,y*4];let owned=rows[y as usize]&(1<<x)!=0;
            let (col,row)=(p[0]/2,(p[1]+offset)/2+1);let s=salt("MnR14");
            let expected=owned.then(||boreal_tree((hash(col+s,row-s)%9)as usize,hash(col.div_euclid(5)+s,row.div_euclid(6)-s)%7));
            assert_eq!(half_at(map,p),expected);counts[i]+=usize::from(owned);
        }}}
    }
    assert_eq!(counts,[558,210]);
    assert_eq!(half_at("MnR14C00R00",[128,0]),half_at("MnR14C01R00",[0,0]));
    assert_eq!(half_at("MnR14C00R00",[124,96]),half_at("MnR14C00R01",[124,0]));
 }

 #[test]fn east_tamarack_thaw_native_crowns_share_the_west_boreal_chart(){
    let mut counts=[0;2];
    for (i,map,rows,offset) in [(0,"MnR20C01R00",&TAMARACK_EAST_NORTH[..],0),(1,"MnR20C01R01",&TAMARACK_EAST_SOUTH[..],96)]{
        for y in 0..rows.len()as i32{for x in 0..32{for side in [0,2]{
            let p=[x*4+side,y*4];let owned=rows[y as usize]&(1<<x)!=0;
            let (col,row)=((p[0]+128)/2,(p[1]+offset)/2+1);let s=salt("MnR20");
            let expected=owned.then(||boreal_tree((hash(col+s,row-s)%9)as usize,hash(col.div_euclid(5)+s,row.div_euclid(6)-s)%7));
            assert_eq!(half_at(map,p),expected);counts[i]+=usize::from(owned);
        }}}
    }
    assert_eq!(counts,[326,190]);
    assert_eq!(half_at("MnR20C00R00",[128,0]),half_at("MnR20C01R00",[0,0]));
    assert_eq!(half_at("MnR20C01R00",[0,96]),half_at("MnR20C01R01",[0,0]));
 }

 #[test]fn iron_descent_complete_thaw_crowns_match_native_boreal_chart(){
    let mut count=0;
    for y in 0..20{for x in 0..32{for side in [0,2]{
        let p=[x*4+side,y*4];let owned=IRON_DESCENT[y as usize]&(1<<x)!=0;
        let (col,row)=(p[0]/2,p[1]/2+1);let s=salt("MnR10");
        let expected=owned.then(||boreal_tree((hash(col+s,row-s)%9)as usize,hash(col.div_euclid(5)+s,row.div_euclid(6)-s)%7));
        assert_eq!(half_at("MnR10C00R00",p),expected);count+=usize::from(owned);
    }}}
    assert_eq!(count,364);
    assert!(half_at("MnR10C01R00",[0,0]).is_none());
    assert!(half_at("MnR10Cave1F",[0,0]).is_none());
 }

 #[test]fn west_tamarack_trail_matches_native_boreal_chart(){
    let mut counts=[0;2];
    for (i,map,rows,offset) in [(0,"MnR20C00R00",&TAMARACK_NORTH[..],0),(1,"MnR20C00R01",&TAMARACK_SOUTH[..],96)]{
        for y in 0..rows.len()as i32{for x in 0..32{for side in [0,2]{
            let p=[x*4+side,y*4];let owned=rows[y as usize]&(1<<x)!=0;
            let (col,row)=(p[0]/2,(p[1]+offset)/2+1);let s=salt("MnR20");
            let expected=owned.then(||boreal_tree((hash(col+s,row-s)%9)as usize,hash(col.div_euclid(5)+s,row.div_euclid(6)-s)%7));
            assert_eq!(half_at(map,p),expected);counts[i]+=usize::from(owned);
        }}}
    }
    assert_eq!(counts,[392,244]);
    assert_eq!(half_at("MnR20C00R00",[124,96]),half_at("MnR20C00R01",[124,0]));
    assert!(half_at("MnR20C01R00",[124,0]).is_none());
    assert!(half_at("MnR20Cave1F",[0,0]).is_none());
 }

 #[test]fn iron_range_four_private_sheets_retain_original_boreal_chart(){
    let mut counts=[0;4];
    for (i,map,rows,chart) in [(0,"MnR09C00R00",&IRON_NW[..],[0,0]),(1,"MnR09C00R01",&IRON_SW[..],[0,96]),
        (2,"MnR09C01R00",&IRON_NE[..],[128,0]),(3,"MnR09C01R01",&IRON_SE[..],[128,96])]{
        for y in 0..rows.len()as i32{for x in 0..32{for side in [0,2]{
            let p=[x*4+side,y*4];let owned=rows[y as usize]&(1<<x)!=0;
            let(col,row)=((p[0]+chart[0])/2,(p[1]+chart[1])/2+1);let s=salt("MnR09");
            let expected=owned.then(||boreal_tree((hash(col+s,row-s)%9)as usize,hash(col.div_euclid(5)+s,row.div_euclid(6)-s)%7));
            assert_eq!(half_at(map,p),expected);counts[i]+=usize::from(owned);
        }}}
    }
    assert_eq!(counts,[502,294,584,352]);
    assert_eq!(half_at("MnR09C00R00",[128,0]),half_at("MnR09C01R00",[0,0]));
    assert_eq!(half_at("MnR09C01R00",[0,96]),half_at("MnR09C01R01",[0,0]));
    assert!(half_at("MnR09Cave1F",[0,0]).is_none());
 }

 #[test]fn gunflint_private_crowns_match_original_continuous_boreal_chart(){
    let mut counts=[0;2];
    for (i,map,rows,offset) in [(0,"MnR12C00R00",&GUNFLINT_NORTH[..],0),(1,"MnR12C00R01",&GUNFLINT_SOUTH[..],96)]{
        for y in 0..rows.len()as i32{for x in 0..32{for side in [0,2]{
            let p=[x*4+side,y*4];
            let owned=rows[y as usize]&(1<<x)!=0;
            let (col,row)=(p[0]/2,(p[1]+offset)/2+1);let s=salt("MnR12");
            let expected=owned.then(||boreal_tree((hash(col+s,row-s)%9)as usize,hash(col.div_euclid(5)+s,row.div_euclid(6)-s)%7));
            assert_eq!(half_at(map,p),expected);
            counts[i]+=usize::from(owned);
        }}}
    }
    assert_eq!(counts,[598,218]);
    assert_eq!(half_at("MnR12C00R00",[0,96]),half_at("MnR12C00R01",[0,0]));
    assert!(half_at("MnR12Cave1F",[0,0]).is_none());
 }

 #[test]fn original_alternate_border_crown_source_stays_evergreen_and_disjoint(){
    let mut count=[0;2];
    for (row,(s,c)) in ALT_SPRUCE.into_iter().zip(ALT_CEDAR).enumerate(){
        assert_eq!(s&c,0);
        for x in 0..64{
            let p=[x*2,row as i32*4];let bit=1u64<<x;
            let expected=if s&bit!=0{count[0]+=1;Some(BorealTree::Spruce)}else if c&bit!=0{count[1]+=1;Some(BorealTree::Cedar)}else{None};
            assert_eq!(alternate_crown("MnR17C00R01",p),expected);
            if let Some(t)=expected{
                assert_eq!(half_at("MnR17C00R01",p),Some(t));
                assert_eq!(BORDER_CENTRAL[row]&(1<<(x/2)),0);
            }
        }
    }
    assert_eq!(count,[281,65]);
    assert!(alternate_crown("MnR17C00R02",[0,0]).is_none());
 }
 #[test]fn route17_private_border_pines_preserve_boreal_front_anchors_in_all_connected_sections(){
    let mut counts=[0;3];
    for (i,map,rows,chart_y) in [(0,"MnR17C00R00",&BORDER_NORTH[..],0),
        (1,"MnR17C00R01",&BORDER_CENTRAL[..],96),(2,"MnR17C00R02",&BORDER_SOUTH[..],192)] {
        for y in 0..rows.len()as i32{for x in 0..32{for side in [0,2]{
            let p=[x*4+side,y*4];
            if alternate_crown(map,p).is_some(){assert_eq!(rows[y as usize]&(1<<x),0);continue;}
            if let Some(tree)=half_at(map,p){
                assert_ne!(rows[y as usize]&(1<<x),0);
                let(col,row)=(p[0]/2,(p[1]+chart_y)/2+1);let salt=salt("MnR17");
                assert_eq!(tree,boreal_tree((hash(col+salt,row-salt)%9)as usize,hash(col.div_euclid(5)+salt,row.div_euclid(6)-salt)%7));
                counts[i]+=1;
            }else{assert_eq!(rows[y as usize]&(1<<x),0);}
        }}}
    }
    assert_eq!(counts,[660,432,240]);
    assert_eq!(half_at("MnR17C00R00",[0,96]),half_at("MnR17C00R01",[0,0]));
    assert_eq!(half_at("MnR17C00R01",[0,96]),half_at("MnR17C00R02",[0,0]));
    assert!(half_at("MnR17Cave1F",[0,0]).is_none());
    // Actual middle map's alternate region is not the shared painter.
    assert_eq!(half_at("MnR17C00R01",[0,92]),Some(BorealTree::Spruce));
 }
 #[test]fn route14_east_private_tree_receipts_keep_continuous_chart_and_real_owners(){
    let mut counts=[0;2];
    for (i,map,rows,chart_y) in [(0,"MnR14C01R00",&EAST_NORTH[..],0),(1,"MnR14C01R01",&EAST_SOUTH[..],96)]{
        for y in 0..rows.len()as i32{for x in 0..16{for side in [0,2]{
            let p=[x*4+side,y*4];
            if let Some(tree)=half_at(map,p) {
                assert_ne!(rows[y as usize]&(1<<x),0);
                let (col,row)=((p[0]+128)/2,(p[1]+chart_y)/2+1);let s=salt("MnR14");
                assert_eq!(tree,boreal_tree((hash(col+s,row-s)%9)as usize,hash(col.div_euclid(5)+s,row.div_euclid(6)-s)%7));
                counts[i]+=1;
            }else{assert_eq!(rows[y as usize]&(1<<x),0);}
        }}}
    }
    assert_eq!(counts,[328,68]);
    // The true 05 forest border continues with identical chart seed.
    assert_eq!(half_at("MnR14C01R00",[0,96]),half_at("MnR14C01R01",[0,0]));
    assert!(half_at("MnR14C00R00",[0,0]).is_none());
 }
 #[test]fn actual_bemidji_stock_crown_front_matches_original_boreal_species(){
    let mut counts=[0;8];
    for y in 0..24{for x in 0..24{for side in [0,2]{
        if let Some(kind)=half_at("MnBemidji",[x*4+side,y*4]){
            assert_ne!(BEMIDJI[y as usize]&(1<<x),0);counts[kind as usize]+=1;
        }else{assert_eq!(BEMIDJI[y as usize]&(1<<x),0);}
    }}}
    assert_eq!(counts.iter().sum::<usize>(),488);
    assert!(counts.iter().all(|n|*n>0),"{counts:?}");
    assert!(half_at("MnBemidjiNorthwoods",[0,0]).is_none());
    assert!(half_at("MnBemidji",[1,0]).is_none());
    use BorealTree::*;
    for broad in 0..7{for pick in 0..9{
        assert_eq!(boreal_tree(pick,broad),if broad<2&&pick<5{[Tamarack,Aspen,Birch,Tamarack,Cedar][pick]}else{[Spruce,WhitePine,Tamarack,Fir,Cedar,JackPine,Spruce,WhitePine,Cedar][pick]});
    }}
 }
}
