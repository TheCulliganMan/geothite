//! Source-authenticated little winter houses. The host publishes each of 16
//! exact phases only for a frozen, collision-backed two-movement-cell footprint.
//! No summer matching, no arbitrary building guesses, no fishing-hole ownership.
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_solid_quad, ice_ground, modeled_interiors::architecture_box};
use bevy::prelude::Vec3;
use crystal_render_api::{VisualTile, VisualWorldFrame};

const BANK: &str = "mn_live_ice_shack";
#[derive(Clone,Copy,Debug)]
pub(super) struct Shack { x:usize, z:usize, style:u16, origin:[i32;2] }
impl Shack {
    fn cells(self, width:usize) -> impl Iterator<Item=usize> {
        (0..4).flat_map(move |z|(0..4).map(move |x|(self.z+z)*width+self.x+x))
    }
}
fn authentic(cells:&[&VisualTile], g:&GridGeometry, x:usize,z:usize,style:u16) -> bool {
    if style>2 || x+4>g.width || z+4>g.height {return false;}
    (0..4).all(|dz| (0..4).all(|dx| {
        let t=cells[(z+dz)*g.width+x+dx];let s=&t.source;
        s.tileset_id.as_ref()==BANK && s.metatile_id==style
            && usize::from(s.subtile_column)==dx && usize::from(s.subtile_row)==dz
            && s.tile_index==style*16+(dz*4+dx) as u16 && t.animation_frames.is_none()
    }))
}
pub(super) fn reserve(frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,reserved:&mut[bool])->Vec<Shack>{
    let mut out=Vec::new();
    for (i,tile) in cells.iter().enumerate() {
        let s=&tile.source;
        if s.tileset_id.as_ref()!=BANK || s.subtile_column!=0 || s.subtile_row!=0 {continue;}
        let (x,z)=(i%g.width,i/g.width);
        if !authentic(cells,g,x,z,s.metatile_id) {continue;}
        let map=frame.scenery_map_at(tile.column,tile.row);
        let prop=Shack{x,z,style:s.metatile_id,origin:frame.scenery_grid_origin_at(tile.column,tile.row).to_array()};
        if prop.cells(g.width).any(|j|reserved[j] || frame.scenery_map_at(cells[j].column,cells[j].row)!=map) {continue;}
        for j in prop.cells(g.width){reserved[j]=true;}
        out.push(prop);
    }
    out
}
struct Kit<'a>{out:&'a mut SurfaceMeshData,base:[f32;2],unit:[f32;3]}
impl Kit<'_>{
    fn pt(&self,[x,y,z]:[f32;3])->[f32;3]{[self.base[0]+x*self.unit[0],y*self.unit[1],self.base[1]+z*self.unit[2]]}
    fn bx(&mut self,b:[f32;6],paint:[f32;3]){
        let p=self.pt([b[0],b[2],b[4]]);let q=self.pt([b[1],b[3],b[5]]);
        architecture_box(self.out,[p[0],q[0],p[1],q[1],p[2],q[2]],paint);
    }
    fn quad(&mut self,p:[[f32;3];4],color:[f32;3]){
        let pts=p.map(|v|self.pt(v));
        let n=(Vec3::from_array(pts[1])-Vec3::from_array(pts[0])).cross(Vec3::from_array(pts[2])-Vec3::from_array(pts[0])).normalize_or_zero();
        append_solid_quad(self.out,pts,n.to_array(),[color[0],color[1],color[2],1.]);
    }
    fn tri(&mut self,p:[[f32;3];3],color:[f32;3]){
        let pts=p.map(|v|self.pt(v));let n=(Vec3::from_array(pts[1])-Vec3::from_array(pts[0])).cross(Vec3::from_array(pts[2])-Vec3::from_array(pts[0])).normalize_or_zero();
        // The terrain buffers retain four vertices per face for clipping.
        append_solid_quad(self.out,[pts[0],pts[1],pts[2],pts[0]],n.to_array(),[color[0],color[1],color[2],1.]);
    }
    fn model(&mut self,style:u16){
        let body=match style{0=>[0.48,0.13,0.095],1=>[0.15,0.31,0.22],_=>[0.62,0.38,0.14]};
        let warm=[0.91,0.65,0.29];let dark=[0.065,0.095,0.116];let trim=[0.63,0.72,0.72];let snow=[0.82,0.91,0.94];let roof=[0.26,0.36,0.43];
        // Real skids, insulated siding, corner trim and fixed window sash.
        for x in [0.55,3.17] {self.bx([x,x+0.23,0.04,0.17,0.25,3.83],dark);}
        self.bx([0.36,3.64,0.16,0.34,0.38,3.62],dark);
        self.bx([0.43,3.57,0.34,2.13,0.47,3.55],body);
        for x in [0.45,3.47] { self.bx([x,x+0.1,0.30,2.15,0.45,3.57],trim); }
        for y in [0.62,0.99,1.36,1.74] {
            for z in [0.444,3.55] {self.bx([0.45,3.55,y,y+0.027,z,z+0.019],dark);}
            for x in [0.410,3.57] {self.bx([x,x+0.019,y,y+0.027,0.48,3.52],dark);}
        }
        // A proper recessed-looking door, latch and window. All details stay
        // on the house's own foundation, never the free access ring outside it.
        self.bx([2.19,3.15,0.33,1.91,3.55,3.59],trim);
        self.bx([2.29,3.05,0.36,1.82,3.59,3.63],dark);
        self.bx([2.95,3.01,0.95,1.03,3.63,3.67],warm);
        self.bx([0.83,1.81,1.07,1.79,3.55,3.61],trim);
        self.bx([0.94,1.70,1.16,1.69,3.61,3.64],warm);
        self.bx([1.28,1.34,1.16,1.69,3.64,3.66],dark);
        self.bx([0.94,1.70,1.40,1.46,3.64,3.66],dark);
        self.bx([3.57,3.61,1.2,1.79,1.35,2.33],trim);
        self.bx([3.61,3.64,1.31,1.69,1.47,2.21],warm);
        self.bx([3.64,3.66,1.31,1.69,1.81,1.87],dark);
        // Two continuous, pitched snow-laden roof planes and both gables.
        self.tri([[0.43,2.13,3.55],[3.57,2.13,3.55],[2.,2.91,3.55]],body);
        self.tri([[3.57,2.13,0.47],[0.43,2.13,0.47],[2.,2.91,0.47]],body);
        let left=[[0.23,2.09,0.25],[0.23,2.09,3.75],[2.,2.97,3.75],[2.,2.97,0.25]];
        let right=[[2.,2.97,0.25],[2.,2.97,3.75],[3.77,2.09,3.75],[3.77,2.09,0.25]];
        self.quad(left,roof);self.quad(right,roof);
        for plane in [left,right] {self.quad(plane.map(|[x,y,z]|[x,y+0.11,z]),snow);}
        for x in [0.23,3.66] { self.bx([x,x+0.11,2.08,2.25,0.25,3.75],trim); }
        // Metal ridge flashing, little capped stove pipe and short sill.
        self.bx([1.96,2.04,3.05,3.12,0.25,3.75],trim);
        self.bx([2.48,2.77,2.68,3.39,0.83,1.11],dark);
        self.bx([2.38,2.87,3.39,3.47,0.73,1.21],trim);
        self.bx([2.20,3.18,0.12,0.26,3.54,3.92],dark);
    }
}
pub(super) fn append(mesh:&mut TerrainMeshData,g:&GridGeometry,props:&[Shack],claimed:&mut[bool]){
    for &p in props {
        if p.cells(g.width).any(|i|claimed[i]||mesh.authored_cells[i].is_some()){continue;}
        for j in p.cells(g.width){
            let (w,e,n,s)=g.bounds(j%g.width,j/g.width);
            ice_ground::append_lake(&mut mesh.solid,[[w,0.,n],[w,0.,s],[e,0.,s],[e,0.,n]],g,p.origin);
            claimed[j]=true;mesh.authored_cells[j]=Some("winter/ice-fishing-shack");mesh.footing_heights[j]=0.;
        }
        let (w,_,n,_)=g.bounds(p.x,p.z);let first=mesh.solid.positions.len();
        Kit{out:&mut mesh.solid,base:[w,n],unit:[g.tile_width,g.tile_height,g.tile_height]}.model(p.style);
        mesh.solid.cutaway_ranges.push(first..mesh.solid.positions.len());
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crystal_render_api::VisualTileSource;
    #[test]
    fn full_source_roles_only_and_model_stays_inside_footprint(){
        let g=GridGeometry{width:4,height:4,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let mut tiles=(0..16).map(|i|VisualTile{column:(i%4) as u32,row:(i/4) as u32,source:VisualTileSource{tileset_id:BANK.into(),metatile_id:1,subtile_column:(i%4) as u8,subtile_row:(i/4) as u8,tile_index:16+i as u16},texture:Default::default(),animation_frames:None,priority:false}).collect::<Vec<_>>();
        assert!(authentic(&tiles.iter().collect::<Vec<_>>(),&g,0,0,1));
        tiles[5].source.tileset_id="mn_live_ice_hole".into();
        assert!(!authentic(&tiles.iter().collect::<Vec<_>>(),&g,0,0,1));
        tiles[5].source.tileset_id="mn_live_water".into();
        assert!(!authentic(&tiles.iter().collect::<Vec<_>>(),&g,0,0,1));
        for style in 0..3 {let mut m=SurfaceMeshData::default();Kit{out:&mut m,base:[0.,0.],unit:[1.;3]}.model(style);
            assert!(m.positions.len()>100 && m.positions.iter().any(|p|p[1]>3.));
            assert!(m.positions.iter().all(|[x,y,z]| x.is_finite()&&y.is_finite()&&z.is_finite()&&(0.0..=4.0).contains(x)&&(0.0..=4.0).contains(z)));
        }
    }
}
