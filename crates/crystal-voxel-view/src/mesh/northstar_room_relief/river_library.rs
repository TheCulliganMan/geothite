//! Grand Rapids library, authenticated rear reading title, timber wall
//! courses and actual shelf/reader lots. Keep the existing RiverArchive
//! exhibit model entirely untouched.
use super::super::*;
use super::Kind;
const DARK:Paint=[0.13,0.09,0.06];const OAK:Paint=[0.48,0.30,0.17];
const HONEY:Paint=[0.68,0.48,0.28];const PALE:Paint=[0.88,0.79,0.57];
const GREEN:Paint=[0.35,0.53,0.23];const DEEPGREEN:Paint=[0.16,0.30,0.15];
const GLASS:Paint=[0.60,0.79,0.76];const BLUE:Paint=[0.20,0.45,0.58];
const PAPER:Paint=[0.89,0.85,0.68];const RED:Paint=[0.54,0.20,0.17];
const GOLD:Paint=[0.81,0.66,0.27];
pub(super) fn shell_role(x:usize,z:usize)->Option<(u16,u8)> {
    if x>=10||z>=10{return None;}
    if z<2 {return Some((0x0a,if (1..=4).contains(&x){b'W'}else{b'S'}));}
    if z>=8 {return (!(4..=5).contains(&x)).then_some((0x0a,b'S'));}
    if x==0 {Some((0x06,b'S'))}
    else if x==9 {Some((0x07,b'S'))}
    else {None}
}
fn shell(k:&mut Kit<'_>,x:usize,z:usize) {
    if z>=8 || (z>=2&&(x==0||x==9)) {
        // Original side/front role S comes from the source solid border,
        // not an actual bookshelf. Make a low cutaway structural rail.
        k.block([0.,16.,0.,0.78,0.,16.],DARK);
        // Visible blocked wooden plinth across the original source
        // footprint, narrow physical wall above (rather than a table-wide cap).
        k.block([0.,16.,0.78,1.2,0.,16.],HONEY);
        if z>=8 {
            for n in [2.,6.,10.,14.] {k.block([0.,16.,1.2,1.30,n,n+0.18],OAK);}
            if z==9 {
                k.block([0.,16.,1.3,3.05,9.0,15.8],OAK);
                k.block([0.,16.,3.05,3.4,8.75,16.],HONEY);
                k.block([0.,16.,2.0,2.27,8.75,9.0],PALE);
            }
        } else {
            let (l,r)=if x==0{(0.,6.5)}else{(9.5,16.)};
            k.block([l,r,1.2,5.95,0.,16.],OAK);
            k.block([l,r,5.95,6.6,0.,16.],HONEY);
            for y in [1.5,3.15,4.8] {
                if x==0 {k.block([6.5,6.78,y,y+0.27,0.,16.],HONEY);}
                else {k.block([9.22,9.5,y,y+0.27,0.,16.],HONEY);}
            }
        }
        return;
    }
    if z==1 {
        k.block([0.,16.,0.,1.05,0.,16.],DARK);
        k.block([0.,16.,1.05,7.5,0.,15.65],OAK);
        for y in [2.15,4.5,6.75] {k.block([0.,16.,y,y+0.38,15.65,15.98],HONEY);}
        k.block([0.,16.,7.5,8.2,0.,16.],if (1..=4).contains(&x){PALE}else{HONEY});
        return;
    }
    k.block([0.,16.,0.,1.0,7.0,15.6],DARK);
    k.block([0.,16.,1.0,27.0,8.0,14.5],OAK);
    for i in 0..10 {
        let y=1.0+i as f32*2.6;
        k.block([0.03,15.97,y,y+2.38,14.5,15.0],if i%2==0{HONEY}else{[0.59,0.37,0.19]});
        k.block([0.05,15.95,y+2.12,y+2.30,15.0,15.08],PALE);
    }
    k.block([0.,16.,27.,27.65,7.7,15.2],DARK);
    k.block([0.,16.,27.65,28.1,7.5,15.35],HONEY);
    match x {
        1|4=>curtain(k,x==1),
        2|3=>pane(k,x==2),
        6..=8=>reading_title(k,x),
        _=>{},
    }
}
fn curtain(k:&mut Kit<'_>,left:bool) {
    let (l,r)=if left{(7.9,15.45)}else{(0.55,8.1)};
    k.block([l-0.4,r+0.4,24.8,25.35,15.05,15.88],HONEY);
    for i in 0..4 {
        let a=l+i as f32*(r-l)/4.;let b=a+(r-l)/4.;
        let edge=if left{0.3*i as f32}else{0.3*(3-i)as f32};
        let color=if i%2==0{GREEN}else{DEEPGREEN};
        k.face([[a,24.8,15.75],[a+edge,14.6,15.95],[b-edge*0.2,14.6,15.95],[b,24.8,15.75]],color);
        k.face([[a+edge,14.6,15.95],[a,10.4,15.78],[b,10.4,15.78],[b-edge*0.2,14.6,15.95]],color);
    }
    k.block([l+0.2,r-0.2,14.25,15.05,15.55,15.95],PALE);
}
fn pane(k:&mut Kit<'_>,left:bool) {
    k.block([0.25,15.75,10.0,25.0,14.92,15.16],DARK);
    k.block([1.,15.,10.78,24.24,15.16,15.27],GLASS);
    for x in [0.35,14.75] {k.block([x,x+0.9,10.0,25.0,15.25,15.85],HONEY);}
    for y in [10.0,24.15] {k.block([0.25,15.75,y,y+0.85,15.24,15.87],PALE);}
    k.block([7.7,8.3,10.78,24.24,15.28,15.68],HONEY);
    k.block([1.0,15.0,10.78,14.25,15.28,15.36],BLUE);
    let x=if left{4.5}else{11.5};
    k.block([x-0.4,x+0.4,14.1,18.9,15.28,15.36],DEEPGREEN);
    for (y,w) in [(16.0,2.3),(17.8,1.65),(19.3,1.15)] {
        k.face([[x-w,y,15.37],[x+w,y,15.37],[x,y+3.1,15.37],[x,y+3.1,15.37]],DEEPGREEN);
    }
    for (x,y) in [(3.3,12.7),(10.4,13.2)] {k.block([x,x+2.1,y,y+0.17,15.37,15.41],PALE);}
}
const READING:[[u8;7];7]=[
 [0b11110,0b10001,0b10001,0b11110,0b10100,0b10010,0b10001], // R
 [0b11111,0b10000,0b10000,0b11110,0b10000,0b10000,0b11111], // E
 [0b01110,0b10001,0b10001,0b11111,0b10001,0b10001,0b10001], // A
 [0b11110,0b10001,0b10001,0b10001,0b10001,0b10001,0b11110], // D
 [0b11111,0b00100,0b00100,0b00100,0b00100,0b00100,0b11111], // I
 [0b10001,0b11001,0b10101,0b10011,0b10001,0b10001,0b10001], // N
 [0b01110,0b10001,0b10000,0b10111,0b10001,0b10001,0b01110], // G
];
fn reading_title(k:&mut Kit<'_>,x:usize) {
    k.block([0.,16.,15.2,24.5,15.07,15.27],DEEPGREEN);
    k.block([0.,16.,15.2,15.85,15.27,15.8],GOLD);
    k.block([0.,16.,23.85,24.5,15.27,15.8],GOLD);
    if x==6{k.block([0.,0.68,15.2,24.5,15.27,15.8],GOLD);}
    if x==8{k.block([15.32,16.,15.2,24.5,15.27,15.8],GOLD);}
    // Actual native READING sign, extruded small lettering individually
    // within the original three 16px authored wall tiles.
    for (i,letter) in READING.iter().enumerate() {
        for (y,row) in letter.iter().enumerate(){for col in 0..5 {
            let gx=3+i*6+col;
            if gx/16!=x-6 || row&(1<<(4-col))==0 {continue;}
            let (lx,ly)=((gx%16)as f32,22.75-y as f32);
            k.block([lx+0.08,lx+0.88,ly,ly+0.78,15.3,15.53],PALE);
        }}
    }
}
pub(super) fn wall(k:&mut Kit<'_>,role:u8)->bool {
    let p=&plans()[k.plot.plan];
    if p.map!="MnGrandRapidsRiverLibrary" || p.width!=10 || p.height!=10{return false;}
    let (x,z)=(k.plot.x,k.plot.z);
    let Some((block,r))=shell_role(x,z) else{return false;};
    if r!=role || p.cell(x,z)!=Some((block,role)){return false;}
    let start=k.mesh.solid.positions.len();shell(k,x,z);
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
pub(super) fn floor(k:&mut Kit<'_>) {
    let start=k.mesh.solid.positions.len();
    // Herringbone-style thin wood course under exact original furniture.
    k.block([0.,16.,0.,0.08,0.,16.],DARK);
    for z in 0..4 {for x in 0..2 {
        let xx=x as f32*8.+if z%2==0{0.0}else{0.2};
        let zz=z as f32*4.;
        k.block([xx+0.08,(xx+7.92).min(15.94),0.08,0.13,zz+0.08,zz+3.92],if (x+z)%2==0{PALE}else{HONEY});
    }}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
fn book_bank(k:&mut Kit<'_>,wide:bool) {
    let h=if wide{17.2}else{15.3};
    k.block([0.85,15.15,0.13,0.82,0.75,14.8],DARK);
    k.block([0.9,15.1,0.82,h,1.0,2.0],OAK);
    for x in [0.9,14.2] {k.block([x,x+0.9,0.82,h,2.0,14.8],OAK);}
    if wide {k.block([7.65,8.15,0.82,h,2.0,14.8],OAK);}
    let step=if wide{5.08}else{4.5};
    for i in 0..3 {
        let y=0.82+i as f32*step;
        k.block([0.85,15.15,y,y+0.55,1.1,14.7],HONEY);
        // Uneven colors and book heights: a real readable collection,
        // with separate volume spines rather than one pixel stamp.
        let colors=[RED,BLUE,GREEN,OAK,GOLD,DEEPGREEN];
        let mut x=1.45;
        for j in 0..8 {
            if wide && (7.4..8.4).contains(&x) {x=8.55;}
            let w=[1.0,1.5,1.15,1.32][(i+j)%4];
            if x+w>14.0 {break;}
            let bh=2.6+((i*3+j)%4)as f32*0.42;
            let c=colors[(i*2+j)%colors.len()];
            k.block([x,x+w,y+0.55,y+0.55+bh,5.0,13.35],c);
            k.block([x+0.09,x+w-0.09,y+0.8,y+0.98,13.35,13.56],GOLD);
            k.block([x+0.09,x+w-0.09,y+0.55+bh-0.35,y+0.55+bh-0.18,13.35,13.50],PALE);
            x+=w+0.15;
        }
    }
    k.block([0.65,15.35,h,h+0.52,0.8,15.0],HONEY);
    // The rear source ledger sits atop its actual shelf/desk lot.
    if wide {
        k.block([8.15,12.95,h+0.52,h+0.88,3.1,9.8],RED);
        k.block([8.4,12.7,h+0.88,h+1.0,3.3,9.6],PAPER);
        k.block([10.5,10.66,h+1.,h+1.08,3.45,9.45],DARK);
    }
}
fn stools(k:&mut Kit<'_>) {
    // Original two adjacent lakeSeat source tiles, one individual low
    // cushion per tile; the following row remains native walkable floor.
    for x in [4.0,12.0] {
        for dx in [-2.2,2.2] {for z in [2.4,13.0] {
            k.block([x+dx-0.38,x+dx+0.38,0.13,4.35,z-0.66,z+0.66],OAK);
        }}
        k.block([x-3.0,x+3.0,4.1,5.0,1.5,14.5],HONEY);
        k.block([x-2.75,x+2.75,5.0,6.1,2.05,13.95],GREEN);
        k.block([x-2.35,x+2.35,6.1,6.27,2.45,13.55],PALE);
    }
}
fn desk(k:&mut Kit<'_>) {
    for x in [0.8,14.0] {for z in [1.55,13.3] {k.block([x,x+1.15,0.13,6.15,z,z+1.2],OAK);}}
    k.block([0.6,15.4,5.9,6.5,0.8,15.2],HONEY);
    k.block([10.1,14.65,2.5,5.9,2.0,14.7],OAK);
    k.block([10.35,14.4,3.0,5.35,14.7,14.95],HONEY);
    k.block([11.6,13.0,4.05,4.34,14.95,15.16],GOLD);
    // Actual native reading map, open book, folded cloth and pen.
    k.block([1.4,7.2,6.5,6.66,2.1,9.9],PAPER);
    for (x,z) in [(3.0,4.2),(4.5,6.55)] {k.block([x,x+1.25,6.66,6.73,z,z+1.85],BLUE);}
    k.block([1.65,6.95,6.66,6.73,7.35,7.48],GREEN);
    k.block([8.1,14.15,6.5,6.8,2.35,8.75],RED);
    k.block([8.35,13.9,6.8,7.04,2.6,8.5],PAPER);
    k.block([11.05,11.19,7.04,7.12,2.7,8.4],DARK);
    for x in [8.9,11.7] {for z in [3.8,5.2,6.6] {k.block([x,x+1.65,7.04,7.09,z,z+0.10],DARK);}}
    k.ring([4.7,12.4],&[(0.54,6.5,DARK),(0.62,6.65,BLUE),(0.62,7.85,BLUE),(0.45,7.99,DARK),(0.01,8.0,DARK)]);
    k.block([4.6,4.8,8.0,10.08,12.3,12.5],OAK);
    k.block([4.45,4.95,9.25,10.3,12.27,12.53],PALE);
    k.block([9.1,13.6,6.5,6.93,11.0,14.1],GREEN);
    k.block([9.3,13.4,6.93,7.0,13.5,13.72],PALE);
}
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if plans()[k.plot.plan].map!="MnGrandRapidsRiverLibrary" {return false;}
    let start=k.mesh.solid.positions.len();
    match kind {Kind::LibraryRearBooks=>book_bank(k,true),Kind::LibrarySideBooks=>book_bank(k,false),Kind::LibraryStools=>stools(k),Kind::LibraryReadingDesk=>desk(k),_=>return false}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
