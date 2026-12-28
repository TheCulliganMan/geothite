//! Distinct furnished outdoor landmark models at exact original 2D plots.
use super::*;

const BRICK:[f32;4]=[0.60,0.14,0.12,1.];
const TRIM:[f32;4]=[0.83,0.74,0.56,1.];
const GOLD:[f32;4]=[0.83,0.54,0.17,1.];
const STONE:[f32;4]=[0.49,0.46,0.39,1.];
const IRON:[f32;4]=[0.21,0.25,0.26,1.];

struct Plot<'a>{mesh:&'a mut SurfaceMeshData,origin:Vec3,u:f32,winter:bool}
impl Plot<'_>{
    fn p(&self,x:f32,y:f32,z:f32)->Vec3{self.origin+Vec3::new(x,y,z)*self.u}
    fn b(&mut self,q:[f32;6],c:[f32;4]){let a=self.p(q[0],q[2],q[4]);let b=self.p(q[1],q[3],q[5]);boxy(self.mesh,[a.x,b.x,a.y,b.y,a.z,b.z],c);}
    fn ball(&mut self,q:[f32;3],r:[f32;3],c:[f32;4]){let p=self.p(q[0],q[1],q[2]);ellipsoid(self.mesh,p,Vec3::from_array(r)*self.u,c,16);}
    fn face(&mut self,q:[[f32;3];4],c:[f32;4],flip:bool){let mut a=q.map(|v|self.p(v[0],v[1],v[2]));if flip {a.reverse();}paint(self.mesh,a,c);}
    fn ring(&self,c:[f32;2],r:f32,y:f32,i:usize,n:usize)->[f32;3]{let a=i as f32*TAU/n as f32;[c[0]+r*a.cos(),y,c[1]+r*a.sin()]}
    fn course(&mut self,c:[f32;2],r0:f32,r1:f32,y0:f32,y1:f32,ink:[f32;4]){
        for i in 0..24 {let j=(i+1)%24;let q=[self.ring(c,r0,y0,j,24),self.ring(c,r0,y0,i,24),self.ring(c,r1,y1,i,24),self.ring(c,r1,y1,j,24)];self.face(q,if i%4==0{tint(ink,0.88)}else{ink},false);}
    }
}

fn nelson(m:&mut Plot<'_>){
    // Red gambrel barn with visible high hayloft and white X shutter braces;
    // real high cylindrical silo to its right (never a second warp).
    let roof=[0.21,0.25,0.29,1.];let glass=[0.14,0.35,0.42,1.];
    m.b([0.7,8.65,0.,0.34,3.1,12.25],STONE);
    m.b([0.95,8.35,0.34,4.85,3.28,12.08],BRICK);
    for y in [0.7,1.35,2.1,2.85,3.6,4.4] {m.b([0.94,8.36,y,y+0.043,12.08,12.11],tint(BRICK,0.73));}
    for x in [1.0,4.45,8.13] {m.b([x,x+0.17,0.34,4.85,12.08,12.22],TRIM);}
    for x in [1.7,3.8,6.15]{m.b([x,x+1.55,1.85,3.55,12.1,12.22],TRIM);m.b([x+0.12,x+1.43,2.0,3.42,12.22,12.27],glass);m.b([x+0.73,x+0.8,2.,3.42,12.27,12.31],TRIM);}
    let contour=[(0.62,4.8),(1.8,7.15),(3.35,8.15),(5.95,8.15),(7.45,7.15),(8.72,4.8)];
    for k in 0..contour.len()-1 {let (x,y)=contour[k];let (a,b)=contour[k+1];
        m.face([[x,y,3.05],[a,b,3.05],[a,b,12.5],[x,y,12.5]],roof,true);
        if m.winter {m.face([[x+0.045,y+0.12,3.12],[a-0.045,b+0.12,3.12],[a-0.045,b+0.12,12.42],[x+0.045,y+0.12,12.42]],SNOW,true);}
        // Gable ends close the actual roof volume without an invented door.
        for z in [3.28,12.08] {m.face([[x,4.75,z],[a,4.75,z],[a,b,z],[x,y,z]],BRICK,z<4.);}
    }
    m.b([3.3,6.0,5.12,7.24,12.09,12.25],TRIM);
    m.b([3.5,5.8,5.29,7.04,12.25,12.30],[0.13,0.10,0.09,1.]);
    for x in [3.55,4.1,4.65,5.2,5.65] {m.ball([x,5.72,12.33],[0.29,0.39,0.13],GOLD);}
    // Side shutters/braces retain the red painted panel, white structure.
    for x in [2.15,6.12] {m.b([x,x+0.9,5.26,6.81,12.13,12.3],tint(BRICK,0.65));for j in 0..8 {let u=x+0.06+j as f32*0.11;let h=j as f32*0.18;m.b([u,u+0.105,5.32+h,5.48+h,12.30,12.34],TRIM);m.b([u,u+0.105,6.65-h,6.81-h,12.30,12.34],TRIM);}}
    let silo=[9.60,6.3];let metal=[0.31,0.36,0.39,1.];let silostone=[0.66,0.56,0.43,1.];
    m.course(silo,1.67,1.67,0.1,8.6,silostone);
    for y in [0.24,1.55,2.80,4.05,5.30,6.55,7.80,8.5]{m.course(silo,1.71,1.71,y,y+0.11,tint(silostone,0.72));}
    for (a,b,y,z) in [(1.75,1.56,8.58,9.12),(1.56,1.05,9.12,9.62),(1.05,0.13,9.62,10.18)]{m.course(silo,a,b,y,z,metal);if m.winter{m.course(silo,a,b,y+0.105,z+0.105,SNOW);}}
    m.ball([silo[0],10.2,silo[1]],[0.20,0.17,0.20],metal);
    for x in [10.0,10.7]{m.b([x,x+0.1,0.35,8.8,7.84,7.98],IRON);}for j in 0..12{let y=0.8+j as f32*0.66;m.b([10.,10.8,y,y+0.10,7.88,8.02],IRON);}
    for x in [8.5,9.65,10.75] {m.b([x,x+0.75,0.06,0.81,12.2,13.35],GOLD);for j in 0..3{let a=x+j as f32*0.25;m.b([a,a+0.07,0.07,0.82,12.2,13.35],tint(GOLD,0.66));}if m.winter{m.b([x,x+0.75,0.81,0.9,12.2,13.35],SNOW);}}
    for x in [0.65,2.6,4.55,6.5,8.45,10.4,11.35]{m.b([x-0.10,x+0.1,0.,1.15,14.32,14.56],WOOD);if m.winter{m.b([x-0.15,x+0.15,1.15,1.23,14.27,14.61],SNOW);}}
    for y in [0.3,0.85]{m.b([0.55,11.45,y,y+0.14,14.35,14.53],WOOD);if m.winter{m.b([0.55,11.45,y+0.14,y+0.20,14.33,14.55],SNOW);}}
}

fn timber_log(m:&mut Plot<'_>,x:f32,y:f32,z:f32,r:f32,depth:f32,snow_top:bool){
    let bark=[0.40,0.22,0.12,1.];let grain=[0.81,0.54,0.25,1.];
    for i in 0..16 {let a=i as f32*TAU/16.;let b=(i+1)as f32*TAU/16.;let q=[[x+r*a.cos(),y+r*a.sin(),z],[x+r*b.cos(),y+r*b.sin(),z],[x+r*b.cos(),y+r*b.sin(),z+depth],[x+r*a.cos(),y+r*a.sin(),z+depth]];m.face(q,tint(bark,0.82+(i%4)as f32*0.1),false);
        if m.winter&&snow_top&&a.sin()>0.45&&b.sin()>0.45{let q=q.map(|[x,y,z]|[x,y+0.09,z]);m.face(q,SNOW,false);}}
    m.ball([x,y,z+depth],[r,r,0.07],grain);m.ball([x,y,z+depth+0.05],[r*0.56,r*0.56,0.035],bark);m.ball([x,y,z+depth+0.07],[r*0.38,r*0.38,0.03],grain);
}
fn exhibit(m:&mut Plot<'_>){
    // Exact native 4×3 metatile monument: dimensional lumber sled and carved
    // woodsman tableau. It is not a live NPC or any new traversable terrain.
    m.b([0.32,15.68,0.,0.42,1.0,10.7],STONE);
    if m.winter{m.b([0.35,15.65,0.42,0.50,1.03,10.67],SNOW);}
    for z in [3.25,8.15] {m.b([0.85,9.0,0.5,0.73,z,z+0.33],IRON);m.b([0.85,1.28,0.73,0.98,z,z+0.33],IRON);}
    m.b([1.3,8.68,0.76,1.05,2.6,9.0],WOOD);for x in [1.5,8.05]{m.b([x,x+0.24,1.05,3.1,2.6,9.0],WOOD);if m.winter{m.b([x,x+0.24,3.1,3.19,2.6,9.0],SNOW);}}
    for (row,count,start) in [(0,5,2.0),(1,4,2.65),(2,3,3.3)] {for j in 0..count {timber_log(m,start+j as f32*1.27,1.67+row as f32*1.05,3.15,0.64,5.45,row==2);}}
    let jeans=[0.15,0.25,0.39,1.];let red=[0.62,0.12,0.13,1.];let dark=[0.25,0.13,0.10,1.];let skin=[0.70,0.48,0.26,1.];
    for x in [10.05,12.45]{m.b([x,x+1.52,0.52,1.2,6.85,9.0],dark);m.b([x+0.16,x+1.4,1.2,3.55,6.9,8.15],jeans);}
    m.b([10.0,14.12,3.4,6.25,6.45,8.65],red);
    for j in 0..5 {let x=10.04+j as f32*0.82;for k in 0..4{if (j+k)%2==0{let y=3.45+k as f32*0.69;m.b([x,x+0.72,y,y+0.62,8.65,8.72],tint(red,0.52));}}}
    m.b([10.0,14.12,3.42,3.62,8.62,8.82],dark);m.b([11.6,12.5,3.43,3.63,8.82,8.90],GOLD);
    m.b([8.9,10.1,4.58,5.53,6.65,8.0],red);m.ball([8.68,4.82,7.37],[0.51,0.44,0.45],skin);m.b([14.05,15.0,3.92,5.35,6.75,8.05],red);m.ball([14.53,3.85,7.4],[0.47,0.52,0.45],skin);
    m.ball([12.1,7.03,7.5],[1.19,1.19,1.10],skin);m.ball([12.1,6.7,8.4],[0.77,0.63,0.30],dark);
    for x in [11.58,12.60]{m.ball([x,7.22,8.48],[0.135,0.15,0.06],dark);}
    m.ball([12.1,7.95,7.5],[1.32,0.32,1.2],dark);m.ball([12.1,8.23,7.5],[1.02,0.54,0.96],red);
    if m.winter {m.ball([12.1,8.64,7.5],[0.70,0.16,0.66],SNOW);for x in [10.1,13.1]{m.b([x,x+0.9,6.25,6.35,6.6,7.6],SNOW);}}
    m.b([8.37,8.95,3.4,4.72,7.1,7.67],IRON);m.b([8.45,8.87,3.55,4.55,7.16,7.62],[0.92,0.62,0.18,1.]);
}

pub(super) fn append(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,claimed:&mut[bool],reserved:&[bool],by_map:&HashMap<(&str,IVec2),usize>){
    for (map,bank,origin,w,d,label) in [("MnR01C00R00","mn_outdoor_johto_stairs",IVec2::new(88,8),12,16,"northstar/nelson-barn-silo"),("MnBemidji","mn_winter_bemidji",IVec2::new(32,60),16,12,"northstar/bemidji-logging-exhibit")]{
        let Some(plot)=(0..w*d).map(|j|{let p=origin+IVec2::new(j%w,j/w);let &i=by_map.get(&(map,p))?;let s=&cells[i].source;
            (!claimed[i]&&!reserved[i]&&mesh.authored_cells[i].is_none()&&s.tileset_id.as_ref()==bank&&crystal_core::northstar::winter_scenery::outdoor_landmark(map,bank,p.x,p.y,s.metatile_id,s.subtile_row as usize,s.subtile_column as usize,s.tile_index)).then_some(i)
        }).collect::<Option<Vec<_>>>()else{continue;};
        let base=mesh.footing_heights[plot[0]];if plot.iter().any(|&i|(mesh.footing_heights[i]-base).abs()>0.001){continue;}
        let winter=snow(frame,map,origin+IVec2::new(w/2,d/2));let (x,_,z,_)=g.bounds(plot[0]%g.width,plot[0]/g.width);let u=g.tile_width.min(g.tile_height);
        for i in plot {let (a,b,c,e)=g.bounds(i%g.width,i/g.width);ground(&mut mesh.solid,[a,b,c,e],base,winter);claimed[i]=true;mesh.authored_cells[i]=Some(label);}
        let mut m=Plot{mesh:&mut mesh.solid,origin:Vec3::new(x,base,z),u,winter};if map=="MnBemidji"{exhibit(&mut m);}else{nelson(&mut m);}
    }
}

#[cfg(test)]mod tests{use super::*;#[test]fn authored_mill_props_have_real_opaque_geometry_and_extra_winter_surfaces(){for model in [nelson as fn(&mut Plot<'_>),exhibit]{let mut clear=SurfaceMeshData::default();let mut snow=SurfaceMeshData::default();for (mesh,winter) in [(&mut clear,false),(&mut snow,true)]{model(&mut Plot{mesh,origin:Vec3::ZERO,u:8.,winter});}assert!(clear.positions.len()>500);assert!(snow.positions.len()>clear.positions.len());assert_eq!(clear.positions.len(),clear.normals.len());assert!(snow.colors.iter().any(|&c|c==SNOW));}}}
