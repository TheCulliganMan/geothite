//! Falls Border Café: actual 2D range, drinks, checkout, rolls display,
//! booth and tea board, plus two windows and native CAFE title.
use super::super::*;
use super::Kind;
const DARK:Paint=[0.16,0.08,0.055];const WOOD:Paint=[0.46,0.24,0.12];
const HONEY:Paint=[0.74,0.48,0.25];const PALE:Paint=[0.92,0.78,0.57];
const RED:Paint=[0.66,0.17,0.15];const LIGHTRED:Paint=[0.86,0.34,0.25];
const STEEL:Paint=[0.36,0.43,0.47];const IRON:Paint=[0.14,0.19,0.24];
const WHITE:Paint=[0.92,0.90,0.78];const GOLD:Paint=[0.82,0.57,0.23];
const GLASS:Paint=[0.58,0.80,0.84];const BLUE:Paint=[0.22,0.48,0.67];
const DOUGH:Paint=[0.90,0.62,0.30];const CRUST:Paint=[0.63,0.34,0.11];
pub(super) fn rear_role(x:usize,z:usize)->Option<u8> {
    (x<12&&z<2).then_some(b'W')
}
fn rear(k:&mut Kit<'_>,x:usize,z:usize) {
    if z==1 {
        k.block([0.,16.,0.,1.05,0.,16.],DARK);
        k.block([0.,16.,1.05,7.5,0.,15.65],RED);
        for y in [2.15,4.5,6.75] {k.block([0.,16.,y,y+0.38,15.65,15.98],HONEY);}
        k.block([0.,16.,7.5,8.2,0.,16.],if (1..=4).contains(&x)||(7..=10).contains(&x){PALE}else{HONEY});
        return;
    }
    // Café's own warm coral finish, thinner timber backing and original
    // specific window/title placements; only native two rear wall rows.
    k.block([0.,16.,0.,1.0,7.0,15.6],DARK);
    k.block([0.,16.,1.0,27.0,8.0,14.5],RED);
    for i in 0..10 {
        let y=1.0+i as f32*2.6;
        k.block([0.03,15.97,y,y+2.37,14.5,15.0],if i%2==0{PALE}else{HONEY});
        k.block([0.05,15.95,y+2.12,y+2.30,15.0,15.08],LIGHTRED);
    }
    k.block([0.,16.,27.,27.65,7.7,15.2],RED);
    k.block([0.,16.,27.65,28.1,7.5,15.35],HONEY);
    match x {
        1|4|7|10=>curtain(k,x==1||x==7),
        2|3|8|9=>pane(k,x==2||x==8),
        5|6=>cafe_title(k,x),
        _=>{},
    }
}
fn curtain(k:&mut Kit<'_>,left:bool) {
    let (l,r)=if left{(7.9,15.45)}else{(0.55,8.1)};
    k.block([l-0.4,r+0.4,24.8,25.35,15.05,15.88],HONEY);
    for i in 0..4 {
        let a=l+i as f32*(r-l)/4.;let b=a+(r-l)/4.;
        let e=if left{0.3*i as f32}else{0.3*(3-i)as f32};
        let c=if i%2==0{LIGHTRED}else{RED};
        k.face([[a,24.8,15.75],[a+e,14.6,15.95],[b-e*0.2,14.6,15.95],[b,24.8,15.75]],c);
        k.face([[a+e,14.6,15.95],[a,10.4,15.78],[b,10.4,15.78],[b-e*0.2,14.6,15.95]],c);
    }
    k.block([l+0.2,r-0.2,14.25,15.05,15.55,15.95],PALE);
}
fn pane(k:&mut Kit<'_>,left:bool) {
    k.block([0.25,15.75,10.0,25.0,14.92,15.16],DARK);
    k.block([1.,15.,10.78,24.24,15.16,15.27],GLASS);
    // Native bright lake-facing windows. Layered dark shore shapes
    // remain subtle details inside their physically recessed frame.
    k.block([1.0,15.0,10.78,14.25,15.28,15.36],BLUE);
    for x in [0.35,14.75] {k.block([x,x+0.9,10.0,25.0,15.25,15.85],HONEY);}
    for y in [10.0,24.15] {k.block([0.25,15.75,y,y+0.85,15.24,15.87],PALE);}
    k.block([7.7,8.3,10.78,24.24,15.28,15.68],HONEY);
    let x=if left{4.5}else{11.5};
    for (y,w) in [(14.6,2.1),(16.3,1.65),(18.0,1.0)] {
        k.face([[x-w,y,15.37],[x+w,y,15.37],[x,y+3.0,15.37],[x,y+3.0,15.37]],BLUE);
    }
    for (x,y) in [(3.3,12.7),(10.4,13.2)] {k.block([x,x+2.1,y,y+0.17,15.37,15.41],PALE);}
}
const CAFE:[[u8;7];4]=[
 [0b01111,0b10000,0b10000,0b10000,0b10000,0b10000,0b01111],
 [0b01110,0b10001,0b10001,0b11111,0b10001,0b10001,0b10001],
 [0b11111,0b10000,0b10000,0b11110,0b10000,0b10000,0b10000],
 [0b11111,0b10000,0b10000,0b11110,0b10000,0b10000,0b11111],
];
fn cafe_title(k:&mut Kit<'_>,x:usize) {
    k.block([0.,16.,14.3,24.8,15.07,15.28],RED);
    k.block([0.,16.,14.3,14.95,15.28,15.82],GOLD);
    k.block([0.,16.,24.15,24.8,15.28,15.82],GOLD);
    if x==5{k.block([0.,0.7,14.3,24.8,15.28,15.82],GOLD);}
    if x==6{k.block([15.3,16.,14.3,24.8,15.28,15.82],GOLD);}
    for (i,l) in CAFE.iter().enumerate() {for (y,row) in l.iter().enumerate(){for col in 0..5 {
        let gx=5+i*6+col;
        if gx/16!=x-5 || row&(1<<(4-col))==0{continue;}
        let (lx,ly)=((gx%16)as f32,22.4-y as f32);
        k.block([lx+0.06,lx+0.92,ly,ly+0.82,15.30,15.54],WHITE);
    }}}
}
pub(super) fn back_wall(k:&mut Kit<'_>,role:u8)->bool {
    let p=&plans()[k.plot.plan];
    if p.map!="MnInternationalFallsBorderCafe"||p.width!=12||p.height!=10{return false;}
    let (x,z)=(k.plot.x,k.plot.z);
    if rear_role(x,z)!=Some(role)||p.cell(x,z)!=Some((0x0a,role)){return false;}
    let start=k.mesh.solid.positions.len();
    rear(k,x,z);
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
pub(super) fn floor(k:&mut Kit<'_>) {
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,0.08,0.,16.],DARK);
    for x in 0..2 {for z in 0..2 {
        let (x,z)=(x as f32*8.,z as f32*8.);
        k.block([x+0.06,x+7.94,0.08,0.13,z+0.06,z+7.94],if (k.plot.x+k.plot.z)%2==0{PALE}else{[0.85,0.68,0.42]});
    }}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
fn counter(k:&mut Kit<'_>) {
    // Continuous 2x2 source kitchen cabinet section with actual front
    // door seams, not a generic stamped work table.
    k.block([0.4,15.6,0.13,7.0,1.0,14.6],WOOD);
    k.block([0.0,16.0,7.0,7.52,0.65,15.0],HONEY);
    for x in [1.0,8.15] {
        k.block([x,x+6.8,1.2,5.9,14.6,14.78],DARK);
        k.block([x+0.22,x+6.58,1.4,5.7,14.78,14.98],RED);
        k.block([x+2.5,x+4.2,4.5,4.82,14.98,15.22],GOLD);
    }
}
fn stove(k:&mut Kit<'_>) {
    // Cooker exactly matches the four source range quarters: two black
    // hob plates and physical oven door, knobs, handles and heater.
    k.block([0.75,15.25,0.13,8.15,1.1,14.72],STEEL);
    k.block([0.55,15.45,8.15,8.55,0.85,14.95],IRON);
    for x in [4.5,11.5] {
        k.ring([x,4.6],&[(2.28,8.55,STEEL),(2.38,8.71,IRON),(1.64,8.79,STEEL),(0.93,8.83,IRON),(0.02,8.84,IRON)]);
        k.ring([x,10.35],&[(1.83,8.55,STEEL),(1.96,8.71,IRON),(1.32,8.78,STEEL),(0.72,8.82,IRON),(0.01,8.83,IRON)]);
    }
    k.block([2.0,14.0,1.45,6.35,14.74,14.94],IRON);
    k.block([3.0,13.0,2.35,5.55,14.94,15.05],DARK);
    k.block([2.2,13.8,6.35,6.75,14.94,15.25],STEEL);
    for x in [3.0,6.35,9.7,13.0] {k.block([x-0.35,x+0.35,7.05,7.76,14.75,15.32],IRON);}
}
fn mug(k:&mut Kit<'_>,x:f32,z:f32,y:f32,c:Paint) {
    k.ring([x,z],&[(0.68,y,c),(0.81,y+0.16,c),(0.86,y+1.75,c),
        (0.76,y+1.9,WHITE),(0.61,y+1.89,IRON),(0.60,y+1.48,IRON),(0.02,y+1.38,IRON)]);
    k.block([x+0.69,x+1.18,y+0.55,y+1.42,z-0.20,z+0.24],c);
    k.block([x+0.95,x+1.15,y+0.75,y+1.22,z-0.10,z+0.12],WHITE);
}
fn drinks(k:&mut Kit<'_>) {
    counter(k);
    // Actual native mug/drinks lot contains stacked cups and distinctly
    // shaped bottles (four separate consumables still native stock).
    for (x,z,c) in [(2.7,4.3,WHITE),(5.0,4.3,LIGHTRED),(2.7,9.2,WHITE),(5.0,9.2,BLUE)] {mug(k,x,z,7.52,c);}
    for (x,z,col) in [(9.5,4.8,WHITE),(12.6,4.8,[0.67,0.26,0.19]),(9.5,10.5,GOLD),(12.6,10.5,BLUE)] {
        k.ring([x,z],&[(0.93,7.52,col),(1.05,7.7,col),(0.99,10.35,col),(0.56,10.95,col),(0.41,11.35,col),(0.51,11.5,GOLD),(0.01,11.52,GOLD)]);
        k.block([x-0.6,x+0.6,8.55,9.65,z+0.93,z+1.07],WHITE);
    }
}
fn checkout(k:&mut Kit<'_>) {
    counter(k);
    k.block([7.1,14.3,7.52,8.25,3.0,10.2],IRON);
    k.block([8.0,13.5,8.25,12.25,3.0,5.8],STEEL);
    k.block([8.3,13.2,8.7,11.85,5.8,5.97],IRON);
    k.block([8.7,12.8,9.15,11.4,5.97,6.08],BLUE);
    for x in [9.1,10.55,12.0] {k.block([x,x+0.65,9.6,9.84,6.08,6.12],GLASS);}
    for x in [8.0,9.3,10.6,11.9,13.2] {for z in [7.1,8.6] {
        k.block([x,x+0.64,8.25,8.42,z,z+0.73],WHITE);
    }}
    k.block([1.1,5.8,7.52,7.77,3.9,11.6],WOOD);
    k.block([1.3,5.6,7.77,7.94,4.1,11.4],WHITE);
    for z in [5.5,7.5,9.5] {k.block([1.8,5.1,7.94,7.98,z,z+0.10],IRON);}
}
fn bread(k:&mut Kit<'_>) {
    counter(k);
    // Warm bread display (actual Hot Rolls sign at this source lot).
    k.block([0.7,15.3,7.52,7.87,2.2,13.4],STEEL);
    k.block([1.1,14.9,7.87,8.14,2.6,13.0],PALE);
    for x in [0.75,14.85] {k.block([x,x+0.4,7.87,11.35,2.2,13.4],LIGHTRED);}
    k.block([1.15,14.85,11.15,11.5,2.2,2.65],STEEL);
    for x in [3.8,8.0,12.2] {for z in [5.0,10.3] {
        k.ring([x,z],&[(0.92,8.14,CRUST),(1.43,8.46,CRUST),(1.55,9.05,DOUGH),(1.22,9.65,DOUGH),(0.53,9.92,GOLD),(0.01,10.0,DOUGH)]);
        k.block([x-0.62,x+0.62,9.77,9.84,z-0.10,z+0.10],CRUST);
    }}
    k.block([0.75,15.25,7.87,8.28,13.0,13.55],STEEL);
}
fn dining_base(k:&mut Kit<'_>,h:f32) {
    for x in [1.0,13.65] {for z in [1.6,13.1] {k.block([x,x+1.25,0.13,h-0.35,z,z+1.2],WOOD);}}
    k.block([0.65,15.35,h-0.58,h,0.85,15.15],HONEY);
}
fn booth(k:&mut Kit<'_>) {
    // Two actual plates on this original four-cell booth, thick seats
    // and stiles instead of floating circular items.
    dining_base(k,6.25);
    k.block([1.0,15.0,0.13,2.65,1.25,4.0],DARK);
    k.block([1.0,15.0,2.65,3.65,1.25,4.0],RED);
    k.block([1.0,15.0,3.65,7.75,1.25,2.1],RED);
    k.block([1.0,15.,7.75,8.15,1.2,2.17],HONEY);
    for x in [4.75,11.25] {
        k.ring([x,8.0],&[(1.68,6.25,STEEL),(1.9,6.44,WHITE),(1.68,6.62,WHITE),(1.37,6.69,PALE),(0.02,6.68,PALE)]);
        k.ring([x,8.0],&[(0.75,6.68,CRUST),(1.05,6.91,DOUGH),(0.84,7.22,DOUGH),(0.02,7.27,GOLD)]);
    }
}
fn tea(k:&mut Kit<'_>) {
    dining_base(k,6.6);
    // Teapot and two mugs are actual motifs, with a folded napkin.
    k.ring([8.1,6.8],&[(1.36,6.6,WHITE),(1.75,7.0,WHITE),(1.91,8.45,WHITE),(1.50,9.0,WHITE),(0.79,9.18,STEEL),(0.60,9.35,WHITE),(0.22,9.65,GOLD),(0.02,9.66,GOLD)]);
    k.block([6.0,6.55,8.0,8.36,6.55,7.05],WHITE);
    k.block([5.15,6.0,8.18,8.55,6.55,7.05],WHITE);
    k.block([9.65,10.35,7.3,8.62,6.37,7.2],WHITE);
    mug(k,3.6,10.7,6.6,WHITE);
    mug(k,12.5,11.0,6.6,BLUE);
    k.block([10.15,14.15,6.6,6.83,2.6,6.05],LIGHTRED);
    k.block([10.35,13.95,6.83,6.89,5.65,5.93],PALE);
}
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if plans()[k.plot.plan].map!="MnInternationalFallsBorderCafe"{return false;}
    let start=k.mesh.solid.positions.len();
    match kind {Kind::CafeStove=>stove(k),Kind::CafeDrinks=>drinks(k),Kind::CafeCheckout=>checkout(k),Kind::CafeBread=>bread(k),Kind::CafeBooth=>booth(k),Kind::CafeTea=>tea(k),_=>return false}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
