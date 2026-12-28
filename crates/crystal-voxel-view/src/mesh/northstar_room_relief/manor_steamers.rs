//! Aldercrest manor has two DIFFERENT source-authenticated steamers.
//! The gallery ship is the ore freighter whose wheel releases the key;
//! the attic is the child's small locked toy, which conceals Maren's will.
//! Existing story flags and spirit choreography own every interaction.
use super::*;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Kind {OreFreighter,ToySteamer}
pub(super) fn source(p:&Plan)->Option<(Kind,[usize;4])> {
    let (kind,rect)=match p.map.as_str(){
        "MnDuluthManorGallery"=>(Kind::OreFreighter,[18,6,4,2]),
        "MnDuluthManorAttic"=>(Kind::ToySteamer,[12,8,2,2]),
        _=>return None,
    };
    let [x,z,w,h]=rect;
    if p.width!=26||p.height!=20 {return None;}
    for zz in 0..p.height {for xx in 0..p.width {
        let inside=(x..x+w).contains(&xx)&&(z..z+h).contains(&zz);
        if (p.role(xx,zz)==b'J')!=inside || (inside&&p.cell(xx,zz)!=Some((0x0a,b'J'))) {
            return None;
        }
    }}
    Some((kind,rect))
}
const DARK:Paint=[0.085,0.09,0.13];const MAHOGANY:Paint=[0.43,0.21,0.15];
const TRIM:Paint=[0.72,0.45,0.23];const BRASS:Paint=[0.83,0.63,0.25];
const GLASS:Paint=[0.25,0.53,0.59];const BACK:Paint=[0.12,0.29,0.35];
const RED:Paint=[0.58,0.18,0.15];const REDLIGHT:Paint=[0.77,0.31,0.23];
const DECK:Paint=[0.66,0.50,0.29];const CREAM:Paint=[0.86,0.77,0.56];
const WINDOW:Paint=[0.13,0.20,0.26];
fn beam(k:&mut Kit<'_>,a:[f32;3],b:[f32;3],w:f32,c:Paint) {
    // Narrow solid rigging rod, not a stretched raster/sail.
    let dx=b[0]-a[0];let dy=b[1]-a[1];let len=(dx*dx+dy*dy).sqrt();
    let n=[-dy*w/len,dx*w/len];
    let p=|v:[f32;3],s:f32,t:f32|[v[0]+s*n[0],v[1]+s*n[1],v[2]+t*w];
    let v=[p(a,-1.,-1.),p(b,-1.,-1.),p(b,1.,-1.),p(a,1.,-1.),
        p(a,-1.,1.),p(b,-1.,1.),p(b,1.,1.),p(a,1.,1.)];
    for f in [[0,3,2,1],[4,5,6,7],[0,1,5,4],[1,2,6,5],[2,3,7,6],[3,0,4,7]] {k.face(f.map(|i|v[i]),c);}
}
fn hull(k:&mut Kit<'_>,stations:&[(f32,f32,f32,f32)],zc:f32) {
    // Each (longitudinal station, half breadth, keel y, deck y) is a
    // continuous watertight silhouette: black keel, red waterline and
    // black gunwale of the actual classic ore steamer/toy steamer.
    let p=|(x,w,b,t):(f32,f32,f32,f32),side:f32,level:usize| {
        let (f,y)=match level {(0)=>(0.57,b),(1)=>(0.91,b+(t-b)*0.23),(2)=>(1.0,b+(t-b)*0.73),_=>(0.95,t)};
        [x,y,zc+side*w*f]
    };
    for pair in stations.windows(2) {
        let (a,b)=(pair[0],pair[1]);
        for side in [-1.0,1.0] {
            for (i,c) in [DARK,RED,DARK].into_iter().enumerate() {
                let face=[p(a,side,i),p(b,side,i),p(b,side,i+1),p(a,side,i+1)];
                if side>0.0{k.face(face,c);}else{k.face([face[3],face[2],face[1],face[0]],c);}
            }
        }
        k.face([p(a,-1.,3),p(a,1.,3),p(b,1.,3),p(b,-1.,3)],DECK);
        k.face([p(a,1.,0),p(a,-1.,0),p(b,-1.,0),p(b,1.,0)],DARK);
    }
    for (s,left) in [(stations[0],true),(*stations.last().unwrap(),false)] {
        for (i,c) in [DARK,RED,DARK].into_iter().enumerate(){
            let pts=[p(s,-1.,i),p(s,1.,i),p(s,1.,i+1),p(s,-1.,i+1)];
            if left{k.face(pts,c);}else{k.face([pts[3],pts[2],pts[1],pts[0]],c);}
        }
    }
}
fn cabinet_base(k:&mut Kit<'_>,top:f32) {
    // Opaque dimensional plinth covers the old generic native raster cap
    // ONLY after the original full J rectangle is authenticated. A crop
    // still keeps the old cap exactly as in the existing fallback.
    k.block([0.,16.,2.825,2.95,0.,16.],MAHOGANY);
    k.block([0.,16.,2.95,top,0.,14.9],MAHOGANY);
    k.block([0.2,15.8,top,top+0.45,0.2,15.35],TRIM);
}
fn case_frame(k:&mut Kit<'_>,top:f32,height:f32) {
    // Actual dark teal backing and slender cream trim from the source
    // framed exhibit. Open front so the physical ships remain visible.
    k.block([0.55,15.45,top,height-0.6,1.25,1.75],MAHOGANY);
    k.block([0.92,15.08,top+0.6,height-0.6,1.75,1.94],BACK);
    k.block([1.02,14.98,height-1.32,height-0.85,1.94,2.01],GLASS);
    for x in [0.55,14.78] {k.block([x,x+0.67,top,height-0.6,1.25,14.65],TRIM);}
    k.block([0.55,15.45,height-0.6,height,1.25,2.15],TRIM);
    for x in [0.55,14.78] {k.block([x,x+0.67,height-0.6,height,2.15,14.65],TRIM);}
    for x in [0.7,14.94] {
        k.block([x,x+0.36,height-0.83,height-0.32,14.25,14.83],BRASS);
    }
    k.block([0.55,15.45,top+0.04,top+0.42,14.65,15.05],TRIM);
}
fn wheel(k:&mut Kit<'_>,x:f32,y:f32,z:f32,r:f32) {
    let p=|a:f32,r:f32,depth:f32|[x+r*a.cos(),y+r*a.sin(),z+depth];
    for i in 0..16 {
        let a=std::f32::consts::TAU*i as f32/16.;let b=std::f32::consts::TAU*(i+1)as f32/16.;
        for depth in [0.0,0.18]{
            let v=[p(a,r,depth),p(b,r,depth),p(b,r*0.77,depth),p(a,r*0.77,depth)];
            if depth>0. {k.face(v,BRASS);}else{k.face([v[3],v[2],v[1],v[0]],TRIM);}
        }
    }
    for i in 0..6 {
        let a=std::f32::consts::TAU*i as f32/6.;
        beam(k,[x,y,z+0.09],p(a,r*1.05,0.09),0.065,BRASS);
    }
    k.block([x-0.18,x+0.18,y-0.19,y+0.19,z,z+0.24],DARK);
}
pub(super) fn ore(k:&mut Kit<'_>) {
    cabinet_base(k,4.8);
    case_frame(k,5.25,20.15);
    // Long Great Lakes ore freighter: actual native cream deck and
    // pilothouse, black/red hull, single red smokestack, fore/aft poles.
    hull(k,&[(1.45,0.18,6.0,9.25),(2.1,1.4,5.8,9.35),(3.3,2.35,5.55,9.6),
        (11.9,2.35,5.55,9.6),(13.7,1.42,6.1,10.05),(14.45,0.18,6.85,10.4)],8.0);
    k.block([3.4,7.5,9.6,12.5,6.35,9.65],CREAM);
    k.block([3.1,7.8,12.5,12.84,6.15,9.85],DECK);
    for x in [4.0,5.65] {
        k.block([x,x+1.12,11.12,12.1,9.65,9.79],WINDOW);
    }
    for x in [8.0,10.75] {
        k.block([x,x+2.1,9.6,9.95,6.45,9.55],DARK);
        k.block([x+0.14,x+1.96,9.95,10.15,6.6,9.4],DECK);
        for z in [7.0,8.0,9.0] {k.block([x+0.14,x+1.96,10.15,10.21,z,z+0.06],TRIM);}
    }
    // The red funnel is an actual cylindrical steamer stack, no sails.
    k.ring([8.86,8.0],&[(0.75,10.1,DARK),(0.67,10.4,RED),(0.62,15.35,RED),
        (0.82,15.35,DARK),(0.82,15.98,DARK),(0.50,16.0,DARK),(0.40,15.72,WINDOW)]);
    for (x,h) in [(2.2,15.7),(13.65,16.0)] {
        k.block([x-0.11,x+0.11,9.7,h,7.89,8.11],CREAM);
        let a=if x<8.{4.3}else{11.4};
        beam(k,[x,h-0.15,8.0],[a,10.1,8.0],0.075,BRASS);
    }
    for x in [3.3,4.8,6.3,7.8,9.3,10.8,12.3] {
        k.block([x,x+0.52,8.95,9.18,10.05,10.39],CREAM);
    }
    // Existing source model wheel is a true brass rim at the cabinet's
    // front. Story still owns the key release; no premature key model.
    k.block([12.1,14.7,4.0,8.2,14.5,15.12],MAHOGANY);
    // The brass wheel is on the front right of the display. Project its
    // face above the lip so it is visible in a high camera angle.
    wheel(k,13.4,7.55,15.66,1.10);
}
pub(super) fn toy(k:&mut Kit<'_>) {
    cabinet_base(k,5.5);
    case_frame(k,5.95,19.5);
    // Small child's toy steamer, smaller simple hull and one square
    // cream cabin with window, exactly as the native attic art.
    hull(k,&[(3.1,0.12,6.7,9.0),(4.05,1.05,6.35,9.25),(5.0,1.8,6.15,9.35),
        (11.0,1.8,6.15,9.35),(12.2,1.05,6.55,9.55),(12.85,0.12,7.1,9.72)],8.0);
    k.block([5.2,9.65,9.35,12.15,6.8,9.2],CREAM);
    k.block([5.0,9.85,12.15,12.40,6.65,9.35],DECK);
    k.block([6.45,8.25,10.25,11.5,9.2,9.38],WINDOW);
    k.ring([10.75,8.0],&[(0.62,9.35,RED),(0.62,13.2,REDLIGHT),
        (0.8,13.2,DARK),(0.8,13.75,DARK),(0.4,13.8,DARK),(0.35,13.48,WINDOW)]);
    // The actual native gold lock at the bottom center is a small
    // CLOSED keepsake drawer. The will stays concealed until the script
    // resolves; there is no second item, story event or interaction here.
    k.block([1.45,14.55,2.97,5.3,14.9,15.28],DARK);
    k.block([1.77,14.23,3.16,5.1,15.28,15.56],MAHOGANY);
    k.block([6.8,9.2,3.57,5.04,15.56,15.76],BRASS);
    k.block([7.64,8.36,4.22,4.70,15.76,15.86],DARK);
    k.block([7.83,8.17,3.83,4.30,15.76,15.86],DARK);
    k.block([7.9,8.1,4.52,4.70,15.86,15.94],GOLD_HIGHLIGHT);
}
const GOLD_HIGHLIGHT:Paint=[0.99,0.84,0.47];
pub(super) fn fixture(k:&mut Kit<'_>,kind:Kind) {
    let start=k.mesh.solid.positions.len();
    match kind {Kind::OreFreighter=>ore(k),Kind::ToySteamer=>toy(k)}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ore_ship_and_locked_toy_are_distinct_authentic_mansion_lots() {
        for (name,kind,rect) in [
            ("MnDuluthManorGallery",Kind::OreFreighter,[18,6,4,2]),
            ("MnDuluthManorAttic",Kind::ToySteamer,[12,8,2,2]),
        ]{
            let p=plans().iter().find(|p|p.map==name).unwrap();
            assert_eq!(source(p),Some((kind,rect)));
            let [x,z,w,h]=rect;
            assert!((z..z+h).all(|zz|(x..x+w).all(|xx|p.cell(xx,zz)==Some((0x0a,b'J')))));
        }
        let attic=plans().iter().find(|p|p.map=="MnDuluthManorAttic").unwrap();
        // Actual ghost approach/arrival neighbors must remain walkable.
        for (x,z) in [(11,8),(11,9),(14,10),(13,10)] {assert_eq!(attic.role(x,z),b'.');}
        let hall=plans().iter().find(|p|p.map=="MnDuluthManorHall").unwrap();
        assert_eq!(source(hall),None);
    }
}
