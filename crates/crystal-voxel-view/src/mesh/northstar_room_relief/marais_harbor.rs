//! Grand Marais working harbor co-op, exact native catch and buoy displays,
//! cold storage, shipping and buying stations. No invented wildlife.
use super::super::*;
use super::Kind;
use crate::mesh::park_fountain_basin;
const DARK:Paint=[0.09,0.14,0.18];const WOOD:Paint=[0.48,0.29,0.17];
const OAK:Paint=[0.71,0.48,0.26];const STEEL:Paint=[0.35,0.46,0.52];
const LIGHT:Paint=[0.68,0.78,0.80];
const CYAN:Paint=[0.54,0.80,0.88];const ICE:Paint=[0.81,0.94,0.96];
const RED:Paint=[0.74,0.17,0.13];const WHITE:Paint=[0.91,0.89,0.76];
const ROPE:Paint=[0.72,0.59,0.36];const AMBER:Paint=[0.79,0.52,0.23];
pub(super) fn floor(k:&mut Kit<'_>) {
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,0.08,0.,16.],DARK);
    for z in 0..4 {let v=z as f32*4.;
        k.block([0.08,15.92,0.08,0.12,v+0.08,v+3.92],if z%2==0{OAK}else{[0.66,0.42,0.20]});
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
fn table(k:&mut Kit<'_>,h:f32,c:Paint) {
    for x in [0.8,14.05] {for z in [1.3,13.3] {
        k.block([x,x+1.1,0.13,h-0.35,z,z+1.2],WOOD);
    }}
    k.block([0.5,15.5,h-0.55,h,0.65,15.35],c);
    k.block([1.0,15.0,h-1.4,h-0.6,13.9,15.0],WOOD);
}
fn ice(k:&mut Kit<'_>,x:f32,z:f32,y:f32,r:f32) {
    // Faceted clear ice chips with a substantial volume, not a texture.
    k.ring([x,z],&[(r*0.74,y,CYAN),(r,y+0.23,ICE),(r*0.68,y+0.62,CYAN),(r*0.21,y+0.79,ICE),(0.01,y+0.80,ICE)]);
}
fn catch(k:&mut Kit<'_>) {
    table(k,5.85,LIGHT);
    // One ice packing tray and one clear open holding basin for return
    // to the lake, matching the native sign without invented species.
    for (i,x) in [4.1,11.9].into_iter().enumerate() {
        let (l,r)=(x-3.3,x+3.3);
        k.block([l,r,5.85,6.18,2.0,14.0],STEEL);
        for xx in [l,r-0.34] {k.block([xx,xx+0.34,6.18,9.15,2.0,14.0],LIGHT);}
        for z in [2.0,13.66] {k.block([l+0.34,r-0.34,6.18,9.15,z,z+0.34],LIGHT);}
        if i==0 {
            k.block([l+0.25,r-0.25,6.18,6.52,2.28,13.72],CYAN);
            for (dx,z,r) in [(-1.8,4.0,0.77),(-0.1,6.8,0.92),(1.5,4.5,0.78),(-1.5,10.6,0.72),(0.5,11.2,0.75),(1.9,8.7,0.68)] {ice(k,x+dx,z,6.52,r);}
        }
    }
    // A true brass tap and return hose fitted to the basin's rear.
    k.ring([14.9,2.7],&[(0.28,9.15,AMBER),(0.33,9.35,LIGHT),(0.28,12.0,STEEL),(0.02,12.05,AMBER)]);
    k.block([12.85,14.9,11.65,12.0,2.48,2.92],AMBER);
    k.block([12.65,13.05,10.75,11.65,2.48,2.92],AMBER);
}

fn holding_basin(k: &mut Kit<'_>) {
    // The tap discharges inside the deep return tray, clear of the ice.
    let corners = [[8.94,2.34], [8.94,13.66], [14.86,13.66], [14.86,2.34]]
        .map(|[x,z]| k.point([x,8.31,z]));
    let start = Vec3::from_array(k.point([12.87,10.86,2.82]));
    let end = Vec3::from_array(k.point([12.61,8.24,3.24]));
    let unit = k.scale[1];
    park_fountain_basin::basin_surface(&mut k.mesh.solid, corners, [end.x,end.z], 16. * unit);
    park_fountain_basin::spillway(&mut k.mesh.solid, start, end, 0.32 * unit, 3.);
}
fn buoys(k:&mut Kit<'_>) {
    table(k,4.1,OAK);
    // Two actual red danger markers, with tapered steel floats, lantern
    // shoulders and suspended rope eyes. The original sign names buoys.
    for (i,x) in [3.1,7.25].into_iter().enumerate() {
        let z=6.3;let tall=if i==0{1.17}else{0.96};
        let y=|h:f32|4.1+h*tall;
        k.ring([x,z],&[(1.22,y(0.),DARK),(1.40,y(0.55),RED),(1.50,y(3.9),RED),
            (1.31,y(5.0),WHITE),(1.22,y(5.65),WHITE),(1.04,y(6.2),RED),
            (0.75,y(8.1),RED),(0.44,y(9.7),STEEL),(0.42,y(10.3),DARK),
            (0.02,y(10.33),DARK)]);
        k.block([x-0.15,x+0.15,y(10.33),y(12.2),z-0.15,z+0.15],STEEL);
        k.ring([x,z],&[(0.48,y(12.2),RED),(0.48,y(12.75),RED),(0.37,y(13.0),LIGHT),(0.01,y(13.02),LIGHT)]);
        k.block([x-0.27,x+0.27,y(0.25),y(1.0),z+1.4,z+2.1],DARK);
    }
    // Right rack carries a dimensional landing net with real mesh.
    for x in [10.0,14.8] {k.block([x,x+0.56,4.1,17.35,1.65,2.3],WOOD);}
    k.block([9.7,15.5,17.35,17.9,1.4,2.55],OAK);
    let (x,y,z)=(12.6,12.3,3.25);
    let p=|a:f32,r:f32|[x+r*a.cos(),y+1.37*r*a.sin(),z];
    for i in 0..16 {
        let a=std::f32::consts::TAU*i as f32/16.;
        let b=std::f32::consts::TAU*(i+1)as f32/16.;
        k.face([p(a,2.03),p(b,2.03),p(b,1.81),p(a,1.81)],ROPE);
        k.face([p(a,1.81),p(b,1.81),p(b,2.03),p(a,2.03)],ROPE);
    }
    for dx in [-1.4,-0.7,0.0,0.7,1.4] {
        let h=(1.78f32*1.78-dx*dx).sqrt()*1.37;
        k.block([x+dx-0.039,x+dx+0.039,y-h,y+h,z-0.02,z+0.08],ROPE);
    }
    for dy in [-1.8,-0.9,0.,0.9,1.8] {
        let w=(1.78f32*1.78-(dy/1.37f32).powi(2)).sqrt();
        k.block([x-w,x+w,y+dy-0.039,y+dy+0.039,z+0.03,z+0.14],ROPE);
    }
    k.block([x-0.11,x+0.11,5.0,9.8,z-0.1,z+0.16],WOOD);
    // Coil lays beside net base: real 3D intertwined rope loops.
    for (r,h) in [(1.45,4.1),(1.12,4.22),(0.79,4.34)] {
        k.ring([12.45,10.7],&[(r,h,ROPE),(r+0.15,h+0.16,ROPE),(r+0.04,h+0.32,ROPE),(r-0.14,h+0.16,ROPE),(r,h,ROPE)]);
    }
}
fn cold(k:&mut Kit<'_>) {
    table(k,4.0,STEEL);
    for (i,x) in [3.1,8.0,12.9].into_iter().enumerate() {
        let (l,r)=(x-2.2,x+2.2);
        k.block([l,r,4.0,4.4,2.0,14.0],DARK);
        k.block([l,r,4.4,9.4,2.0,14.0],if i==1{STEEL}else{LIGHT});
        if i==1 {
            // Hollow ice basket (top opening cut into the body).
            for xx in [l,r-0.21] {k.block([xx,xx+0.21,9.4,10.7,2.0,14.0],LIGHT);}
            for z in [2.0,13.79] {k.block([l+0.21,r-0.21,9.4,10.7,z,z+0.21],LIGHT);}
            k.block([l+0.21,r-0.21,9.4,9.65,2.22,13.78],CYAN);
            for (dx,z) in [(-1.0,4.1),(0.7,5.8),(-0.9,9.1),(1.0,11.4)] {ice(k,x+dx,z,9.65,0.76);}
        } else {
            k.block([l-0.17,r+0.17,9.4,10.12,1.79,14.21],LIGHT);
            k.block([l,r,10.12,10.31,2.0,14.0],CYAN);
        }
        // The scale occupies the south approach. Open all three bins
        // from the clear cross aisle along their north edge.
        k.block([x-0.85,x+0.85,7.2,7.75,1.57,2.0],DARK);
        k.block([x-0.60,x+0.60,7.31,7.65,1.45,1.57],LIGHT);
    }
}
fn crates(k:&mut Kit<'_>) {
    // Stacked slat crates, each with separate banding and a freight tag.
    for (l,r,b,t,n,s) in [(1.0,15.0,0.13,7.0,1.65,14.6),(2.0,14.0,7.0,13.6,2.2,13.5)] {
        k.block([l,r,b,t,n,s],WOOD);
        for y in [b+0.4,b+2.4,b+4.4] {
            k.block([l+0.2,r-0.2,y,y+1.7,s,s+0.14],OAK);
        }
        for x in [l+0.05,r-0.65] {k.block([x,x+0.6,b,t,s+0.14,s+0.29],DARK);}
        for i in 0..4 {
            let a=n+(s-n)*i as f32/4.;let b=n+(s-n)*(i+1)as f32/4.;
            k.block([l+0.05,r-0.05,t,t+0.14,a+0.045,b-0.045],OAK);
        }
        k.block([l+0.4,l+1.0,b,t,n-0.12,n],DARK);
    }
    k.block([8.1,11.5,10.1,12.5,13.79,13.96],WHITE);
    k.block([8.6,11.0,11.2,11.35,13.96,14.01],DARK);
}
fn desk(k:&mut Kit<'_>) {
    table(k,7.0,OAK);
    k.block([1.4,8.5,7.0,7.75,2.4,10.6],STEEL);
    k.ring([5.0,6.3],&[(2.4,7.75,DARK),(2.55,8.05,STEEL),(2.25,8.3,LIGHT),(0.01,8.31,LIGHT)]);
    k.block([4.8,5.18,8.31,12.1,2.4,3.0],STEEL);
    k.block([3.1,6.9,12.1,13.55,1.8,3.8],DARK);
    k.block([3.4,6.6,12.4,13.25,3.8,3.95],LIGHT);
    k.block([4.0,6.0,12.65,12.81,3.95,4.00],DARK);
    k.block([9.9,14.0,7.0,7.26,3.1,12.8],WOOD);
    k.block([10.1,13.8,7.26,7.39,3.3,12.6],WHITE);
    for z in [5.0,7.0,9.0,11.0] {k.block([10.55,13.3,7.39,7.45,z,z+0.10],DARK);}
}
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind)->bool {
    if plans()[k.plot.plan].map!="MnWcnGrandMaraisHarborCooperative" {return false;}
    let start=k.mesh.solid.positions.len();
    match kind {Kind::MaraisCatch=>catch(k),Kind::MaraisBuoys=>buoys(k),Kind::MaraisCold=>cold(k),Kind::MaraisCrates=>crates(k),Kind::MaraisDesk=>desk(k),_=>return false}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    if matches!(kind, Kind::MaraisCatch) {
        holding_basin(k);
    }
    true
}
