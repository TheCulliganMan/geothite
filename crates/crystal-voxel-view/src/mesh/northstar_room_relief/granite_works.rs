use super::*;
const GRAY:Paint=[0.46,0.48,0.49];const ROSE:Paint=[0.61,0.39,0.35];
const FLOOR:Paint=[0.41,0.43,0.43];const DUST:Paint=[0.63,0.61,0.55];
const STEEL:Paint=[0.25,0.35,0.41];const DARK:Paint=[0.095,0.13,0.15];
const METAL:Paint=[0.56,0.65,0.67];const RED:Paint=[0.59,0.20,0.15];
const GOLD:Paint=[0.75,0.54,0.27];const WHITE:Paint=[0.83,0.78,0.68];
const BLUE:Paint=[0.11,0.32,0.49];
const RECTS:[[usize;4];4]=[[2,2,4,2],[10,2,4,2],[2,6,4,2],[12,6,4,2]];
fn role(i:usize,x:usize)->u8 {if i==0||(i==2&&x==2){b'M'}else{b'D'}}
fn source(p:&Plan)->bool {
    p.map=="MnStCloudGraniteWorks"&&p.bank=="house"&&(p.width,p.height)==(18,12)
        && RECTS.iter().enumerate().all(|(i,&[x,z,w,h])|(z..z+h).all(|j|(x..x+w).all(|k|p.cell(k,j)==Some((0x0a,role(i,k))))))
}
fn owns(p:&Plan,x:usize,z:usize)->bool {source(p)&&RECTS.iter().any(|&[a,b,w,h]|(a..a+w).contains(&x)&&(b..b+h).contains(&z))}
pub(super) fn fixture(k:&mut Kit<'_>,p:&Plan)->bool {
    if !owns(p,k.plot.x,k.plot.z){return false;}
    k.block([0.,16.,0.,0.12,0.,16.],FLOOR);
    true
}
fn slab(k:&mut Kit<'_>,x:f32,z:f32,w:f32,h:f32,c:Paint){
    k.block([x,x+w,1.15,h-0.5,z,z+4.8],c);
    let cover=[(c[0]+0.13).min(1.),(c[1]+0.13).min(1.),(c[2]+0.13).min(1.)];
    k.block([x+0.12,x+w-0.12,h-0.5,h,z+0.18,z+4.62],cover);
    // Exposed irregular speckles, distinct gray/rose granite, not a
    // generic screen or pasted slab texture.
    for (i,(a,b)) in [(0.18,0.18),(0.53,0.35),(0.76,0.69),(0.35,0.79),(0.66,0.87)].into_iter().enumerate(){
        let xx=x+w*a;let zz=z+4.8*b;let v=if i%2==0{DARK}else{DUST};
        k.block([xx-0.095,xx+0.095,h,h+0.025,zz-0.15,zz+0.15],v);
        let yy=1.5+(h-2.0)*b;
        k.block([xx-0.08,xx+0.08,yy,yy+0.28,z+4.8,z+4.83],v);
    }
}
fn display(k:&mut Kit<'_>) {
    // Actual red framed rack with three granite grain specimens.
    k.block([0.5,15.5,0.,1.15,0.7,15.3],DARK);
    k.block([0.8,15.2,1.15,2.0,1.,14.9],RED);
    for (i,c) in [GRAY,ROSE,[0.53,0.50,0.46]].into_iter().enumerate(){
        let x=1.0+i as f32*5.0;
        k.block([x,x+4.8,2.,2.65,2.1,12.5],RED);
        k.block([x+0.2,x+4.6,2.65,10.8,2.5,4.1],DARK);
        slab(k,x+0.42,4.12,3.94,10.2,c);
        k.block([x+0.45,x+4.33,2.75,3.37,10.05,10.36],WHITE);
        k.block([x+0.75,x+3.97,2.91,3.06,10.36,10.44],DARK);
    }
}
fn saw(k:&mut Kit<'_>) {
    // Existing Northstar diamond saw, a real stationary granite cutting
    // display with original pale disk, blue trough, steel bridge and tray.
    k.block([0.5,15.5,0.05,1.2,1.7,14.6],DARK);
    k.block([0.8,15.2,1.2,5.8,2.,14.3],STEEL);
    k.block([0.62,15.38,5.8,6.35,1.8,14.5],BLUE);
    k.block([1.2,14.8,6.35,6.75,2.4,13.8],DARK);
    for z in [3.,12.4]{k.block([1.3,14.7,6.75,7.1,z,z+0.6],METAL);}
    // Full original gray stone blank, carriage lip and twin rails.
    k.block([3.1,12.9,7.1,8.3,5.1,10.8],GRAY);
    for x in [1.35,13.95]{
        k.block([x,x+0.7,5.55,16.3,5.0,7.0],STEEL);
        k.block([x-0.2,x+0.9,15.8,16.45,4.75,7.25],METAL);
    }
    k.block([1.45,14.55,15.2,16.45,5.2,6.8],STEEL);
    k.block([5.8,10.2,14.1,15.25,5.05,7.1],METAL);
    // Orthographic width/y scaling is 2:1 for these 4-cell displays.
    let at=|i:usize,r:f32,z:f32|{let a=std::f32::consts::TAU*i as f32/48.;[8.+r*a.cos(),12.4+2.*r*a.sin(),z]};
    for i in 0..48 {
        k.face([at(i,2.75,8.4),at(i+1,2.75,8.4),at(i+1,0.55,8.4),at(i,0.55,8.4)],METAL);
        k.face([at(i+1,2.75,8.12),at(i,2.75,8.12),at(i,0.55,8.12),at(i+1,0.55,8.12)],METAL);
        k.face([at(i,2.75,8.12),at(i,2.75,8.4),at(i+1,2.75,8.4),at(i+1,2.75,8.12)],WHITE);
    }
    k.block([7.55,8.45,11.5,13.3,7.6,8.65],BLUE);
    k.block([6.95,9.05,10.95,13.85,7.1,7.65],DARK);
    // Native front channel and one worktable status panel.
    k.block([11.8,14.4,2.0,5.3,14.3,14.58],DARK);
    k.block([12.1,14.1,2.5,4.2,14.59,14.72],BLUE);
}
fn prep(k:&mut Kit<'_>) {
    // Exact left gray/rose unpolished samples and adjacent blue vise.
    k.block([0.35,15.65,0.,1.15,0.8,15.25],DARK);
    slab(k,0.75,1.8,3.0,5.6,GRAY);
    slab(k,0.75,8.7,3.0,4.9,ROSE);
    k.block([4.4,15.4,1.15,6.5,1.1,14.9],STEEL);
    k.block([4.2,15.6,6.5,7.0,0.75,15.2],BLUE);
    k.block([5.2,14.4,7.,7.7,3.0,12.9],METAL);
    for x in [5.8,12.5]{
        k.block([x,x+1.65,7.7,10.0,4.3,12.0],STEEL);
        k.block([x+0.1,x+1.55,10.0,10.5,4.1,12.2],METAL);
    }
    k.block([7.45,12.5,7.7,8.5,5.3,10.6],GRAY);
    k.block([7.4,8.04,8.3,9.0,4.9,11.1],DARK);
    k.block([13.9,14.95,8.2,9.0,6.0,10.9],GOLD);
    k.block([14.45,14.95,7.15,9.7,8.2,8.9],METAL);
}
fn samples(k:&mut Kit<'_>) {
    // Original polished slab exhibit: six bright cuts on three trays.
    k.block([0.35,15.65,0.,1.15,0.8,15.2],DARK);
    k.block([0.55,15.45,1.15,5.75,1.1,14.9],RED);
    k.block([0.45,15.55,5.75,6.25,0.85,15.15],GOLD);
    for (j,color) in [ROSE,GRAY,[0.59,0.57,0.49]].into_iter().enumerate(){
        let x=0.87+j as f32*5.0;
        k.block([x,x+4.6,6.25,6.62,1.8,13.8],DARK);
        for z in [2.3,8.1]{
            let bright=[(color[0]+0.16).min(1.),(color[1]+0.16).min(1.),(color[2]+0.16).min(1.)];
            k.block([x+0.28,x+4.32,6.62,7.32,z,z+4.7],color);
            k.block([x+0.45,x+4.15,7.32,7.44,z+0.26,z+4.44],bright);
            k.face([[x+0.65,7.45,z+0.60],[x+0.65,7.45,z+1.22],[x+3.85,7.45,z+4.05],[x+3.85,7.45,z+3.45]],WHITE);
        }
    }
}
pub(super) fn append(mesh:&mut TerrainMeshData,g:&GridGeometry,plots:&[Plot]) {
    let Some(p)=plots.first().map(|p|&plans()[p.plan])else{return;};
    if !source(p){return;}
    for (i,&[x,z,w,h]) in RECTS.iter().enumerate(){
        let group=plots.iter().filter(|q|(x..x+w).contains(&q.x)&&(z..z+h).contains(&q.z)&&q.role==role(i,q.x)&&q.indices(g.width).iter().all(|&j|mesh.authored_cells[j]==Some("northstar/room-relief"))).collect::<Vec<_>>();
        if group.len()!=w*h{continue;}
        let mut k=link::model(mesh,g,&group,finish(&p.style));let start=k.mesh.solid.positions.len();
        match i{0=>display(&mut k),1=>saw(&mut k),2=>prep(&mut k),_=>samples(&mut k)}
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        let end=k.mesh.solid.positions.len();k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
#[cfg(test)]mod tests {
    use super::*;
    #[test]fn exact_granite_sets_are_not_open_aisle(){
        let p=plans().iter().find(|p|p.map=="MnStCloudGraniteWorks").unwrap();
        assert!(source(p));
        assert_eq!((0..p.height).flat_map(|z|(0..p.width).map(move|x|(x,z))).filter(|&(x,z)|owns(p,x,z)).count(),32);
        assert!(!owns(p,9,4)&&!owns(p,9,8));
    }
}
