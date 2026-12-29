//! Actual native Route15 16×16 source cell bridge. Physical geometry only.
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, VisualTile, VisualWorldFrame, modeled_exteriors::bridge_craft_block,
    prairie_timber,
};
use crate::profile::CellShape;
use bevy::prelude::IVec2;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Deck,
    InnerRail,
    OuterRail,
}
fn drawing(block: u16) -> Option<[u16; 16]> {
    Some(match block {
        0x86 => [
            126, 97, 126, 99, 127, 96, 97, 126, 96, 126, 127, 98, 97, 127, 96, 126,
        ],
        0xab => [
            144, 145, 144, 146, 144, 144, 147, 144, 122, 123, 114, 115, 124, 125, 118, 119,
        ],
        0xac => [
            144, 145, 144, 146, 144, 144, 147, 144, 112, 113, 114, 115, 116, 117, 118, 119,
        ],
        0xad => [
            144, 145, 144, 146, 144, 144, 147, 144, 112, 113, 114, 115, 116, 117, 118, 119,
        ],
        0xae => [
            144, 145, 144, 146, 144, 144, 147, 144, 112, 113, 122, 123, 116, 117, 124, 125,
        ],
        0xaf => [
            122, 123, 130, 131, 124, 125, 134, 135, 136, 137, 138, 139, 144, 147, 144, 144,
        ],
        0xb0 => [
            128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 144, 147, 144, 144,
        ],
        0xb1 => [
            128, 129, 122, 123, 132, 133, 124, 125, 136, 137, 138, 139, 144, 147, 144, 144,
        ],
        _ => return None,
    })
}
fn native(p: IVec2) -> Option<(u16, u16, Role)> {
    let bx = p.x.div_euclid(4);
    let bz = p.y.div_euclid(4);
    if !(19..=22).contains(&bx) {
        return None;
    }
    let row = p.y.rem_euclid(4);
    let col = p.x.rem_euclid(4);
    let (block, role) = match (bz, row) {
        (12, 2) => (0xab + (bx - 19) as u16, Role::OuterRail),
        (12, 3) => (0xab + (bx - 19) as u16, Role::InnerRail),
        (13 | 14, _) => (0x86, Role::Deck),
        (15, 0 | 1) => {
            let b = match bx {
                19 => 0xaf,
                20 | 21 => 0xb0,
                _ => 0xb1,
            };
            (
                b,
                if row == 1 {
                    Role::OuterRail
                } else {
                    Role::InnerRail
                },
            )
        }
        _ => return None, // original WATER rows, including painted support reflections
    };
    Some((block, drawing(block)?[(row * 4 + col) as usize], role))
}

fn rail(mesh: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, snow: bool) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let unit = u.min(v);
    let north = p.y == 50;
    // Both physical side rails sit wholly in authenticated blocked outer
    // source rows, with intact deck plane directly beneath each course.
    let z = if north { n + 0.34 * v } else { s - 0.34 * v };
    let timber = [0.44, 0.25, 0.105];
    let beam = [0.24, 0.13, 0.063];
    let stone = [0.32, 0.35, 0.36];
    let cap = [0.52, 0.56, 0.56];
    let start = mesh.positions.len();
    bridge_craft_block(
        mesh,
        [w, e, -0.40 * unit, 0.04 * unit, z - v * 0.24, z + v * 0.24],
        0.035 * unit,
        beam,
        3.,
        unit,
    );
    for (h, thick) in [(0.43, 0.105), (0.83, 0.145)] {
        bridge_craft_block(
            mesh,
            [
                w,
                e,
                (h - thick * 0.5) * unit,
                (h + thick * 0.5) * unit,
                z - v * 0.105,
                z + v * 0.105,
            ],
            0.025 * unit,
            timber,
            3.,
            unit,
        );
    }
    let col = p.x - 76;
    if col == 0 || col == 15 {
        // The actual left and right outer 2×2 grey endposts are shared
        // across the two rail rows. Their cap stays inside the rail footprint.
        let (lo, hi) = if col == 0 {
            (w + 0.10 * u, w + 1.38 * u)
        } else {
            (e - 1.38 * u, e - 0.10 * u)
        };
        bridge_craft_block(
            mesh,
            [
                lo,
                hi,
                -0.54 * unit,
                0.91 * unit,
                z - v * 0.27,
                z + v * 0.27,
            ],
            0.065 * unit,
            stone,
            2.,
            unit,
        );
        bridge_craft_block(
            mesh,
            [
                lo - 0.035 * u,
                hi + 0.035 * u,
                0.91 * unit,
                1.10 * unit,
                z - v * 0.30,
                z + v * 0.30,
            ],
            0.048 * unit,
            cap,
            2.,
            unit,
        );
    } else if col % 4 == 0 {
        let c = w + u * 0.50;
        bridge_craft_block(
            mesh,
            [
                c - u * 0.14,
                c + u * 0.14,
                -0.68 * unit,
                1.0 * unit,
                z - v * 0.16,
                z + v * 0.16,
            ],
            0.018 * unit,
            beam,
            3.,
            unit,
        );
        bridge_craft_block(
            mesh,
            [
                c - u * 0.18,
                c + u * 0.18,
                0.94 * unit,
                1.045 * unit,
                z - v * 0.20,
                z + v * 0.20,
            ],
            0.022 * unit,
            timber,
            3.,
            unit,
        );
    }
    if snow {
        for i in start..mesh.positions.len() {
            if mesh.normals[i][1] > 0.70 {
                for c in 0..3 {
                    mesh.colors[i][c] = mesh.colors[i][c] * 0.24 + [0.82, 0.89, 0.93][c] * 0.76;
                }
            }
        }
    }
}

const SILL: &str = "northstar/shiner-exposed-sill";

// The original Shiner plan authored these as all-FLOOR threshold blocks,
// not BRIDGE_NS_DECK. The two source glyphs are mirrored 2px-wide bands
// with 6px of dry approach. Only their actual map-local phase is this sill.
fn sill_source(p: IVec2) -> Option<(u16, u16, bool)> {
    match (p.x, p.y) {
        (75, 52..=59) => Some((0x88, 108, true)),
        (92, 52..=59) => Some((0x89, 109, false)),
        (82, 28..=31) => Some((0x8d, 109, false)),
        _ => None,
    }
}

fn sill_floor(out: &mut SurfaceMeshData, g: &GridGeometry, b: [f32; 4], p: IVec2, east: bool, snow: bool) {
    let [w, e, n, s] = b;
    let u = e - w;
    let x = p.x as f32;
    let z = p.y as f32;
    let plane = |a: f32, d: f32| {
        [[w + a*u, 0., n], [w + a*u, 0., s], [w + d*u, 0., s], [w + d*u, 0., n]]
    };
    // Reconnect the plain six-pixel backing to the identical regional
    // path palette and world-anchored grain as the adjacent approach.
    let (a, d) = if east { (0., 0.75) } else { (0.25, 1.) };
    let phases = [[x+a,z], [x+a,z+1.], [x+d,z+1.], [x+d,z]];
    super::append_quad_colors(out, plane(a,d), [0.,1.,0.],
        phases.map(|[x,z]| [66000. + x, -60000. + z]),
        phases.map(|q| super::new_bark::regional_path_vertex("MnR15C00R00", Some(snow), q, g)));
    // The two-pixel timber strip runs along the true deck edge. Keep a
    // shallow, continuous bevel in pigment only; no step, checkerboard,
    // lip that can trap a player, or alternate bridge collision surface.
    let wood = if snow { [0.68,0.76,0.79,1.] } else { [0.47,0.32,0.18,1.] };
    for (lo, hi, shade) in [(0.,0.12,0.88),(0.12,0.88,1.),(0.88,1.,0.76)] {
        let (a,d) = if east { (0.75+0.25*lo,0.75+0.25*hi) } else { (0.25*(1.-hi),0.25*(1.-lo)) };
        let uv = [[a,0.],[a,1.],[d,1.],[d,0.]].map(|[u,v]| [u, crate::scenery_finish::TOWN_TIMBER_BASE + (z+v)*2.1]);
        let [r,g,b,_] = wood;
        super::append_quad_colors(out,plane(a,d),[0.,1.,0.],uv,[[r*shade,g*shade,b*shade,1.];4]);
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    t: &VisualTile,
    g: &GridGeometry,
    index: usize,
    shape: CellShape,
) -> bool {
    if frame.scenery_map_at(t.column, t.row) != "MnR15C00R00"
        || t.source.tileset_id.as_ref() != "mn_shiner_narrows"
        || mesh.authored_cells[index].is_some()
        || !matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
    {
        return false;
    }
    let p =
        frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32);
    if let Some((block, glyph, east)) = sill_source(p) {
        let src = &t.source;
        let source_p = frame.source_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        if t.priority || t.animation_frames.is_some()
            || frame.source_map_at(t.column, t.row) != "MnR15C00R00" || source_p != p
            || src.metatile_id != block || src.tile_index != glyph
            || src.subtile_column != p.x.rem_euclid(4) as u8
            || src.subtile_row != p.y.rem_euclid(4) as u8
        { return false; }
        let winter = crate::minnesota::frame_snow_cover(frame, "MnR15C00R00", [p.x as f32 + 0.5,p.y as f32 + 0.5]) >= 0.5;
        sill_floor(&mut mesh.solid, g, g.bounds(index % g.width,index / g.width).into(), p, east, winter);
        mesh.authored_cells[index] = Some(SILL);
        return true;
    }
    let Some((block, glyph, role)) = native(p) else {
        return false;
    };
    let source = &t.source;
    if source.metatile_id != block
        || source.tile_index != glyph
        || source.subtile_column != p.x.rem_euclid(4) as u8
        || source.subtile_row != p.y.rem_euclid(4) as u8
    {
        return false;
    }
    let snow =
        crate::minnesota::frame_snow_cover(frame, "MnR15C00R00", [p.x as f32, p.y as f32]) >= 0.5;
    let b = g.bounds(index % g.width, index / g.width).into();
    // Same physical timber courses, grain and y=0 contact as the native
    // western prairie crossings; never adjust player or trainer footing.
    // This exact native gallery has a roof over every timber board.
    // The visible camera-side cutaway is not an opening in the real
    // roof. Original snow art keeps these 192 board cells warm; actual
    // outside thresholds and exposed piers continue their own weather.
    // Keep outer rail/endpost snow and the separate pitched roof snow.
    prairie_timber::cell(&mut mesh.solid, b, IVec2::new(p.x - 76, p.y - 50), false);
    if role == Role::OuterRail {
        rail(&mut mesh.solid, b, p, snow);
    }
    mesh.authored_cells[index] = Some(match role {
        Role::Deck => "northstar/shiner-bridge-deck",
        _ => "northstar/shiner-bridge-rail",
    });
    true
}

// The native Route 15 LCD art is a covered timber bridge. The old physical
// deck had no superstructure at all. A rear slate pitch and open camera-side
// pitch reconstruct the source's readable cutaway without turning its deck
// into a roof billboard. Every emitted segment is restricted to the source
// cell that the bridge pass just authenticated and claimed.
fn pitched_strip(out:&mut SurfaceMeshData,b:[f32;4],north:f32,south:f32,depth:f32,color:[f32;3]){
    let [w,e,n,s]=b;
    let ink=|shade:f32|[color[0]*shade,color[1]*shade,color[2]*shade,1.];
    let slope=(south-north)/(s-n);
    let length=(1.+slope*slope).sqrt();
    let normal=[0.,1./length,-slope/length];
    super::append_solid_quad(out,[[w,north,n],[w,south,s],[e,south,s],[e,north,n]],normal,ink(1.));
    super::append_solid_quad(out,[[w,north-depth,n],[e,north-depth,n],[e,south-depth,s],[w,south-depth,s]],
        [0.,-1./length,slope/length],ink(0.53));
    super::append_solid_quad(out,[[e,north-depth,n],[e,north,n],[e,south,s],[e,south-depth,s]],[1.,0.,0.],ink(0.83));
    super::append_solid_quad(out,[[w,south-depth,s],[w,south,s],[w,north,n],[w,north-depth,n]],[-1.,0.,0.],ink(0.76));
    super::append_solid_quad(out,[[w,north-depth,n],[w,north,n],[e,north,n],[e,north-depth,n]],[0.,0.,-1.],ink(0.72));
    super::append_solid_quad(out,[[e,south-depth,s],[e,south,s],[w,south,s],[w,south-depth,s]],[0.,0.,1.],ink(0.88));
}

fn brace_piece(out:&mut SurfaceMeshData,b:[f32;4],y0:f32,y1:f32,h:f32,z0:f32,z1:f32,color:[f32;3]){
    let [w,e,_,_]=b;
    let ink=|shade:f32|[color[0]*shade,color[1]*shade,color[2]*shade,1.];
    let slope=(y1-y0)/(e-w);let length=(1.+slope*slope).sqrt();
    super::append_solid_quad(out,[[w,y0,z0],[w,y0,z1],[e,y1,z1],[e,y1,z0]],[-slope/length,1./length,0.],ink(1.));
    super::append_solid_quad(out,[[w,y0-h,z1],[w,y0-h,z0],[e,y1-h,z0],[e,y1-h,z1]],[slope/length,-1./length,0.],ink(0.58));
    super::append_solid_quad(out,[[e,y1-h,z1],[e,y1,z1],[w,y0,z1],[w,y0-h,z1]],[0.,0.,1.],ink(0.91));
    super::append_solid_quad(out,[[w,y0-h,z0],[w,y0,z0],[e,y1,z0],[e,y1-h,z0]],[0.,0.,-1.],ink(0.74));
    super::append_solid_quad(out,[[w,y0-h,z1],[w,y0,z1],[w,y0,z0],[w,y0-h,z0]],[-1.,0.,0.],ink(0.78));
    super::append_solid_quad(out,[[e,y1-h,z0],[e,y1,z0],[e,y1,z1],[e,y1-h,z1]],[1.,0.,0.],ink(0.86));
}

fn roof_height(z:f32)->f32{
    2.65+1.55*(1.-(z-6.).abs()/6.).clamp(0.,1.)
}

fn cover_cell(out:&mut SurfaceMeshData,b:[f32;4],p:IVec2,snow:bool,role:Role){
    let [w,e,n,s]=b;let u=e-w;let v=s-n;let unit=u.min(v);
    let col=p.x-76;let row=p.y-50;
    let start=out.positions.len();
    let timber=[0.39,0.19,0.087];let brace=[0.54,0.28,0.10];let dark=[0.18,0.084,0.042];
    let slate=if snow{[0.79,0.87,0.92]}else{[0.23,0.30,0.34]};
    let seam=if snow{[0.58,0.70,0.77]}else{[0.14,0.19,0.23]};
    let edge=if snow{[0.70,0.81,0.87]}else{[0.38,0.46,0.48]};
    let hn=roof_height(row as f32)*unit;
    let hs=roof_height((row+1) as f32)*unit;
    // Rear pitch is a full metal roof. The front slope retains its eave
    // and every structural rafter; its missing middle matches the LCD
    // cutaway and exposes the deck, occupants, and timber work from south.
    if row<6 || row>=10 {
        pitched_strip(out,b,hn,hs,0.095*unit,seam);
        let a=w+u*0.065;let d=e-u*0.055;
        let shade=0.94+0.012*((col*9+row*3).rem_euclid(7)) as f32;
        pitched_strip(out,[a,d,n,s],hn+0.035*unit,hs+0.035*unit,0.048*unit,slate.map(|x|x*shade));
        pitched_strip(out,[w+0.018*u,w+0.073*u,n,s],hn+0.07*unit,hs+0.07*unit,0.05*unit,edge);
    }
    // Raised transverse rafters tie both real side beams to the ridge.
    // All rafter segments have authentic y>0 and never change the deck's
    // level support, even on the open middle part of the cutaway.
    let column=col%4==0||col==15;
    if column {
        let center=if col==15 {e-0.16*u}else{w+0.16*u};
        pitched_strip(out,[center-0.115*u,center+0.115*u,n,s],
            hn-0.10*unit,hs-0.10*unit,0.20*unit,timber);
    }
    if row==5 || row==6 {
        // Continuous capped ridge only; the camera-side roof remains open.
        let (z0,z1)=if row==5{(s-v*0.18,s)}else{(n,n+v*0.18)};
        super::modeled_interiors::architecture_box(out,[w,e,4.14*unit,4.26*unit,z0,z1],edge);
    }
    if role==Role::OuterRail {
        let z=if row==0{n+0.34*v}else{s-0.34*v};
        // Real timber uprights sit directly over the native rail course.
        if column {
            let c=if col==15{e-0.20*u}else{w+0.20*u};
            super::modeled_interiors::architecture_box(out,[c-0.13*u,c+0.13*u,0.88*unit,2.63*unit,z-0.16*v,z+0.16*v],timber);
            super::modeled_interiors::architecture_box(out,[c-0.17*u,c+0.17*u,2.38*unit,2.63*unit,z-0.19*v,z+0.19*v],brace);
        }
        super::modeled_interiors::architecture_box(out,[w,e,2.37*unit,2.61*unit,z-0.15*v,z+0.15*v],timber);
        super::modeled_interiors::architecture_box(out,[w,e,2.56*unit,2.68*unit,z-0.20*v,z+0.20*v],dark);
        // Four actual truss bays, each pair of sloping timber strips meets
        // at its next authenticated source cell. No brace spans unverified
        // native water or puts a post in a walking deck square.
        let phase=(col%4) as f32/4.;
        let end=(col%4+1) as f32/4.;
        for (a,d) in [(phase,end),(1.-phase,1.-end)] {
            brace_piece(out,b,(1.05+1.32*a)*unit,(1.05+1.32*d)*unit,0.15*unit,z-0.115*v,z+0.115*v,brace);
        }
    }
    // The small central ventilation dormer in the original slate roof.
    if row==4 && matches!(col,7|8) {
        super::modeled_interiors::architecture_box(out,[w+0.04*u,e-0.04*u,3.76*unit,4.38*unit,n+0.14*v,s-0.10*v],[0.43,0.14,0.075]);
        super::modeled_interiors::architecture_box(out,[w+0.32*u,w+0.64*u,4.0*unit,4.32*unit,s-0.10*v,s-0.045*v],[0.80,0.69,0.44]);
        super::modeled_interiors::architecture_box(out,[w,e,4.36*unit,4.47*unit,n+0.06*v,s-0.02*v],slate);
    }
    // The camera/actor occluder may reveal the truss and further soften
    // those rear roof pieces that really overlap the player. Deck and
    // original low rails deliberately remain outside this range.
    if out.positions.len()>start{out.cutaway_ranges.push(start..out.positions.len());}
}

pub(super) fn append_cover_cell(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,t:&VisualTile,g:&GridGeometry,index:usize){
    if !matches!(mesh.authored_cells.get(index).copied().flatten(),
        Some("northstar/shiner-bridge-deck"|"northstar/shiner-bridge-rail")) ||
        frame.scenery_map_at(t.column,t.row)!="MnR15C00R00" || t.source.tileset_id.as_ref()!="mn_shiner_narrows"{return}
    let p=frame.scenery_grid_origin_at(t.column,t.row)+IVec2::new(t.column as i32,t.row as i32);
    let Some((block,glyph,role))=native(p)else{return};
    if t.source.metatile_id!=block || t.source.tile_index!=glyph ||
        t.source.subtile_column!=p.x.rem_euclid(4) as u8 || t.source.subtile_row!=p.y.rem_euclid(4) as u8{return}
    let snow=crate::minnesota::frame_snow_cover(frame,"MnR15C00R00",[p.x as f32,p.y as f32])>=0.5;
    let b=g.bounds(index%g.width,index/g.width).into();
    cover_cell(&mut mesh.solid,b,p,snow,role);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn covered_bridge_has_real_pitched_metal_roof_and_open_forward_bays(){
        let mut entire=SurfaceMeshData::default();
        for z in 50..62 {for x in 76..92 {
            let p=IVec2::new(x,z);
            let (_,_,role)=native(p).expect("exact native bridge coverage");
            let b=[
                (x-76) as f32*8.,(x-75) as f32*8.,
                (z-48) as f32*8.,(z-47) as f32*8.,
            ];
            cover_cell(&mut entire,b,p,false,role);
        }}
        assert!(entire.positions.iter().all(|p|p[0]>=0.&&p[0]<=128.&&p[2]>=16.&&p[2]<=112.&&p[1]>=0.));
        let max_y=entire.positions.iter().map(|p|p[1]).fold(0.,f32::max);
        assert!((34.0..=36.0).contains(&max_y));
        assert!(entire.positions.iter().zip(&entire.normals).zip(&entire.colors)
            .any(|((p,n),c)|p[1]>24.&&p[2]<64.&&n[1]>0.9&&c[2]>c[0]*1.25));
        assert!(!entire.cutaway_ranges.is_empty());
        let mut open=SurfaceMeshData::default();
        cover_cell(&mut open,[8.,16.,64.,72.],IVec2::new(77,56+2),false,Role::Deck);
        assert!(open.positions.is_empty(),"the middle camera-facing roof bay stays open");
        let mut upright=SurfaceMeshData::default();
        cover_cell(&mut upright,[0.,8.,16.,24.],IVec2::new(76,50),false,Role::OuterRail);
        assert!(upright.positions.iter().any(|p|p[1]<8.));
        assert!(upright.positions.iter().any(|p|p[1]>20.));
        let mut summer=SurfaceMeshData::default();
        let mut winter=SurfaceMeshData::default();
        for (mesh,snow) in [(&mut summer,false),(&mut winter,true)] {
            cover_cell(mesh,[8.,16.,32.,40.],IVec2::new(77,52),snow,Role::Deck);
        }
        assert_eq!(summer.positions,winter.positions);
        assert!(winter.colors.iter().zip(&summer.colors).any(|(w,s)|w[0]>s[0]+0.45));
    }

    #[test]
    fn actual_shiner_gallery_floor_stays_dry_but_exposed_rail_seasons() {
        use crate::mesh::tests::{frame, source_with_tile};
        for y in 50..62 { for x in 76..92 {
            let p=IVec2::new(x,y);
            let (block,glyph,role)=native(p).unwrap();
            let mut source=source_with_tile(block,x.rem_euclid(4) as u8,y.rem_euclid(4) as u8,glyph);
            source.tileset_id="mn_shiner_narrows".into();
            let mut f=frame(1,1,vec![source]);
            f.map_id="MnR15C00R00".into(); f.grid_origin=p;
            let g=GridGeometry {width:1,height:1,tile_width:8.,tile_height:8.,
                origin_x:0.,origin_z:0.};
            let render=|winter| {
                let mut m=TerrainMeshData {authored_cells:vec![None],footing_heights:vec![0.31],
                    ..Default::default()};
                let mut fw=f.clone(); fw.snow_ground=Some(winter);
                assert!(append(&mut m,&fw,&fw.tiles[0],&g,0,CellShape::Flat));
                assert_eq!(m.footing_heights,vec![0.31]);
                m.solid
            };
            let clear=render(false); let snow=render(true);
            assert_eq!(clear.positions,snow.positions);
            assert_eq!(clear.colors[..36],snow.colors[..36]);
            assert!(clear.colors[..36].iter().any(|c|c[0]>c[2]*1.5));
            if role==Role::OuterRail {
                assert_ne!(&clear.colors[36..],&snow.colors[36..]);
            } else {assert_eq!(clear.colors,snow.colors);}
        }}
    }

    #[test]
    fn original_shiner_sills_own_only_twenty_flat_threshold_phases() {
        use crate::mesh::tests::{frame, source_with_tile};
        let mut count = [0; 3];
        for y in 0..72 { for x in 0..128 {
            let p = IVec2::new(x, y);
            let Some((block, glyph, east)) = sill_source(p) else { continue; };
            assert!(native(p).is_none(), "sill is not a roof, deck or rail");
            let i = if block == 0x88 { 0 } else if block == 0x89 { 1 } else { 2 };
            count[i] += 1;
            assert_eq!((glyph, east), if i == 0 {(108,true)} else {(109,false)});
            let mut src = source_with_tile(block, x.rem_euclid(4) as u8, y.rem_euclid(4) as u8, glyph);
            src.tileset_id = "mn_shiner_narrows".into();
            let mut f = frame(1,1,vec![src]);
            f.map_id = "MnR15C00R00".into();
            f.grid_origin = p;
            let g = GridGeometry {width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
            let empty = || TerrainMeshData {authored_cells:vec![None],footing_heights:vec![0.],..Default::default()};
            let build = |snow| {
                let mut fw = f.clone(); fw.snow_ground = Some(snow);
                let mut m = empty();
                let shape = crate::profile::shape_for_source_on_map("MnR15C00R00", &fw.tiles[0].source);
                assert!(matches!(shape, CellShape::Flat | CellShape::PlaneAt {height:0.}));
                assert!(append(&mut m,&fw,&fw.tiles[0],&g,0,shape));
                assert_eq!(m.authored_cells, vec![Some(SILL)]);
                assert_eq!(m.footing_heights, vec![0.]);
                let before = m.solid.positions.len();
                append_cover_cell(&mut m,&fw,&fw.tiles[0],&g,0);
                assert_eq!(m.solid.positions.len(),before,"dry sill cannot acquire a roof");
                m.solid
            };
            let clear = build(false);
            let snow = build(true);
            assert_eq!(clear.positions, snow.positions);
            assert_eq!(clear.indices, snow.indices);
            assert_ne!(clear.colors,snow.colors);
            assert!(clear.positions.iter().all(|p| p[1]==0. && (0. ..=8.).contains(&p[0]) && (0. ..=8.).contains(&p[2])));
            assert_eq!(clear.positions.len(),16);
            let area = |range: std::ops::Range<usize>| clear.indices[range].chunks_exact(3).map(|t| {
                let [a,b,c] = [t[0],t[1],t[2]].map(|j| bevy::prelude::Vec3::from_array(clear.positions[j as usize]));
                ((b-a).cross(c-a)).length()*0.5
            }).sum::<f32>();
            assert!((area(0..6)-48.).abs()<0.001,"native six-pixel path");
            assert!((area(6..24)-16.).abs()<0.001,"native two-pixel band");
            let edge = &clear.positions[4..];
            assert!(edge.iter().all(|p| if east {p[0]>=6.} else {p[0]<=2.}));
            for bad in 0..6 {
                let mut alt = f.clone();
                match bad {0=>alt.tiles[0].priority=true,1=>alt.tiles[0].source.tile_index^=1,
                    2=>alt.tiles[0].source.metatile_id^=1,3=>alt.tiles[0].source.subtile_column^=1,
                    4=>alt.tiles[0].source.tileset_id="foreign".into(),5=>alt.map_id="MnR16C00R00".into(),_=>unreachable!()}
                let mut m=empty();
                assert!(!append(&mut m,&alt,&alt.tiles[0],&g,0,CellShape::Flat));
                assert!(m.solid.positions.is_empty());
            }
            assert!(!append(&mut empty(),&f,&f.tiles[0],&g,0,CellShape::ShoreBand));
        }}
        assert_eq!(count,[8,8,4]);
        assert!(sill_source(IVec2::new(81,29)).is_none(),"dock timber untouched");
        assert!(sill_source(IVec2::new(83,29)).is_none(),"east path untouched");
        assert!(sill_source(IVec2::new(75,51)).is_none(),"rail/water untouched");
    }

    #[test]
    fn actual_shiner_bridge_has_exact_deck_and_blocked_rails_never_water_footing_changes() {
        use crate::mesh::tests::{frame, source_with_tile};
        let mut sources = Vec::new();
        let mut count = [0; 4];
        for z in 48..64 {
            for x in 76..92 {
                let p = IVec2::new(x, z);
                let (block, glyph, role) = native(p).unwrap_or((0, 0, Role::Deck));
                let mut s = source_with_tile(
                    block,
                    p.x.rem_euclid(4) as u8,
                    p.y.rem_euclid(4) as u8,
                    glyph,
                );
                s.tileset_id = "mn_shiner_narrows".into();
                sources.push(s);
                match native(p) {
                    None => count[3] += 1,
                    Some((_, _, r)) => count[r as usize] += 1,
                }
            }
        }
        assert_eq!(count, [128, 32, 32, 64]);
        let mut f = frame(16, 16, sources);
        f.map_id = "MnR15C00R00".into();
        f.grid_origin = IVec2::new(76, 48);
        let g = GridGeometry {
            width: 16,
            height: 16,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 256],
            footing_heights: vec![0.31; 256],
            ..Default::default()
        };
        for i in 0..256 {
            let p = f.grid_origin + IVec2::new((i % 16) as i32, (i / 16) as i32);
            let start = mesh.solid.positions.len();
            let accepted = append(&mut mesh, &f, &f.tiles[i], &g, i, CellShape::Flat);
            assert_eq!(accepted, native(p).is_some());
            if native(p).is_some_and(|(_, _, r)| r == Role::Deck) {
                assert!(mesh.solid.positions[start..].iter().all(|v| v[1] == 0.));
            }
        }
        assert_eq!(mesh.footing_heights, vec![0.31; 256]);
        assert_eq!(
            mesh.authored_cells
                .iter()
                .filter(|&&v| v == Some("northstar/shiner-bridge-deck"))
                .count(),
            128
        );
        assert_eq!(
            mesh.authored_cells
                .iter()
                .filter(|&&v| v == Some("northstar/shiner-bridge-rail"))
                .count(),
            64
        );
        assert!(mesh.solid.positions.iter().any(|v| v[1] > 7. && v[1] < 9.));
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|v| v[0] >= 0. && v[0] <= 128. && v[2] >= 16. && v[2] <= 112.)
        );
        let mut altered = f.tiles[34].clone();
        altered.source.tile_index = 0xff;
        mesh.authored_cells[34] = None;
        assert!(!append(&mut mesh, &f, &altered, &g, 34, CellShape::Flat));
    }
}
