//! Original Grand Marais and Split Rock lighthouse relief. Exact room
//! plans and blocked coordinates remain the authority; a stair warp
//! never becomes an artificial flight or a solid prop.
use super::*;
const IRON:Paint=[0.13,0.21,0.25];
const SILVER:Paint=[0.39,0.55,0.61];
const GOLD:Paint=[0.74,0.46,0.16];
const CREAM:Paint=[0.73,0.67,0.51];
const OAK:Paint=[0.38,0.20,0.10];
const GLASS:Paint=[0.12,0.41,0.56];
const LENS:Paint=[0.52,0.87,0.86];

fn admits(p:&Plan)->bool { p.bank=="lighthouse" && matches!(p.style.as_str(),"marais"|"splitrock") }
fn modern(p:&Plan)->bool {p.style=="marais"}
fn colors(p:&Plan)->(Paint,Paint) {
    if modern(p) {([0.58,0.72,0.74],SILVER)}else{(CREAM,OAK)}
}
pub(super) fn wall(k:&mut Kit<'_>,p:&Plan)->bool {
    if !admits(p) || k.plot.role!=b'W' {return false;}
    let Some((block,_))=p.cell(k.plot.x,k.plot.z) else{return false;};
    if block==9 {return false;}
    let (body,cap)=colors(p);
    let rear=k.plot.z<2;
    let front=k.plot.z+2>=p.height;
    // Lantern window course is vertical glass around the existing rear
    // and side source walls, not a ceiling or new traversal surface.
    let height=if rear {if k.plot.z==0 {30.}else{26.}} else if front {2.4}else{5.6};
    k.block([0.,16.,0.,height-0.6,0.2,15.6],body);
    k.block([0.,16.,height-0.6,height,0.,16.],cap);
    if rear {
        let pane=block==0x29 || (p.map=="MnGrandMaraisLighthouse" && matches!(block,0x41|0x42|0x43));
        k.block([0.,16.,1.5,5.5,15.6,15.85],cap);
        if pane {
            k.block([0.5,15.5,9.,23.,15.6,15.9],IRON);
            k.block([1.,15.,9.5,22.45,15.90,15.96],GLASS);
            // Glazing reflections and metal muntins read as window
            // construction, unlike a horizontal raster panel.
            k.face([[10.,10.,15.98],[11.3,10.,15.98],[4.2,22.,15.98],[2.9,22.,15.98]],[0.35,0.61,0.70]);
            for x in [0.5,7.8,14.9] {k.block([x,x+0.45,9.,23.,15.6,15.99],SILVER);}
            for y in [9.,15.8,22.5] {k.block([0.5,15.5,y,y+0.45,15.6,15.99],SILVER);}
        } else if !modern(p) {
            // Historic mortar courses, rose granite and warm rail cap.
            for y in [7.2,12.6,18.0,23.4] {
                k.block([0.,16.,y,y+0.24,15.60,15.69],[0.44,0.38,0.29]);
                for x in [if (y as i32)%2==0 {5.0}else{10.5}] {
                    k.block([x,x+0.24,y,y+4.8,15.6,15.69],[0.48,0.41,0.31]);
                }
            }
        }
    }else {
        k.block([0.,16.,0.6,1.2,15.6,15.9],cap);
        if block==0x45 { k.front([2.,14.,1.2,5.0,15.92]); }
        if p.map.ends_with("Lantern") {
            // Existing tower-side structural return: low cutaway rail, not
            // an opaque tall wall over the service aisle.
            k.block([0.4,15.6,height-1.3,height-0.7,0.5,15.3],IRON);
        }
    }
    true
}
fn base(k:&mut Kit<'_>,body:Paint,cap:Paint) {
    for x in [0.8,13.9] {for z in [1.,13.7] {k.block([x,x+1.1,0.,5.6,z,z+1.1],IRON);}}
    k.block([0.8,15.2,1.0,5.4,1.,15.],body);
    k.block([0.3,15.7,5.4,6.3,0.5,15.5],cap);
}
fn drawers(k:&mut Kit<'_>,body:Paint,cap:Paint) {
    base(k,body,cap);
    for y in [1.3,3.25] {k.block([1.4,14.6,y,y+1.5,15.,15.35],cap);
        k.block([6.,10.,y+0.5,y+0.8,15.35,15.72],GOLD);}
}
fn cabinet(k:&mut Kit<'_>,body:Paint,cap:Paint) {
    drawers(k,body,cap);
    k.block([0.65,15.35,6.3,12.1,0.7,14.5],body);
    for x in [1.,8.25] {
        k.block([x,x+6.75,7.,11.65,14.5,14.85],IRON);
        k.block([x+0.45,x+6.35,7.45,11.2,14.85,15.0],if body==CREAM{OAK}else{GLASS});
        k.block([x+5.3,x+5.65,8.1,9.7,15.0,15.3],GOLD);
    }
}
fn instruments(k:&mut Kit<'_>,body:Paint,cap:Paint,optic:bool) {
    drawers(k,body,cap);
    k.block([1.1,14.9,6.3,10.,1.,5.8],IRON);
    k.block([1.8,14.2,7.,9.5,5.8,6.0],GLASS);
    for x in [3.1,7.8,12.1] {
        k.ring([x,3.3],&[(1.5,10.,GOLD),(1.5,10.35,IRON),(1.1,10.5,LENS),(0.,10.55,LENS)]);
    }
    if optic {
        // Physical observation scope points shoreward across its own
        // blocked map tile, supported by a real miniature tripod.
        for (x,z) in [(4.,9.5),(12.,9.5),(8.,14.)] {k.block([x-0.35,x+0.35,6.3,11.4,z-0.35,z+0.35],IRON);}
        k.block([6.4,9.6,11.3,13.4,4.5,13.1],GOLD);
        k.block([6.1,9.9,11.,13.7,4.,5.2],IRON);
        k.block([6.6,9.4,11.5,13.3,4.01,4.3],LENS);
    }else {
        for x in [2.4,6.4,10.4] {k.block([x,x+2.8,6.31,7.2,10.0,13.8],GOLD);}
    }
}
pub(super) fn furniture(k:&mut Kit<'_>,p:&Plan)->bool {
    if !admits(p) {return false;}
    let Some((id,role))=p.cell(k.plot.x,k.plot.z) else{return false;};
    // $09 is native staircase: leave the original flat warp art and
    // exact actor footing. Never place a stair flight on an actual exit.
    if id==9 {k.top(0.02);return true;}
    if !matches!(role,b'D'|b'B'|b'C'|b'M'|b'L'){return false;}
    if role==b'L' {k.block([0.,16.,0.,1.3,0.,16.],IRON);return true;}
    if uniform_fixture(p,k.plot.x,k.plot.z,role) {
        k.block([0.,16.,0.,0.12,0.,16.],if modern(p){SILVER}else{CREAM});
        return true;
    }
    equipment(k,p,role);
    true
}
fn equipment(k:&mut Kit<'_>,p:&Plan,role:u8) {
    let (body,cap)=colors(p);
    if p.map.ends_with("Quarters") {
        match role {
            b'B'=>{
                k.block([0.55,15.45,0.,2.6,0.55,15.45],cap);
                k.block([0.8,15.2,2.6,4.0,0.4,15.6],CREAM);
                k.block([0.8,15.2,4.0,4.55,5.,15.6],[0.14,0.35,0.32]);
                k.block([1.1,14.9,4.0,4.9,0.7,4.7],[0.85,0.86,0.78]);
                k.block([0.55,15.45,4.6,6.0,0.35,0.9],cap);
            }
            b'C'=>cabinet(k,body,cap),
            b'M'=>instruments(k,body,cap,false),
            _=>drawers(k,body,cap)
        }
    } else if role==b'M' {
        let optic=p.map.ends_with("Lantern") && k.plot.x+4>=p.width && k.plot.z>=8;
        instruments(k,body,cap,optic);
    }else {drawers(k,body,cap);}
}
fn uniform_fixture(p:&Plan,x:usize,z:usize,role:u8)->bool {
    let (x,z)=(x/2*2,z/2*2);
    matches!(role,b'D'|b'M'|b'C'|b'B') &&
        (z..z+2).all(|zz|(x..x+2).all(|xx|p.cell(xx,zz).is_some_and(|(b,r)|b!=9 && r==role)))
}
pub(super) fn append(mesh:&mut TerrainMeshData,g:&GridGeometry,plots:&[Plot]) {
    let Some(p)=plots.first().map(|v|&plans()[v.plan]) else{return;};
    if !admits(p){return;}
    for z in (0..p.height).step_by(2) {for x in (0..p.width).step_by(2) {
        let role=p.role(x,z);
        if !uniform_fixture(p,x,z,role){continue;}
        let Some(pp)=link::group(mesh,g,plots,role,[x,z,2,2]) else{continue;};
        let start=mesh.solid.positions.len();
        let mut k=link::model(mesh,g,&pp,finish(&p.style));
        equipment(&mut k,p,role);
        k.mesh.solid.cutaway_ranges.push(start..k.mesh.solid.positions.len());
    }}
}
// Precision lathed glass and bronze. The general game ring has eight
// sides, visibly chunky at the large historic Fresnel focal-lens scale.
fn optic_ring(k:&mut Kit<'_>, profile:&[(f32,f32,Paint)]) {
    for pair in profile.windows(2) {
        let ((r,y,_),(s,h,c))=(pair[0],pair[1]);
        for i in 0..32 {
            let q=|j:usize,r:f32,y:f32| {let a=std::f32::consts::TAU*j as f32/32.;[8.+r*a.cos(),y,8.+r*a.sin()]};
            k.face([q(i,r,y),q(i,s,h),if s==0.{q(i+1,r,y)}else{q(i+1,s,h)},q(i+1,r,y)],c);
        }
    }
}
// Actual blue concentric bull's-eye on the front (and back) of the lens,
// constructed from multiple beveled circles rather than a flat texture.
fn bullseye(k:&mut Kit<'_>, cy:f32, rx:f32, ry:f32, surface:f32, outward:f32, metal:Paint) {
    let q=|j:usize,r:f32,d:f32|{let a=j as f32*std::f32::consts::TAU/32.;[8.+r*rx*a.cos(),cy+r*ry*a.sin(),8.+outward*(surface+d)]};
    let face=|k:&mut Kit<'_>,mut v:[[f32;3];4],c| {if outward<0.{v.reverse();}k.face(v,c);};
    // The front lens bezel seats against the cylindrical body via an actual
    // returned curved collar; its edge never floats over the faceted lens.
    let back=|i:usize|{let a=i as f32*std::f32::consts::TAU/32.;let x=rx*a.cos();let depth=((surface-0.35).powi(2)-x*x).max(0.).sqrt();[8.+x,cy+ry*a.sin(),8.+outward*depth]};
    for i in 0..32 {face(k,[back(i+1),back(i),q(i,1.,0.),q(i+1,1.,0.)],metal);}
    for (outer,inner,d0,d1,col) in [(1.0,0.90,0.0,0.25,metal),(0.90,0.76,0.25,0.43,GLASS),(0.76,0.56,0.43,0.63,LENS),(0.56,0.30,0.63,0.76,[0.63,0.88,0.86]),(0.30,0.,0.76,0.84,[0.86,0.97,0.88])] {
        for i in 0..32 {
            if inner==0. {face(k,[q(i,outer,d0),q(i+1,outer,d0),q(i+1,0.,d1),q(i+1,0.,d1)],col);}
            else{face(k,[q(i,outer,d0),q(i+1,outer,d0),q(i+1,inner,d1),q(i,inner,d1)],col);}
        }
    }
}
pub(super) fn lantern(k:&mut Kit<'_>,p:&Plan)->bool {
    if !admits(p)||!p.map.ends_with("Lantern"){return false;}
    // Split Rock's genuine 4x4 artwork is larger than Grand Marais's 2x2.
    // The earlier fit only stretched the old squat rotor horizontally. A
    // properly proportioned historic glass lantern now rises naturally from
    // its existing mounting ring. Grand Marais retains a compact modern optic.
    let modern=modern(p);let metal=if modern{SILVER}else{GOLD};
    let (expected,radius,low,hi,bands,cap) = if modern {
        (4,4.15,7.4,16.9,8,19.65)
    }else{(16,4.65,9.0,31.0,14,36.2)};
    if (0..p.height).flat_map(|z|(0..p.width).map(move |x|(x,z))).filter(|&(x,z)|p.cell(x,z)==Some((0x3e,b'L'))).count()!=expected {return false;}
    let foot=if modern{6.4}else{6.1};
    optic_ring(k,&[(foot,1.3,IRON),(foot,1.82,metal),(foot-0.12,2.23,IRON),(foot-0.6,2.85,metal),(foot-0.9,3.28,IRON),
        (foot-1.05,4.0,metal),(2.82,4.35,IRON),(2.82,low-1.55,IRON),(radius+0.47,low-0.94,metal),(radius+0.47,low-0.5,IRON),(radius+0.18,low,metal)]);
    // Authentic rotating base gear and gold carriage support, entirely on
    // the original solid source plinth; no live machine interaction changed.
    for i in 0..24 {
        let a=i as f32*std::f32::consts::TAU/24.;let r=foot-0.55;
        let x=8.+a.cos()*r;let z=8.+a.sin()*r;
        k.block([x-0.16,x+0.16,2.28,2.72,z-0.16,z+0.16],metal);
    }
    // Independent prismatic ridges remain tightly fitted; larger brass
    // bands and separators are structural rather than broad opaque metal.
    for i in 0..bands {
        let dy=(hi-low)/bands as f32;let y=low+i as f32*dy;
        let t=((i as f32+0.5)/bands as f32-0.5).abs()*2.;
        let r=radius*(1.-0.17*t*t);
        optic_ring(k,&[(r-0.12,y,GLASS),(r+0.12,y+dy*0.24,[0.28,0.54,0.64]),(r+0.22,y+dy*0.42,LENS),(r+0.08,y+dy*0.61,[0.38,0.72,0.74]),(r-0.12,y+dy,GLASS)]);
    }
    // Fore/aft optical bulls-eyes from the native illustrated circle.
    let cy=(low+hi)*0.5;
    for outward in [-1.,1.] {bullseye(k,cy,if modern{2.0}else{2.30},if modern{3.0}else{6.45},radius+0.19,outward,metal);}
    // The historic lantern's 8 slender bronze uprights and modern silver
    // enclosure remain open, allowing the glass facets to visibly dominate.
    let rr=radius+0.45;
    for i in 0..8 {
        let a=(i as f32+0.5)*std::f32::consts::TAU/8.;let x=8.+a.cos()*rr;let z=8.+a.sin()*rr;
        k.block([x-0.115,x+0.115,low-0.35,hi+0.55,z-0.115,z+0.115],metal);
    }
    for y in [low+0.05,hi-0.32] {optic_ring(k,&[(radius+0.48,y,metal),(radius+0.48,y+0.18,metal),(radius+0.09,y+0.26,IRON)]);}
    optic_ring(k,&[(radius+0.46,hi,metal),(radius+0.46,hi+0.55,metal),(radius+0.22,hi+1.05,IRON),(radius*0.73,hi+1.67,metal),(radius*0.33,cap-0.45,metal),(0.,cap,IRON)]);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn historic_fresnel_is_tall_and_modern_lamp_compact_on_exact_source_footprints() {
        let grid=GridGeometry{width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        for (name,want,high) in [("MnGrandMaraisLighthouseLantern",4,19.65_f32),("MnR11SplitRockLighthouseLantern",16,36.2_f32)] {
            let plan=plans().iter().position(|p|p.map==name).unwrap();let p=&plans()[plan];
            assert_eq!((0..p.height).flat_map(|z|(0..p.width).map(move |x|(x,z))).filter(|&(x,z)|p.cell(x,z)==Some((0x3e,b'L'))).count(),want);
            let mut mesh=TerrainMeshData::default();let mut k=Kit{mesh:&mut mesh,grid:&grid,plot:Plot{column:0,row:0,x:6,z:4,plan,role:b'L'},p:finish(&p.style),origin:[0.,0.],scale:[1.,1.,1.]};assert!(lantern(&mut k,p));
            assert!(mesh.solid.positions.iter().all(|p|p.iter().all(|v|v.is_finite())&&(0.0..=16.).contains(&p[0])&&(0.0..=16.).contains(&p[2])&&(1.0..=37.).contains(&p[1])));
            assert!((mesh.solid.positions.iter().map(|v|v[1]).fold(0.,f32::max)-high).abs()<0.02);
            assert!(mesh.authored_cells.is_empty()&&mesh.footing_heights.is_empty());
        }
    }
    #[test]
    fn all_six_tower_plans_keep_exact_stair_metatiles_and_lens_footprints() {
        let towers:Vec<_>=plans().iter().filter(|p|admits(p)).collect();
        assert_eq!(towers.len(),6);
        for p in towers {
            let mut stairs=0;let mut lens=0;let mut fixtures=0;
            for z in 0..p.height {for x in 0..p.width {
                let (block,role)=p.cell(x,z).unwrap();
                if x%2==0 && z%2==0 && uniform_fixture(p,x,z,role){fixtures+=1;}
                if block==9 {stairs+=1;assert_ne!(role,b'L');assert!(!uniform_fixture(p,x,z,role));}
                if role==b'L' {lens+=1;assert_eq!(block,0x3e);}
            }}
            assert_eq!(fixtures, match p.map.as_str() { "MnGrandMaraisLighthouse"=>2, "MnR11SplitRockLighthouse"=>3, _ if p.map.ends_with("Quarters")=>6, _=>4 });
            assert_eq!(stairs,if p.map.ends_with("Quarters"){8}else{4});
            assert_eq!(lens,if p.map=="MnGrandMaraisLighthouseLantern"{4}else if p.map=="MnR11SplitRockLighthouseLantern"{16}else{0});
        }
    }
}
