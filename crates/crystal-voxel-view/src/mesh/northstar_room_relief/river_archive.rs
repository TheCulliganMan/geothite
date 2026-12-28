use super::*;
const OAK:Paint=[0.43,0.28,0.15];const DARK:Paint=[0.14,0.10,0.065];
const GOLD:Paint=[0.77,0.59,0.30];const PAPER:Paint=[0.88,0.79,0.56];
const INK:Paint=[0.23,0.22,0.16];const STEEL:Paint=[0.34,0.44,0.46];
const BLUE:Paint=[0.21,0.48,0.60];const GREEN:Paint=[0.19,0.47,0.22];
const BANK:Paint=[0.48,0.64,0.29];const LINE:Paint=[0.75,0.83,0.56];
const RECTS:[[usize;4];5]=[[2,2,4,2],[10,2,4,2],[4,6,6,2],[2,10,4,2],[10,10,4,2]];
fn source(p:&Plan)->bool{p.map=="MnStPaulRiverArchive"&&p.bank=="house"&&(p.width,p.height)==(16,14)&&
    RECTS.iter().all(|&[x,z,w,h]|(z..z+h).all(|j|(x..x+w).all(|i|p.cell(i,j)==Some((0x0a,b'D')))))}
fn owns(p:&Plan,x:usize,z:usize)->bool{source(p)&&RECTS.iter().any(|&[a,b,w,h]|(a..a+w).contains(&x)&&(b..b+h).contains(&z))}
pub(super) fn fixture(k:&mut Kit<'_>,p:&Plan)->bool {
    if !owns(p,k.plot.x,k.plot.z){return false;}
    k.block([0.,16.,0.,0.11,0.,16.],[0.63,0.62,0.47]);
    true
}
fn table(k:&mut Kit<'_>,h:f32){
    k.block([0.32,15.68,0.05,1.1,0.7,15.3],DARK);
    for x in [0.85,14.05] {for z in [1.35,13.7]{k.block([x,x+1.1,1.1,h-0.65,z,z+0.95],OAK);}}
    k.block([0.5,15.5,h-1.45,h-0.65,1.,15.],OAK);
    k.block([0.3,15.7,h-0.65,h,0.7,15.3],GOLD);
    k.block([0.68,15.32,h,h+0.08,1.1,14.9],OAK);
}
fn river_files(k:&mut Kit<'_>){
    table(k,5.8);
    k.block([0.75,6.65,5.89,13.8,1.8,13.5],OAK);
    k.block([0.60,6.8,13.8,14.35,1.55,13.75],GOLD);
    k.block([1.08,6.28,6.3,13.45,13.5,13.7],DARK);
    for (i,c) in [PAPER,GOLD,[0.53,0.36,0.21],PAPER,STEEL].into_iter().enumerate(){
        let x=1.3+i as f32*0.94;
        k.block([x,x+0.82,6.65,12.8+(i%2)as f32*0.24,11.2,13.72],c);
        k.block([x+0.12,x+0.7,7.35,7.67,13.72,13.82],PAPER);
    }
    k.block([7.2,15.1,5.89,11.75,2.,13.55],OAK);
    k.block([7.05,15.25,11.75,12.25,1.75,13.8],GOLD);
    for y in [6.25,8.05,9.85]{
        k.block([7.63,14.67,y,y+1.56,13.55,13.75],DARK);
        k.block([7.80,14.50,y+0.13,y+1.40,13.75,13.9],PAPER);
        k.block([9.7,12.6,y+0.84,y+1.05,13.9,14.06],OAK);
    }
}
fn ledger(k:&mut Kit<'_>,bridge:bool){
    table(k,5.6);
    // Open actual source register with stitched binding, sloped parchment
    // leaf contours and embossed pen lines. Different drawing for bridge.
    let base=5.69;
    k.block([1.4,14.6,base,base+0.38,1.9,13.9],DARK);
    for side in [-1.,1.] {
        let p=|x:f32,z:f32|[8.+side*x,base+0.25+0.19*x-0.025*(z-7.6).abs(),z];
        let q=[p(0.12,2.2),p(0.12,13.5),p(6.3,13.5),p(6.3,2.2)];
        k.face(if side>0.{q}else{[q[3],q[2],q[1],q[0]]},PAPER);
        for j in 0..6{
            let z=3.35+j as f32*1.46;
            let p=|x:f32,z:f32|{let mut v=p(x,z);v[1]+=0.065;v};
            let q=[p(0.72,z),p(0.72,z+0.14),p(5.5,z+0.14),p(5.5,z)];
            k.face(if side>0.{q}else{[q[3],q[2],q[1],q[0]]},INK);
        }
    }
    k.block([7.9,8.1,base+0.28,base+0.54,2.25,13.45],GOLD);
    for z in [3.2,6.4,9.6,12.8]{k.block([7.78,8.22,base+0.53,base+0.62,z,z+0.24],DARK);}
    if bridge{
        // Actual bridge notes contain truss sketches, not a generic book.
        for i in 0..4{
            let x=8.55+i as f32*1.24;
            let p=|x:f32,z:f32|[x,base+0.33+0.19*(x-8.)-0.025*(z-7.6).abs(),z];
            k.face([p(x,5.8),p(x+0.64,4.0),p(x+0.77,4.0),p(x+0.13,5.8)],DARK);
            k.face([p(x+0.66,4.0),p(x+1.24,5.8),p(x+1.34,5.8),p(x+0.79,4.0)],DARK);
        }
    } else {
        // Original port ledger small writing implement and brass seal.
        k.block([13.4,14.2,base+1.4,base+1.62,10.0,12.4],STEEL);
        k.ring([12.9,12.3],&[(0.48,base+1.32,GOLD),(0.58,base+1.45,GOLD),(0.,base+1.48,PAPER)]);
    }
}
fn tape(k:&mut Kit<'_>,a:[f32;2],b:[f32;2],radius:f32,y:f32,c:Paint){
    let dx=b[0]-a[0];let dz=b[1]-a[1];let len=(dx*dx+dz*dz).sqrt();
    let n=[-dz/len*radius,dx/len*radius];
    k.face([[a[0]-n[0],y,a[1]-n[1]],[a[0]+n[0],y,a[1]+n[1]],[b[0]+n[0],y,b[1]+n[1]],[b[0]-n[0],y,b[1]-n[1]]],c);
}
fn flood_map(k:&mut Kit<'_>){
    table(k,6.1);
    k.block([0.8,15.2,6.18,6.63,1.4,14.6],DARK);
    k.block([1.05,14.95,6.63,6.91,1.8,14.2],BANK);
    // Exact central green source map depicts the winding Mississippi.
    // Multiple low, physical contour strips mark historical flood levels.
    let river=[[1.4,4.0],[2.7,4.35],[4.0,10.9],[5.7,12.0],[7.7,9.65],[9.0,4.3],[10.5,4.1],[11.7,8.1],[14.55,12.0]];
    for p in river.windows(2){
        tape(k,p[0],p[1],1.10,6.94,GREEN);
        tape(k,p[0],p[1],0.80,6.99,LINE);
        tape(k,p[0],p[1],0.56,7.04,BLUE);
    }
    for (x,z) in [(2.7,7.9),(4.9,10.2),(8.0,8.1),(10.9,6.9),(13.0,9.4)]{
        k.block([x-0.14,x+0.14,7.06,7.65,z-0.2,z+0.2],DARK);
        k.block([x-0.23,x+0.23,7.65,7.83,z-0.3,z+0.3],PAPER);
    }
    for (x,z) in [(2.0,11.6),(6.25,4.6),(11.8,2.65)]{
        k.block([x-0.55,x+0.55,6.94,7.05,z-0.67,z+0.67],PAPER);
        for i in 0..3{let zz=z-0.38+i as f32*0.34;k.block([x-0.39,x+0.39,7.05,7.09,zz,zz+0.09],INK);}
    }
}
fn cross(k:&mut Kit<'_>,a:[f32;2],b:[f32;2],z:f32,c:Paint){
    let dx=b[0]-a[0];let dy=b[1]-a[1];let l=(dx*dx+dy*dy).sqrt();
    let q=|p:[f32;2],s:f32,depth:f32|[p[0]-dy/l*0.13*s,p[1]+dx/l*0.26*s,depth];
    k.face([q(a,-1.,z),q(b,-1.,z),q(b,1.,z),q(a,1.,z)],c);
    k.face([q(a,-1.,z-0.32),q(a,-1.,z),q(b,-1.,z),q(b,-1.,z-0.32)],c);
}
fn bridge(k:&mut Kit<'_>){
    table(k,5.3);
    // Native lower-left bridge model, with old stone piers explicitly
    // identified by its teacher. Actual truss spans, not a generic cabinet.
    k.block([0.8,15.2,5.38,5.85,2.3,13.7],BLUE);
    for x in [1.35,5.9,10.1,14.2]{
        k.block([x-0.52,x+0.52,5.85,8.0,5.3,10.7],STEEL);
        k.block([x-0.65,x+0.65,7.82,8.25,5.05,10.95],PAPER);
        k.block([x-0.45,x+0.45,6.1,6.3,10.7,10.80],DARK);
    }
    k.block([1.2,14.8,8.25,8.65,4.6,11.4],DARK);
    k.block([1.1,14.9,8.65,9.05,4.35,11.65],STEEL);
    for z in [4.45,11.55]{
        k.block([1.25,14.75,9.05,9.45,z-0.18,z+0.18],STEEL);
        k.block([1.25,14.75,12.7,13.08,z-0.18,z+0.18],STEEL);
        for j in 0..5{
            let a=1.4+j as f32*2.63;let b=a+2.63;
            k.block([a-0.08,a+0.08,9.45,12.7,z-0.15,z+0.15],STEEL);
            cross(k,[a,9.45],[b,12.7],z+0.19,STEEL);
            cross(k,[a,12.7],[b,9.45],z+0.21,STEEL);
        }
    }
    for x in [1.4,7.95,14.55]{
        k.block([x-0.04,x+0.04,12.68,13.05,4.45,11.55],STEEL);
    }
}
pub(super) fn append(mesh:&mut TerrainMeshData,g:&GridGeometry,plots:&[Plot]){
    let Some(p)=plots.first().map(|p|&plans()[p.plan])else{return;};
    if !source(p){return;}
    for (i,&r) in RECTS.iter().enumerate(){
        let Some(group)=link::group(mesh,g,plots,b'D',r)else{continue;};
        let mut k=link::model(mesh,g,&group,finish(&p.style));let start=k.mesh.solid.positions.len();
        match i{0=>river_files(&mut k),1=>ledger(&mut k,true),2=>flood_map(&mut k),3=>bridge(&mut k),_=>ledger(&mut k,false)}
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        let end=k.mesh.solid.positions.len();k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn actual_river_archive_has_all_44_original_fixture_cells(){
        let p=plans().iter().find(|p|p.map=="MnStPaulRiverArchive").unwrap();assert!(source(p));
        assert_eq!((0..p.height).flat_map(|z|(0..p.width).map(move|x|(x,z))).filter(|&(x,z)|owns(p,x,z)).count(),44);
        assert!(!owns(p,8,4)&&!owns(p,11,8));
    }
}
