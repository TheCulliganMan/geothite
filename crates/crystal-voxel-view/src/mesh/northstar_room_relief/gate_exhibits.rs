use super::*;

// These three real interpretation exhibits formerly inherited the same
// low perimeter wall. Their complete native WALL quarters are essential:
// the remaining edges and both crossing corridors have unchanged ownership.
const OAK: Paint = [0.48,0.27,0.12];
const DARK: Paint = [0.15,0.09,0.065];
const GOLD: Paint = [0.77,0.52,0.24];
const LIGHT: Paint = [0.83,0.68,0.43];
const GREEN: Paint = [0.32,0.50,0.26];
const BLUE: Paint = [0.30,0.59,0.69];
const STEEL: Paint = [0.65,0.68,0.66];

#[derive(Clone, Copy)]
struct Exhibit { map: &'static str, size: [usize;2], rect:[usize;4], block:u16, kind:u8 }
const EXHIBITS:[Exhibit;3]=[
    Exhibit{map:"MnItascaGatehouse",size:[10,16],rect:[2,14,6,2],block:0x55,kind:0},
    Exhibit{map:"MnTallTaleForestGate",size:[10,16],rect:[2,14,6,2],block:0x69,kind:1},
    Exhibit{map:"MnGrandMaraisShoreGate",size:[10,12],rect:[0,8,2,2],block:0x48,kind:2},
];

fn source(p:&Plan,e:&Exhibit)->bool {
    p.map==e.map && p.bank=="gate" && [p.width,p.height]==e.size && {
        let [x,z,w,h]=e.rect;
        (z..z+h).all(|j|(x..x+w).all(|i|p.cell(i,j)==Some((e.block,b'W'))))
    }
}
fn contains(e:&Exhibit,x:usize,z:usize)->bool {
    let [l,t,w,h]=e.rect;
    (l..l+w).contains(&x)&&(t..t+h).contains(&z)
}
pub(super) fn wall(k:&mut Kit<'_>, p:&Plan)->bool {
    let Some(e)=EXHIBITS.iter().find(|e|source(p,e)&&contains(e,k.plot.x,k.plot.z))else{return false;};
    // Restrict the complete model to the original blocked perimeter cells.
    // Keep a low native plinth under a partially clipped camera envelope.
    let h=if e.kind==2 {1.7}else{1.2};
    k.block([0.,16.,0.,h,0.,16.],DARK);
    k.top(h+0.015);
    true
}

fn table(k:&mut Kit<'_>) {
    k.block([0.25,15.75,1.1,2.1,0.2,15.8],OAK);
    k.block([0.1,15.9,2.1,2.65,0.1,15.9],GOLD);
    k.block([0.4,15.6,2.65,2.9,0.6,15.4],DARK);
}
fn tape(k:&mut Kit<'_>, a:[f32;2],b:[f32;2],width:f32,y:f32,c:Paint) {
    let dx=b[0]-a[0];let dz=b[1]-a[1];
    let l=(dx*dx+dz*dz).sqrt();
    if l<0.001{return;}
    let x=-dz/l*width;let z=dx/l*width;
    k.face([[a[0]-x,y,a[1]-z],[a[0]+x,y,a[1]+z],[b[0]+x,y,b[1]+z],[b[0]-x,y,b[1]-z]],c);
}
fn headwaters(k:&mut Kit<'_>) {
    table(k);
    // The original green headwaters display depicts a blue meander
    // leaving the broad lake. The bank contours are actual raised relief.
    k.block([0.65,15.35,2.9,3.12,0.85,15.15],GREEN);
    let river=[[1.1,6.3],[2.2,10.4],[4.4,8.2],[6.7,9.8],[9.5,6.6],[12.2,10.4],[14.65,5.5]];
    for pair in river.windows(2) {
        tape(k,pair[0],pair[1],1.0,3.13,LIGHT);
        tape(k,pair[0],pair[1],0.53,3.15,BLUE);
    }
    k.block([0.85,2.2,3.13,3.49,3.3,7.1],BLUE);
    for &(x,z) in &[(3.7,3.7),(7.9,3.7),(10.8,12.5),(14.,12.7)] {
        k.block([x-0.09,x+0.09,3.13,3.64,z-0.14,z+0.14],DARK);
        for (r,y) in [(0.34,3.42),(0.25,4.02),(0.15,4.55)] {
            k.face([[x-r,y,z-0.44],[x,y+0.84,z],[x+r,y,z-0.44],[x+r,y,z-0.44]],GREEN);
            k.face([[x+r,y,z+0.44],[x,y+0.84,z],[x-r,y,z+0.44],[x-r,y,z+0.44]],GREEN);
        }
    }
}
fn tall_tale(k:&mut Kit<'_>) {
    table(k);
    k.block([0.65,15.35,2.9,3.1,0.85,15.15],[0.66,0.36,0.13]);
    // Enlarged diagonal axe and three paired timber footprints, as the
    // original inspection display shows. The axe shaft is real geometry.
    let shaft=[[2.0,2.7],[8.5,13.15]];
    tape(k,shaft[0],shaft[1],0.32,3.26,DARK);
    tape(k,[2.1,2.7],[8.35,13.0],0.2,3.44,LIGHT);
    let f=|x,z|[x,3.65,z];
    k.face([f(1.0,1.5),f(1.45,6.3),f(4.25,4.52),f(3.55,1.55)],STEEL);
    k.face([f(1.,1.5),f(0.93,4.2),f(1.45,6.3),f(1.45,6.3)],LIGHT);
    for (x,z) in [(9.05,7.0),(11.7,10.1),(13.9,5.4)] {
        k.block([x-0.22,x+0.22,3.1,3.46,z-0.83,z+0.3],DARK);
        for (a,b) in [(-0.23,-0.95),(0.,-1.12),(0.23,-0.95)] {
            k.block([x+a-0.06,x+a+0.06,3.11,3.37,z+b-0.15,z+b+0.12],DARK);
        }
    }
    // Circular original tally/compass plate, with visible hub.
    k.ring([14.15,13.],&[(1.0,3.1,DARK),(1.0,3.48,GOLD),(0.83,3.61,LIGHT),(0.,3.61,LIGHT)]);
}
fn portage(k:&mut Kit<'_>) {
    // Blocked side-wall portage rack and authentic canoe, never on aisle.
    for x in [2.0,12.] {
        k.block([x,x+1.4,1.7,12.8,1.1,14.8],OAK);
        k.block([x-0.2,x+1.6,3.0,3.8,1.2,15.0],GOLD);
    }
    k.block([1.0,15.,12.4,13.0,1.0,15.0],OAK);
    // Shallow bent wooden hull, paired gunnels and seats. Bow/stern taper
    // to points; no opaque rectangular boat sprite.
    let widths=[(1.5,0.15),(3.1,2.0),(6.0,2.65),(10.2,2.65),(13.0,1.95),(14.5,0.15)];
    for pair in widths.windows(2) {
        let (a,w)=pair[0];let (b,v)=pair[1];
        for s in [-1.,1.] {
            k.face([[a,9.6,7.5],[b,9.6,7.5],[b,11.95,7.5+s*v],[a,11.95,7.5+s*w]],OAK);
            k.face([[a,11.95,7.5+s*w],[a,12.3,7.5+s*w],[b,12.3,7.5+s*v],[b,11.95,7.5+s*v]],GOLD);
            k.face([[a,10.1,7.5],[a,11.95,7.5+s*w],[b,11.95,7.5+s*v],[b,10.1,7.5]],LIGHT);
        }
    }
    for x in [4.1,8.0,11.9] {
        k.block([x-0.3,x+0.3,11.65,11.94,5.9,9.1],GOLD);
    }
    // Two actual display paddles mounted at the lower rack.
    for x in [5.0,10.] {
        k.block([x-0.18,x+0.18,2.5,8.1,12.6,13.0],LIGHT);
        k.block([x-0.75,x+0.75,2.35,4.3,12.5,13.1],GOLD);
        k.block([x-0.5,x+0.5,8.0,8.4,12.6,13.0],LIGHT);
    }
}
pub(super) fn append(mesh:&mut TerrainMeshData,g:&GridGeometry,plots:&[Plot]){
    let Some(p)=plots.first().map(|p|&plans()[p.plan])else{return;};
    let Some(e)=EXHIBITS.iter().find(|e|source(p,e))else{return;};
    let Some(group)=link::group(mesh,g,plots,b'W',e.rect)else{return;};
    let mut k=link::model(mesh,g,&group,finish(&p.style));
    let start=k.mesh.solid.positions.len();
    match e.kind {0=>headwaters(&mut k),1=>tall_tale(&mut k),_=>portage(&mut k)}
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    let end=k.mesh.solid.positions.len();
    k.mesh.solid.cutaway_ranges.push(start..end);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gate_exhibits_match_only_original_wall_cells() {
        for e in EXHIBITS {
            let p=plans().iter().find(|p|p.map==e.map).unwrap();
            assert!(source(p,&e));
            let [x,z,w,h]=e.rect;
            assert_eq!((0..p.height).flat_map(|j|(0..p.width).map(move|i|(i,j))).filter(|&(i,j)|contains(&e,i,j)).count(),w*h);
            assert!(!contains(&e,x+w,z));
            assert!(z>=8);
        }
    }
}
