//! Grand Rapids historic logging museum, source-exact rear title/windows
//! and secondary gallery exhibits. The two existing imported quest models
//! are preserved without touching their geometry, labels or event hooks.
use super::super::*;
use super::Kind;
const DARK:Paint=[0.18,0.19,0.16];const STONE:Paint=[0.56,0.58,0.49];
const SAND:Paint=[0.77,0.76,0.59];const CREAM:Paint=[0.89,0.85,0.64];
const OAK:Paint=[0.39,0.27,0.14];const WOOD:Paint=[0.64,0.45,0.24];
const BLUE:Paint=[0.13,0.38,0.52];const CYAN:Paint=[0.57,0.77,0.79];
const GOLD:Paint=[0.75,0.58,0.26];const PAPER:Paint=[0.91,0.86,0.65];
const RED:Paint=[0.52,0.21,0.18];const GREEN:Paint=[0.28,0.43,0.24];
const STEEL:Paint=[0.31,0.38,0.40];
pub(super) fn rear_role(x:usize,z:usize)->Option<u8> {(x<14&&z<2).then_some(b'W')}
fn rear(k:&mut Kit<'_>,x:usize,z:usize) {
    if z==1 {
        k.block([0.,16.,0.,0.95,0.,16.],DARK);
        k.block([0.,16.,0.95,7.5,0.,15.6],STONE);
        for y in [2.1,4.5,6.7] {k.block([0.,16.,y,y+0.35,15.6,15.97],SAND);}
        k.block([0.,16.,7.5,8.24,0.,16.],if (1..=4).contains(&x)||(9..=12).contains(&x){CREAM}else{SAND});
        return;
    }
    // Gallery stone courses and timber cap rather than repeating cabin
    // decoration; lower course remains visible as a source sill.
    k.block([0.,16.,0.,1.05,7.0,15.6],DARK);
    k.block([0.,16.,1.05,27.15,8.0,14.5],STONE);
    for i in 0..8 {
        let y=1.1+i as f32*3.2;
        k.block([0.02,15.98,y,y+3.02,14.5,15.0],if i%2==0{SAND}else{[0.68,0.67,0.54]});
        k.block([0.03,15.97,y+2.95,y+3.13,15.0,15.08],DARK);
        for bx in if i%2==0{[4.0,12.0]}else{[1.0,9.0]} {
            k.block([bx,bx+0.12,y+0.05,y+2.93,15.0,15.08],STONE);
        }
    }
    k.block([0.,16.,27.15,27.70,7.8,15.3],OAK);
    k.block([0.,16.,27.70,28.15,7.6,15.55],GOLD);
    match x {
        1|4|9|12=>curtain(k,x==1||x==9),
        2|3|10|11=>pane(k,x==2||x==10),
        5..=8=>title(k,x),
        _=>{},
    }
}
fn curtain(k:&mut Kit<'_>,left:bool) {
    let (l,r)=if left{(8.1,15.45)}else{(0.55,7.9)};
    k.block([l-0.35,r+0.35,24.8,25.4,15.08,15.9],OAK);
    for i in 0..4 {
        let a=l+i as f32*(r-l)/4.;let b=a+(r-l)/4.;
        let e=if left{0.31*i as f32}else{0.31*(3-i)as f32};
        let c=if i%2==0{CYAN}else{BLUE};
        k.face([[a,24.8,15.75],[a+e,14.6,15.95],[b-e*0.2,14.6,15.95],[b,24.8,15.75]],c);
        k.face([[a+e,14.6,15.95],[a,10.4,15.78],[b,10.4,15.78],[b-e*0.2,14.6,15.95]],c);
    }
    k.block([l+0.14,r-0.14,14.22,14.95,15.52,15.95],CREAM);
}
fn pane(k:&mut Kit<'_>,left:bool) {
    k.block([0.2,15.8,10.0,25.0,14.93,15.16],DARK);
    k.block([1.0,15.0,10.78,24.24,15.16,15.28],CYAN);
    k.block([1.,15.,10.78,14.25,15.28,15.36],BLUE);
    for x in [0.35,14.75] {k.block([x,x+0.9,10.0,25.0,15.25,15.85],OAK);}
    for y in [10.0,24.15] {k.block([0.22,15.78,y,y+0.85,15.24,15.87],CREAM);}
    k.block([7.7,8.3,10.78,24.24,15.28,15.68],GOLD);
    let x=if left{4.8}else{11.0};
    for (y,w) in [(14.8,2.1),(16.55,1.62),(18.3,1.02)] {
        k.face([[x-w,y,15.37],[x+w,y,15.37],[x,y+3.0,15.37],[x,y+3.0,15.37]],BLUE);
    }
    for (x,y) in [(2.7,12.4),(10.1,13.2)] {k.block([x,x+2.0,y,y+0.16,15.37,15.42],CREAM);}
}
const TIMBER:[[u8;7];6]=[
 [0b11111,0b00100,0b00100,0b00100,0b00100,0b00100,0b00100],
 [0b11111,0b00100,0b00100,0b00100,0b00100,0b00100,0b11111],
 [0b10001,0b11011,0b10101,0b10101,0b10001,0b10001,0b10001],
 [0b11110,0b10001,0b10001,0b11110,0b10001,0b10001,0b11110],
 [0b11111,0b10000,0b10000,0b11110,0b10000,0b10000,0b11111],
 [0b11110,0b10001,0b10001,0b11110,0b10100,0b10010,0b10001],
];
fn title(k:&mut Kit<'_>,x:usize) {
    k.block([0.,16.,14.55,24.9,15.07,15.27],[0.24,0.17,0.09]);
    k.block([0.,16.,14.55,15.2,15.27,15.8],GOLD);
    k.block([0.,16.,24.25,24.9,15.27,15.8],GOLD);
    if x==5{k.block([0.,0.73,14.55,24.9,15.27,15.8],GOLD);}
    if x==8{k.block([15.27,16.,14.55,24.9,15.27,15.8],GOLD);}
    // Original actual TIMBER title spans four native tiles; authentic
    // brass glyphs remain geometrically divided along those source cells.
    for (i,l) in TIMBER.iter().enumerate() {for (y,row) in l.iter().enumerate(){for col in 0..5 {
        let gx=14+i*6+col;
        if gx/16!=x-5||row&(1<<(4-col))==0{continue;}
        let (lx,ly)=((gx%16)as f32,22.8-y as f32);
        k.block([lx+0.035,lx+0.965,ly,ly+0.91,15.31,15.59],CREAM);
    }}}
}
pub(super) fn back_wall(k:&mut Kit<'_>,role:u8)->bool {
    let p=&plans()[k.plot.plan];
    if p.map!="MnGrandRapidsLoggingMuseum"||p.width!=14||p.height!=12{return false;}
    let (x,z)=(k.plot.x,k.plot.z);
    if rear_role(x,z)!=Some(role)||p.cell(x,z)!=Some((0x0a,role)){return false;}
    let start=k.mesh.solid.positions.len();rear(k,x,z);
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);true
}
pub(super) fn floor(k:&mut Kit<'_>) {
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,0.08,0.,16.],DARK);
    for z in 0..2 {for x in 0..2 {
        let (x,z)=(x as f32*8.,z as f32*8.);
        k.block([x+0.06,x+7.94,0.08,0.13,z+0.06,z+7.94],if (k.plot.x+k.plot.z)%2==0{CREAM}else{SAND});
    }}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
fn archive(k:&mut Kit<'_>) {
    // Source museum's archive shelves, historic guide volumes and
    // rolled archive scrolls with exposed spines.
    k.block([0.85,15.15,0.13,0.85,0.75,14.8],DARK);
    k.block([0.9,15.1,0.85,17.2,1.0,2.0],OAK);
    for x in [0.9,14.2] {k.block([x,x+0.9,0.85,17.2,2.0,14.8],OAK);}
    for i in 0..3 {
        let y=0.85+i as f32*5.08;
        k.block([0.85,15.15,y,y+0.55,1.1,14.7],WOOD);
        for j in 0..7 {
            let x=1.65+j as f32*1.63;
            let (w,h)=(1.25+0.11*((i+j)%3)as f32,2.9+0.42*((i+j*2)%4)as f32);
            let colors=[RED,BLUE,GREEN,OAK,GOLD];
            let c=colors[(i+j)%colors.len()];
            k.block([x,x+w,y+0.55,y+0.55+h,5.1,13.5],c);
            k.block([x+0.08,x+w-0.08,y+0.85,y+1.12,13.5,13.63],GOLD);
            k.block([x+0.08,x+w-0.08,y+h+0.12,y+h+0.28,13.5,13.63],PAPER);
        }
    }
    k.block([0.65,15.35,17.2,17.72,0.85,15.0],WOOD);
    k.ring([5.5,7.0],&[(1.2,17.72,OAK),(1.3,18.0,PAPER),(1.26,19.9,PAPER),(0.95,20.15,OAK),(0.02,20.17,OAK)]);
    k.block([8.45,13.3,17.72,18.12,4.2,11.4],RED);
    k.block([8.65,13.1,18.12,18.26,4.4,11.2],PAPER);
}
fn table(k:&mut Kit<'_>,h:f32) {
    for x in [0.8,14.0] {for z in [1.4,13.2] {k.block([x,x+1.15,0.13,h-0.36,z,z+1.16],OAK);}}
    k.block([0.5,15.5,h-0.55,h,0.65,15.35],WOOD);
    k.block([1.0,15.0,h-1.4,h-0.62,13.9,15.0],OAK);
}
fn map_stand(k:&mut Kit<'_>) {
    table(k,5.9);
    let h=|z:f32|12.6-(z-2.0)*6.3/12.0;
    let p=|x:f32,z:f32,d:f32|[x,h(z)+d,z];
    k.face([p(0.8,14.,0.),p(15.2,14.,0.),p(15.2,2.,0.),p(0.8,2.,0.)],OAK);
    k.face([p(1.55,13.3,0.05),p(14.45,13.3,0.05),p(14.45,2.7,0.05),p(1.55,2.7,0.05)],PAPER);
    // Actual map case depicts a river. Broad curved course is a physical
    // inlay; old logging route marked by distinct golden trail points.
    let line:[[f32;2];7]=[[4.1,3.2],[5.25,5.0],[7.8,6.1],[9.2,7.6],[7.75,9.1],[5.9,10.7],[7.0,12.7]];
    for w in line.windows(2) {
        let ([a,b],[c,d])=(w[0],w[1]);
        k.face([p(a-0.55,b,0.08),p(c-0.55,d,0.08),p(c+0.55,d,0.08),p(a+0.55,b,0.08)],BLUE);
    }
    for (x,z) in [(5.1,3.9),(6.1,5.6),(8.8,6.9),(8.8,8.7),(7.3,10.0),(6.75,11.2)] {
        k.face([p(x-0.15,z+0.20,0.10),p(x+0.15,z+0.20,0.10),p(x+0.15,z-0.20,0.10),p(x-0.15,z-0.20,0.10)],GOLD);
    }
    k.block([0.65,15.35,12.6,12.95,1.6,2.25],WOOD);
}
fn catalogue(k:&mut Kit<'_>) {
    table(k,6.4);
    // Existing catalogue desk source includes map, glass, quill, camera.
    k.block([1.5,7.4,6.4,6.66,2.05,9.65],PAPER);
    for (x,z,w) in [(2.2,4.0,1.8),(4.7,6.5,1.35)] {k.block([x,x+w,6.66,6.72,z,z+1.55],BLUE);}
    k.ring([10.8,5.8],&[(1.22,6.4,OAK),(1.36,6.72,GOLD),(1.05,7.08,CYAN),(0.02,7.12,CYAN)]);
    k.block([11.7,13.9,6.45,6.75,7.2,7.6],WOOD);
    k.ring([3.65,12.1],&[(0.61,6.4,DARK),(0.75,6.65,BLUE),(0.72,8.05,BLUE),(0.5,8.2,DARK),(0.02,8.25,DARK)]);
    k.block([3.55,3.75,8.25,10.55,12.0,12.2],WOOD);
    k.block([3.40,3.90,9.75,10.75,11.9,12.3],PAPER);
    k.block([9.0,14.05,6.4,8.9,10.2,14.0],DARK);
    k.block([9.2,13.85,8.9,9.15,10.4,13.8],STEEL);
    // Small lens housing protrudes into the actor-facing side.
    k.block([10.35,12.7,7.05,8.5,14.0,14.78],STEEL);
    k.block([10.7,12.35,7.32,8.23,14.78,15.02],BLUE);
}
fn seats(k:&mut Kit<'_>) {
    for x in [4.0,12.0] {
        for dx in [-2.2,2.2] {for z in [2.45,13.1] {k.block([x+dx-0.38,x+dx+0.38,0.13,4.3,z-0.65,z+0.65],OAK);}}
        k.block([x-3.0,x+3.0,4.1,5.05,1.6,14.5],WOOD);
        k.block([x-2.75,x+2.75,5.05,6.14,2.05,13.95],BLUE);
        k.block([x-2.36,x+2.36,6.14,6.30,2.45,13.55],CYAN);
    }
}
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if plans()[k.plot.plan].map!="MnGrandRapidsLoggingMuseum"{return false;}
    let start=k.mesh.solid.positions.len();
    match kind {Kind::MuseumArchive=>archive(k),Kind::MuseumMap=>map_stand(k),Kind::MuseumCatalogue=>catalogue(k),Kind::MuseumSeats=>seats(k),_=>return false}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);true
}
