//! Source-authorized rock erosion and very low pioneer vegetation on the two
//! existing Route 20 islands. Their original terrain heights, water, forest
//! outlines, encounters, collision and source ownership are never changed.
use super::{GridGeometry,TerrainMeshData,SurfaceMeshData,append_quad_colors,append_solid_quad,new_bark};
use crystal_render_api::{VisualWorldFrame,VisualTile,route20_islands::{self as art,Phase,Ink}};
use bevy::prelude::Vec3;
#[derive(Clone,Copy)]
struct Binding {phase:Phase,local:[i32;2],snow:bool}
fn binding(frame:&VisualWorldFrame,t:&VisualTile)->Option<Binding>{
    let map=frame.scenery_map_at(t.column,t.row);
    let o=frame.scenery_grid_origin_at(t.column,t.row);
    let local=[o.x+t.column as i32,o.y+t.row as i32];
    let phase=art::phase(map,local)?;
    let s=&t.source;
    if !phase.matches(&s.tileset_id,s.metatile_id,s.tile_index)
        || usize::from(s.subtile_column)!=local[0].rem_euclid(4) as usize
        || usize::from(s.subtile_row)!=local[1].rem_euclid(4) as usize {return None;}
    Some(Binding{phase,local,snow:crate::minnesota::frame_snow_cover(frame,map,[local[0] as f32+0.5,local[1] as f32+0.5])>=0.5})
}
fn cell(g:&GridGeometry,p:[f32;3])->Option<usize>{
    let (x,z)=(((p[0]-g.origin_x)/g.tile_width).floor()as isize,((p[2]-g.origin_z)/g.tile_height).floor()as isize);
    (x>=0&&z>=0&&x<g.width as isize&&z<g.height as isize).then(||z as usize*g.width+x as usize)
}
fn color(b:Binding,g:&GridGeometry,i:usize,p:[f32;3],old:[f32;4],top:bool)->[f32;4]{
    let (w,_,n,_)=g.bounds(i%g.width,i/g.width);
    let x=b.local[0]*8+(((p[0]-w)*8./g.tile_width).floor() as i32).clamp(0,7);
    let z=b.local[1]*8+(((p[2]-n)*8./g.tile_height).floor() as i32).clamp(0,7);
    let ink=if top {art::top_ink(b.phase.island,[x,z])}else{Ink::Fissure};
    let mut target=art::linear_color(b.phase.island,b.snow,ink);
    let grain=new_bark::meadow_noise(x as f32/19.,z as f32/19.)*0.065;
    let amount=if top {0.83}else{0.50};
    for k in 0..3 {target[k]=(target[k]+grain).clamp(0.,1.);}
    std::array::from_fn(|k|if k==3 {old[k]}else{old[k]*(1.-amount)+target[k]*amount})
}
fn quad_foot(g:&GridGeometry,indices:[usize;4],surface:&SurfaceMeshData,mesh_footing:&[f32],i:usize)->bool{
    let (w,e,n,s)=g.bounds(i%g.width,i/g.width);
    let h=mesh_footing[i];let eps=g.tile_height*0.025;
    indices.iter().all(|&v|{
        let [x,y,z]=surface.positions[v];
        surface.normals[v][1]>0.85&&(y-h).abs()<eps&&x>=w-eps&&x<=e+eps&&z>=n-eps&&z<=s+eps
    })
}
fn supported(p:[f32;2],faces:&[[[f32;2];3]])->bool{
    faces.iter().any(|t|{
        let cross=|a:[f32;2],b:[f32;2],q:[f32;2]|(b[0]-a[0])*(q[1]-a[1])-(b[1]-a[1])*(q[0]-a[0]);
        let d=[cross(t[0],t[1],p),cross(t[1],t[2],p),cross(t[2],t[0],p)];
        cross(t[0],t[1],t[2]).abs()>0.0001 &&
            (d.iter().all(|v|*v>=-0.0001)||d.iter().all(|v|*v<=0.0001))
    })
}
fn brush(out:&mut SurfaceMeshData,center:Vec3,u:f32,b:Binding) {
    let dark=art::linear_color(b.phase.island,b.snow,Ink::Needles);
    let light=art::linear_color(b.phase.island,b.snow,Ink::Lichen);
    // Small prostrate pine/juniper fans, rooting at their true native cap
    // datum. Entire plant is below half a source tile and never blocks play.
    for i in 0..6 {
        let a=i as f32*std::f32::consts::TAU/6.;
        let dir=Vec3::new(a.cos(),0.,a.sin());
        let across=Vec3::new(-a.sin(),0.,a.cos());
        let tip=center+dir*u*0.17+Vec3::Y*u*(0.12+0.035*(i%3)as f32);
        let left=center+dir*u*0.07-across*u*0.065+Vec3::Y*u*0.04;
        let right=center+dir*u*0.07+across*u*0.065+Vec3::Y*u*0.04;
        let crest=center+dir*u*0.075+Vec3::Y*u*0.21;
        for (pts,c) in [([left,tip,crest,left],light),([right,crest,tip,right],dark)] {
            let n=(pts[1]-pts[0]).cross(pts[2]-pts[0]).normalize_or_zero();
            append_solid_quad(out,pts.map(|p|p.to_array()),n.to_array(),[c[0],c[1],c[2],1.]);
        }
    }
}
pub(super) fn finish(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry) {
    if art::island(&frame.map_id).is_none()&&!frame.source_regions.iter().any(|r|art::island(&r.map_id).is_some()){return;}
    if cells.len()!=g.width*g.height||mesh.footing_heights.len()!=cells.len(){return;}
    let bindings:Vec<_>=cells.iter().map(|t|binding(frame,t)).collect();
    let mut tops:Vec<Vec<[[f32;2];3]>>=vec![Vec::new();cells.len()];
    // Existing native mineral faces already own their exact geometry. Refine
    // their color without moving, adding height or reassigning material tags.
    for i in 0..mesh.solid.positions.len() {
        if mesh.solid.uvs[i][0]>=-9000.{continue;}
        let p=mesh.solid.positions[i];
        let n=mesh.solid.normals[i];
        let probe=[p[0]-n[0]*g.tile_width*0.002,p[1],p[2]-n[2]*g.tile_height*0.002];
        let Some(j)=cell(g,probe)else{continue;};
        let Some(b)=bindings[j]else{continue;};
        let top=b.phase.floor&&n[1]>0.7;
        mesh.solid.colors[i]=color(b,g,j,p,mesh.solid.colors[i],top);
    }
    // Actual triangle support is the authority for any tiny texture strip
    // or plant. Require every point to be at the source walking datum, so
    // a sloped/rounded cap can never emit a floating decal from one vertex.
    for tri in mesh.solid.indices.chunks_exact(3) {
        let ids=[tri[0],tri[1],tri[2]].map(|v|v as usize);
        if ids.iter().any(|&i|i>=mesh.solid.positions.len()){continue;}
        let p=ids.map(|i|mesh.solid.positions[i]);
        let center=std::array::from_fn(|axis|p.iter().map(|q|q[axis]).sum::<f32>()/3.);
        let Some(j)=cell(g,center) else{continue;};
        if bindings[j].is_none_or(|b|!b.phase.floor) {continue;}
        if ids.iter().all(|&i|mesh.solid.normals[i][1]>0.85 &&
            (mesh.solid.positions[i][1]-mesh.footing_heights[j]).abs()<g.tile_height*0.015) {
            tops[j].push(p.map(|q|[q[0],q[2]]));
        }
    }
    // Some older west cap squares were deliberately authored with private
    // FLOOR drawings. Replace only surviving full, level, unclaimed quads at
    // their real published footing. Keep source buffers and unrelated indices.
    let old=std::mem::take(&mut mesh.textured.indices);
    let mut i=0;
    let mut covered=vec![false;cells.len()];
    while i<old.len() {
        let mut taken=false;
        if i+6<=old.len() {
            let q=&old[i..i+6];
            if q[0]==q[3]&&q[2]==q[4] {
                let ids=[q[0],q[1],q[2],q[5]].map(|v|v as usize);
                if ids.iter().all(|&v|v<mesh.textured.positions.len()) {
                    let p=ids.map(|v|mesh.textured.positions[v]);
                    let center=std::array::from_fn(|k|p.iter().map(|v|v[k]).sum::<f32>()/4.);
                    if let Some(j)=cell(g,center)
                        && let Some(b)=bindings[j]
                        && b.phase.floor && !cells[j].priority && cells[j].animation_frames.is_none()
                        && mesh.authored_cells.get(j).is_none_or(Option::is_none)
                        && quad_foot(g,ids,&mesh.textured,&mesh.footing_heights,j)
                        && new_bark::sampled_cell(&ids.map(|v|mesh.textured.uvs[v]),g)==Some(j)
                    {
                        if !covered[j]{
                            let colors=std::array::from_fn(|k|color(b,g,j,p[k],mesh.textured.colors[ids[k]],true));
                            append_quad_colors(&mut mesh.solid,p,[0.,1.,0.],[crate::scenery_finish::ATLAS_PAINT_UV;4],colors);
                            covered[j]=true;
                            let q=p.map(|v|[v[0],v[2]]);
                            tops[j].extend([[q[0],q[1],q[2]],[q[0],q[2],q[3]]]);
                        }
                        i+=6;taken=true;
                    }
                }
            }
        }
        if !taken {
            let end=(i+3).min(old.len());
            mesh.textured.indices.extend_from_slice(&old[i..end]);i=end;
        }
    }
    for (j,b) in bindings.into_iter().enumerate() {
        let Some(b)=b else{continue;};
        if tops[j].is_empty()||!b.phase.floor||cells[j].priority {continue;}
        let (w,_,n,_)=g.bounds(j%g.width,j/g.width);
        let h=mesh.footing_heights[j];
        // Small clamped material fissures and lichen are drawn only on
        // surfaces whose real footing was proved, not raw source walls.
        // The narrow shadow/lichen wash lies just above the actual cap.
        let u=g.tile_width/8.;
        let v=g.tile_height/8.;
        for z in 0..8 {
            let mut x=0;
            while x<8 {
                let ink=art::top_ink(b.phase.island,[b.local[0]*8+x,b.local[1]*8+z]);
                if !matches!(ink,Ink::Fissure|Ink::Lichen){x+=1;continue;}
                let start=x;x+=1;
                while x<8&&art::top_ink(b.phase.island,[b.local[0]*8+x,b.local[1]*8+z])==ink{x+=1;}
                let c=art::linear_color(b.phase.island,b.snow,ink);
                let y=h+g.tile_height*0.004;
                let a=w+start as f32*u;let e=w+x as f32*u;
                let nn=n+(z as f32+0.22)*v;let ss=n+(z as f32+0.78)*v;
                if ![[a,nn],[a,ss],[e,ss],[e,nn],[(a+e)*0.5,(nn+ss)*0.5]].into_iter()
                    .all(|p|supported(p,&tops[j])) {continue;}
                append_solid_quad(&mut mesh.solid,[[a,y,nn],[a,y,ss],[e,y,ss],[e,y,nn]],
                    [0.,1.,0.],[c[0],c[1],c[2],1.]);
            }
        }
        for &p in art::scrub_centers(b.phase.island) {
            if [p[0]/8,p[1]/8]!=b.local {continue;}
            let center=Vec3::new(w+(p[0]%8)as f32*g.tile_width/8.,h+g.tile_height*0.006,n+(p[1]%8)as f32*g.tile_height/8.);
            let u=g.tile_width.min(g.tile_height);
            if [[center.x,center.z],[center.x-u*0.18,center.z],[center.x+u*0.18,center.z],
                [center.x,center.z-u*0.18],[center.x,center.z+u*0.18]].into_iter()
                .all(|p|supported(p,&tops[j])) {
                brush(&mut mesh.solid,center,u,b);
            }
        }
    }
}


#[cfg(test)]
#[test]
fn ornament_support_requires_an_actual_non_degenerate_floor_triangle() {
    let a=[[0.,0.],[0.,8.],[8.,8.]];
    let b=[[0.,0.],[8.,8.],[8.,0.]];
    assert!(supported([4.,4.],&[a,b]));
    assert!(supported([7.9,0.1],&[a,b]));
    assert!(!supported([8.1,4.],&[a,b]));
    assert!(!supported([4.,4.],&[[[0.,0.];3]]));
    assert!(!supported([4.,4.],&[]));
}
