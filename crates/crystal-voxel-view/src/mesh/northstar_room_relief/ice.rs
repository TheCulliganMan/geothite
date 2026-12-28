//! Industrial fixtures are drawn as source-complete machine footprints. The
//! old one-model-per-16px quarter produced four separate cuboids in every
//! server, gauge and belt intersection. Use the actual 32px authored machine
//! as one cabinet/tubework/roller, and keep every live shutter and ladder.
use super::*;

const FRAME: Paint = [0.14, 0.23, 0.28];
const IRON: Paint = [0.30, 0.42, 0.48];
const EDGE: Paint = [0.52, 0.65, 0.68];
const DARK: Paint = [0.045, 0.095, 0.13];
const SIGNAL: Paint = [0.16, 0.66, 0.69];
const COPPER: Paint = [0.61, 0.27, 0.14];
const SAFETY: Paint = [0.80, 0.53, 0.20];

pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    if role != b'l' {
        return false;
    }
    k.top(0.015);
    true
}
fn drawer(k: &mut Kit<'_>, pp: &[&Plot], h: f32) {
    k.block([0.55, 15.45, 0., 1.5, 0.65, 15.35], DARK);
    k.block([0.6, 15.4, 1.5, h - 0.8, 0.8, 15.1], FRAME);
    k.block([0.2, 15.8, h - 0.8, h, 0.4, 15.5], EDGE);
    link::wall_picture(k, pp, 1.7, h - 1.0, 15.102);
    for y in [4.5, 8.4, 12.3] {
        if y + 0.5 < h {
            k.block([0.65, 15.35, y, y + 0.36, 15.105, 15.4], IRON);
        }
    }
    for x in [0.3, 15.2] {
        k.block([x, x + 0.45, 1.45, h - 0.8, 15.04, 15.5], EDGE);
    }
}
fn archive_source(p:&Plan,x:usize,z:usize)->Option<bool>{
    if p.map!="MnIceRecords"||p.bank!="mn_ice_headquarters"||(p.width,p.height)!=(32,24){return None;}
    // The actual native room repaints the same underlying IDs into two
    // different shapes: the vertical divider is filing drawers, and the
    // transverse islands are books. Avoid the source heart pad at 24,12,
    // the note, key-controlled gate and all four letter pads.
    let (id,filing)=match (x,z){
        (18,2|4|8|10|12|14|18|20)=>(0x5d,true),
        (18,6)=>(0x47,true),
        (4,8)|(6,8)|(10,8)|(2,10)|(4,10)|(8,10)|(22,12)|(26,12)|(28,12)|(16,14)|(4,18)|(6,18)|(10,18)=>(0x5d,false),
        (12,8)|(6,10)|(20,12)|(14,14)|(12,18)=>(0x47,false),
        (4,14)=>(0x06,false),
        _=>return None,
    };
    (z..z+2).all(|j|(x..x+2).all(|i|p.cell(i,j)==Some((id,b'l')))).then_some(filing)
}
fn archive_case(k:&mut Kit<'_>,filing:bool){
    let h=if filing{13.8}else{12.7};
    let charcoal=[0.075,0.13,0.20];
    let steel=[0.22,0.32,0.43];
    k.block([0.5,15.5,0.,0.95,0.6,15.4],charcoal);
    k.block([0.8,15.2,0.95,h-0.8,0.9,14.85],steel);
    k.block([0.45,15.55,h-0.8,h,0.55,15.25],EDGE);
    k.block([0.9,15.1,h,h+0.07,1.0,14.8],FRAME);
    for z in [1.3,13.95]{
        k.block([1.25,14.75,h+0.07,h+0.12,z,z+0.12],EDGE);
    }
    if filing{
        // The divider has three actual file drawers. Mirror the same
        // physical front onto both aisle-facing sides of the divider.
        for side in [false,true]{
            let panel=|k:&mut Kit<'_>,a:f32,b:f32,y0:f32,y1:f32,d0:f32,d1:f32,c:Paint|{
                if side{k.block([16.-d1,16.-d0,y0,y1,a,b],c)}
                else{k.block([d0,d1,y0,y1,a,b],c)}
            };
            for i in 0..3{
                let y=1.4+i as f32*3.73;
                panel(k,1.45,14.55,y,y+3.35,0.50,0.81,charcoal);
                panel(k,1.72,14.28,y+0.22,y+3.13,0.30,0.5,steel);
                panel(k,2.05,13.95,y+0.44,y+2.91,0.18,0.30,[0.29,0.43,0.54]);
                panel(k,2.61,4.08,y+1.63,y+2.20,0.04,0.18,SAFETY);
                panel(k,7.10,10.30,y+1.15,y+1.47,0.02,0.18,EDGE);
            }
        }
    }else{
        // Two rows of individual bound records with native colors:
        // mostly icy blue, occasional scarlet and golden case markers.
        let colors=[[0.25,0.52,0.64],[0.51,0.72,0.74],[0.10,0.28,0.42],
            [0.70,0.16,0.22],[0.45,0.68,0.74],[0.76,0.62,0.42]];
        for y in [1.45,6.85]{
            k.block([1.12,14.88,y,y+4.88,14.85,15.03],charcoal);
            k.block([0.55,15.45,y,y+0.44,14.85,15.51],EDGE);
            k.block([0.55,15.45,y+4.55,y+4.88,14.85,15.51],EDGE);
            for i in 0..6{
                let x=1.35+i as f32*2.21;
                let hh=3.75+(i%3)as f32*0.19;
                let c=colors[i];
                k.block([x,x+1.86,y+0.45,y+0.45+hh,15.03,15.56],c);
                k.block([x+0.13,x+1.73,y+0.65,y+0.96,15.56,15.7],EDGE);
                k.block([x+0.13,x+1.73,y+hh-0.17,y+hh+0.03,15.56,15.7],[0.66,0.76,0.78]);
            }
        }
        for x in [0.73,14.82]{k.block([x,x+0.45,1.3,h-0.55,15.0,15.65],EDGE);}
    }
}
fn switchboard(k: &mut Kit<'_>, pp: &[&Plot], tall: bool) {
    let h = if tall { 19. } else { 10.7 };
    drawer(k, pp, h);
    for x in [1.2, 13.8] {
        k.block([x, x + 0.65, 2.2, h - 1.2, 15.4, 15.8], DARK);
    }
    for y in [3.2, 6.0, 8.8] {
        if y < h - 1.5 {
            k.block([13.95, 14.32, y, y + 0.35, 15.8, 15.9], SIGNAL);
        }
    }
    if !tall {
        k.block([1.2, 14.8, h, h + 0.7, 1.6, 12.6], FRAME);
        k.block([2., 13.6, h + 0.7, h + 0.9, 2.1, 10.4], IRON);
    }
}
fn orient(k: &mut Kit<'_>, v: bool, b: [f32; 6], paint: Paint) {
    let [x, e, y, h, z, s] = b;
    k.block(if v { [z, s, y, h, x, e] } else { b }, paint);
}
fn tube(
    k: &mut Kit<'_>,
    vertical: bool,
    side: f32,
    h: f32,
    rad: f32,
    paint: Paint,
    lo: f32,
    hi: f32,
) {
    let pos = |axis: f32, a: f32| {
        let z = side + rad * a.cos();
        let y = h + rad * a.sin();
        if vertical { [z, y, axis] } else { [axis, y, z] }
    };
    for j in 0..10 {
        let a = std::f32::consts::TAU * j as f32 / 10.;
        let b = std::f32::consts::TAU * (j + 1) as f32 / 10.;
        let mut v = [pos(lo, a), pos(hi, a), pos(hi, b), pos(lo, b)];
        if vertical {
            v.swap(1, 3);
        }
        k.face(v, paint);
    }
}
fn pipe(k: &mut Kit<'_>, vertical: bool) {
    for (side, paint) in [(4.75, COPPER), (11.25, IRON)] {
        orient(
            k,
            vertical,
            [0., 16., 0., 1.1, side - 2.3, side + 2.3],
            DARK,
        );
        tube(k, vertical, side, 3.3, 2.2, paint, 0., 16.);
        for t in [3.1, 12.0] {
            tube(k, vertical, side, 3.3, 2.53, EDGE, t, t + 0.7);
        }
        orient(
            k,
            vertical,
            [6.9, 9.1, 1.0, 2.3, side - 2.6, side + 2.6],
            FRAME,
        );
    }
}
fn roller(k: &mut Kit<'_>, vertical: bool) {
    for z in [0.45, 13.95] {
        orient(k, vertical, [0., 16., 0., 1.5, z, z + 1.6], DARK);
        orient(k, vertical, [0., 16., 3.9, 5.3, z, z + 1.6], EDGE);
    }
    orient(k, vertical, [0., 16., 1.5, 3.2, 1.9, 14.1], FRAME);
    for x in [1.1, 3.8, 6.5, 9.2, 11.9, 14.6] {
        tube(k, !vertical, x, 3.55, 0.70, IRON, 2.0, 13.95);
    }
}
fn turbine(k: &mut Kit<'_>, cold:bool) {
    k.block([0.6, 15.4, 0., 1.0, 0.6, 15.4], DARK);
    k.block([0.8, 15.2, 1., 3.3, 0.8, 15.2], FRAME);
    k.ring(
        [8., 8.],
        &[
            (7.1, 3.3, IRON),
            (7.1, 4.7, EDGE),
            (6.05, 5.25, DARK),
            (5.45, 4.4, DARK),
        ],
    );
    // Real low impeller seated inside an octagonal shroud, not an extra
    // tile of sideways-painted copy. Five pitched blades join one spindle.
    for j in 0..5 {
        let a = std::f32::consts::TAU * j as f32 / 5.;
        let point = |r: f32, d: f32, y: f32| [8. + r * (a + d).cos(), y, 8. + r * (a + d).sin()];
        k.face(
            [
                point(1.4, 0., 4.5),
                point(5.3, 0.1, 4.7),
                point(5.3, 0.52, 5.0),
                point(1.5, 0.72, 4.7),
            ],
            if cold {[0.19,0.53,0.65]} else {SAFETY},
        );
    }
    k.ring(
        [8., 8.],
        &[
            (1.55, 4.0, DARK),
            (1.7, 4.75, EDGE),
            (1.0, 5.9, IRON),
            (0., 6.05, IRON),
        ],
    );
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Maintenance {Valve(bool),Gauge,Fan(bool),Pipe(bool)}
fn maintenance_kind(p:&Plan,x:usize,z:usize)->Option<Maintenance>{
    if p.map!="MnIceMaintenance"||p.bank!="mn_ice_headquarters"||(p.width,p.height)!=(32,24){return None;}
    let (id,kind)=match (x,z){
        (14,2)|(14,8)|(18,14)|(18,18)=>(0x5c,Maintenance::Valve(true)),
        (20,12)=>(0x47,Maintenance::Valve(false)),
        (14,12)|(24,12)=>(0x5c,Maintenance::Gauge),
        (24,8)=>(0x16,Maintenance::Fan(false)),
        (10,12)|(8,16)=>(0x47,Maintenance::Fan(false)),
        (18,12)|(28,12)=>(0x5c,Maintenance::Fan(false)),
        (6,16)=>(0x5c,Maintenance::Fan(true)),
        (18,16)=>(0x47,Maintenance::Pipe(true)),
        _=>return None,
    };
    (z..z+2).all(|j|(x..x+2).all(|i|p.cell(i,j)==Some((id,b'l')))).then_some(kind)
}
fn valve(k:&mut Kit<'_>,vertical:bool){
    pipe(k,vertical);
    let (cx,cz)=if vertical{(8.,11.5)}else{(11.5,8.)};
    let red=[0.71,0.12,0.20];let gloss=[0.92,0.24,0.27];
    k.block([cx-0.65,cx+0.65,2.85,6.2,cz-0.65,cz+0.65],FRAME);
    k.ring([cx,cz],&[(0.88,6.2,DARK),(0.88,6.55,IRON),(0.64,6.72,EDGE),(0.,6.72,EDGE)]);
    let pt=|i:usize,j:usize|{
        let a=i as f32*std::f32::consts::TAU/32.;
        let b=j as f32*std::f32::consts::TAU/8.;
        let r=2.8+0.47*b.cos();
        [cx+r*a.cos(),7.23+0.47*b.sin(),cz+r*a.sin()]
    };
    for i in 0..32{for j in 0..8{
        k.face([pt(i,j),pt(i+1,j),pt(i+1,j+1),pt(i,j+1)],if j==2||j==3{gloss}else{red});
    }}
    for i in 0..4{
        let a=i as f32*std::f32::consts::FRAC_PI_2;
        let q=|r:f32,s:f32,y:f32|[cx+r*a.cos()-s*a.sin(),y,cz+r*a.sin()+s*a.cos()];
        k.face([q(0.45,-0.27,7.31),q(0.45,0.27,7.31),q(2.75,0.27,7.31),q(2.75,-0.27,7.31)],red);
        k.face([q(0.45,0.27,6.95),q(2.75,0.27,6.95),q(2.75,0.27,7.31),q(0.45,0.27,7.31)],gloss);
    }
    k.ring([cx,cz],&[(0.72,6.7,DARK),(0.72,7.5,gloss),(0.,7.5,red)]);
}
fn gauge(k:&mut Kit<'_>){
    // The original round ivory pressure gauge and red/blue hand, not a
    // twin pipe crossing. True round casing and recessed annular bezel.
    k.block([0.9,15.1,0.,0.8,0.9,15.1],DARK);
    k.block([1.3,14.7,0.8,3.45,1.3,14.7],FRAME);
    k.ring([8.,8.],&[(5.9,3.45,DARK),(5.9,4.1,IRON),(5.55,4.62,EDGE),
        (4.95,4.85,EDGE),(4.65,4.71,DARK),(4.45,4.53,[0.82,0.89,0.83]),(0.,4.53,[0.82,0.89,0.83])]);
    for i in 0..10{
        let a=std::f32::consts::TAU*i as f32/10.;
        let q=|r:f32,s:f32|[8.+r*a.cos()-s*a.sin(),4.56,8.+r*a.sin()+s*a.cos()];
        k.face([q(3.7,-0.12),q(3.7,0.12),q(4.4,0.12),q(4.4,-0.12)],DARK);
    }
    k.face([[7.85,4.62,8.15],[8.15,4.62,7.85],[10.4,4.62,5.4],[10.13,4.62,5.65]],[0.71,0.12,0.20]);
    k.ring([8.,8.],&[(0.48,4.53,DARK),(0.53,4.72,SIGNAL),(0.,4.72,SIGNAL)]);
    for x in [2.2,4.25,11.5,13.55]{
        k.block([x-0.38,x+0.38,3.45,3.75,13.1,13.8],if x<8.{SIGNAL}else{SAFETY});
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum TransferFixture{Rail(bool),SignalRail,SignalBox}
fn transfer_fixture_source(p:&Plan,x:usize,z:usize)->Option<TransferFixture>{
    if p.map!="MnIceTransfer"||p.bank!="mn_ice_headquarters"||(p.width,p.height)!=(32,24){return None;}
    let (id,kind)=match (x,z){
        (6,10)|(20,12)=>(0x47,TransferFixture::Rail(false)),
        (16,10)=>(0x47,TransferFixture::Rail(true)),
        (24,6)=>(0x06,TransferFixture::Rail(false)),
        (22,6)=>(0x06,TransferFixture::SignalBox),
        (16,12)|(22,12)|(28,12)=>(0x5e,TransferFixture::SignalRail),
        _=>return None,
    };
    (z..z+2).all(|j|(x..x+2).all(|i|p.cell(i,j)==Some((id,b'l')))).then_some(kind)
}
fn transfer_warning(k:&mut Kit<'_>,on_rail:bool){
    let red=[0.87,0.16,0.21];let pale=[1.,0.45,0.42];
    if on_rail{roller(k,false);}
    let y=if on_rail{4.65}else{0.};
    // Static red indicator housing on the real barrier, not a new lock
    // or a replacement for an actual shutter. The source red lamp remains
    // obvious at overhead camera angle.
    let (x0,x1,z0,z1)=if on_rail{(0.85,5.2,4.3,11.4)}else{(1.2,14.8,2.0,14.0)};
    k.block([x0,x1,y,y+0.95,z0,z1],DARK);
    k.block([x0+0.18,x1-0.18,y+0.95,y+5.0,z0+0.18,z1-0.18],FRAME);
    k.block([x0+0.03,x1-0.03,y+5.0,y+5.45,z0+0.03,z1-0.03],EDGE);
    k.block([x0+0.32,x1-0.32,y+5.45,y+5.52,z0+0.5,z1-0.5],DARK);
    k.block([x0+0.60,x1-0.60,y+5.52,y+5.78,z0+0.8,z0+2.9],red);
    k.block([x0+0.70,x1-0.70,y+5.78,y+5.86,z0+0.86,z0+1.12],pale);
    for i in 0..3{
        let z=z0+3.25+i as f32*1.05;
        k.block([x0+0.63,x1-0.63,y+5.52,y+5.68,z,z+0.40],FRAME);
    }
    k.block([x0+0.25,x1-0.25,y+3.2,y+4.15,z1-0.18,z1-0.02],red);
}
fn transfer_pallet_source(p:&Plan)->bool{
    p.map=="MnIceTransfer"&&p.bank=="mn_ice_headquarters"&&(p.width,p.height)==(32,24)&&
    (14..18).all(|z|(4..8).all(|x|p.cell(x,z)==Some((if z<16{0x12}else{0x13},b'l'))))
}
fn transfer_pallet(k:&mut Kit<'_>){
    // The native 4x4 blocked cells show one low roller platform with a
    // strapped amber shipping crate centered on it, not four cabinets.
    let wood=[0.48,0.25,0.10];let orange=[0.76,0.37,0.12];
    let brass=[0.92,0.64,0.30];let band=[0.26,0.20,0.14];
    k.block([0.2,15.8,0.,0.65,0.2,15.8],DARK);
    k.block([0.45,15.55,0.65,1.35,0.45,15.55],FRAME);
    for x in [0.55,14.65]{
        k.block([x,x+0.8,1.35,3.4,0.45,15.55],EDGE);
    }
    for i in 0..14{
        let z=0.83+i as f32*1.08;
        tube(k,false,z,2.25,0.43,if i%2==0{IRON}else{EDGE},1.45,14.55);
    }
    for x in [4.05,11.1]{
        k.block([x,x+0.85,2.68,3.4,4.2,11.8],wood);
    }
    k.block([4.0,12.0,3.4,12.0,4.0,12.0],wood);
    k.block([4.2,11.8,12.0,12.18,4.2,11.8],orange);
    // Six actual wooden plank strips across the visible crate sides.
    for i in 0..4{
        let y=3.63+i as f32*2.02;
        for x in [3.98,12.0]{
            k.block([x,x+0.02,y,y+1.82,4.1,11.9],orange);
        }
        k.block([4.1,11.9,y,y+1.82,12.0,12.025],orange);
    }
    for x in [4.18,11.32]{
        k.block([x,x+0.5,3.42,12.20,11.97,12.10],brass);
        k.block([x,x+0.5,12.18,12.25,4.25,11.97],brass);
        k.block([x,x+0.5,3.42,12.20,3.89,4.02],brass);
    }
    // Real cross strap and the source shipping label on the front.
    k.block([4.0,12.0,7.2,7.88,12.03,12.14],band);
    k.block([4.0,12.0,12.18,12.25,7.5,8.18],band);
    k.block([7.5,8.18,12.25,12.32,4.0,12.0],band);
    k.block([6.0,10.0,5.3,7.12,12.14,12.23],brass);
    for x in [6.35,7.0,7.65,8.3,9.0]{
        k.block([x,x+0.21,5.6,6.8,12.23,12.26],DARK);
    }
}
fn vertical_run(p: &Plan, x: usize, z: usize, block: u16) -> bool {
    let same = |dx: isize, dz: isize| {
        x.checked_add_signed(dx)
            .zip(z.checked_add_signed(dz))
            .and_then(|(x, z)| p.cell(x, z))
            .is_some_and(|(b, r)| b == block && r == b'l')
    };
    (same(0, -2) || same(0, 2)) && !(same(-2, 0) || same(2, 0))
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !matches!(
        p.map.as_str(),
        "MnIceRecords" | "MnIceMaintenance" | "MnIceTransfer"
    ) {
        return;
    }
    let has_pallet=if transfer_pallet_source(p){
        if let Some(pp)=link::group(mesh,g,plots,b'l',[4,14,4,4]){
            let s=mesh.solid.positions.len();
            let mut k=link::model(mesh,g,&pp,finish(&p.style));
            transfer_pallet(&mut k);
            let end=k.mesh.solid.positions.len();k.mesh.solid.cutaway_ranges.push(s..end);
            true
        }else{false}
    }else{false};
    for z in (0..p.height).step_by(2) {
        for x in (0..p.width).step_by(2) {
            if has_pallet&&(4..8).contains(&x)&&(14..18).contains(&z){continue;}
            let Some((block, b'l')) = p.cell(x, z) else {
                continue;
            };
            let Some(pp) = link::group(mesh, g, plots, b'l', [x, z, 2, 2]) else {
                continue;
            };
            let s = mesh.solid.positions.len();
            let t = mesh.textured.positions.len();
            let mut k = link::model(mesh, g, &pp, finish(&p.style));
            let vertical = vertical_run(p, x, z, block);
            match (p.map.as_str(), block) {
                ("MnIceMaintenance", _) if maintenance_kind(p,x,z).is_some() => match maintenance_kind(p,x,z).unwrap(){
                    Maintenance::Valve(v)=>valve(&mut k,v),
                    Maintenance::Gauge=>gauge(&mut k),
                    Maintenance::Fan(cold)=>turbine(&mut k,cold),
                    Maintenance::Pipe(v)=>pipe(&mut k,v),
                },
                ("MnIceMaintenance", 0x5c) => pipe(&mut k, vertical),
                ("MnIceMaintenance", 0x16) => turbine(&mut k,false),
                ("MnIceTransfer", _) if transfer_fixture_source(p,x,z).is_some()=>match transfer_fixture_source(p,x,z).unwrap(){
                    TransferFixture::Rail(v)=>roller(&mut k,v),
                    TransferFixture::SignalRail=>transfer_warning(&mut k,true),
                    TransferFixture::SignalBox=>transfer_warning(&mut k,false),
                },
                ("MnIceTransfer", 0x5e) => roller(&mut k, vertical),
                ("MnIceRecords", _) if archive_source(p,x,z).is_some() => archive_case(&mut k,archive_source(p,x,z).unwrap()),
                ("MnIceRecords", 0x5d) => drawer(&mut k, &pp, 14.5),
                _ => switchboard(&mut k, &pp, false),
            }
            if k.mesh.solid.positions.len() > s {
                k.mesh
                    .solid
                    .cutaway_ranges
                    .push(s..k.mesh.solid.positions.len());
            }
            if k.mesh.textured.positions.len() > t {
                k.mesh
                    .textured
                    .cutaway_ranges
                    .push(t..k.mesh.textured.positions.len());
            }
        }
    }
}

#[cfg(test)]
#[test]
fn exact_records_divider_and_shelf_runs_exclude_story_evidence(){
    let p=plans().iter().find(|p|p.map=="MnIceRecords").unwrap();
    let mut counts=[0;2];
    for z in 0..p.height{for x in 0..p.width{if let Some(filing)=archive_source(p,x,z){counts[usize::from(filing)]+=1;}}}
    assert_eq!(counts,[19,9]);
    for (x,z) in [(24,12),(10,14),(18,16),(4,4),(20,4),(26,8),(20,18)]{assert_eq!(archive_source(p,x,z),None);}
}

#[cfg(test)]
#[test]
fn native_maintenance_exact_source_roles_override_wrong_round_stamps(){
    let p=plans().iter().find(|p|p.map=="MnIceMaintenance").unwrap();
    let count=(0..p.height).flat_map(|z|(0..p.width).map(move|x|(x,z)))
        .filter(|&(x,z)|maintenance_kind(p,x,z).is_some()).count();
    assert_eq!(count,14);
    assert_eq!(maintenance_kind(p,20,12),Some(Maintenance::Valve(false)));
    assert_eq!(maintenance_kind(p,18,16),Some(Maintenance::Pipe(true)));
    assert_eq!(maintenance_kind(p,14,12),Some(Maintenance::Gauge));
    assert_eq!(maintenance_kind(p,24,12),Some(Maintenance::Gauge));
    assert_eq!(maintenance_kind(p,6,16),Some(Maintenance::Fan(true)));
    assert_eq!(maintenance_kind(p,14,6),None);
    assert_eq!(maintenance_kind(p,6,8),None);
}

#[cfg(test)]
#[test]
fn transfer_cargo_original_four_blocks_form_one_pallet_not_four_desks(){
    let p=plans().iter().find(|p|p.map=="MnIceTransfer").unwrap();
    assert!(transfer_pallet_source(p));
    assert_ne!(p.cell(4,18).unwrap().1,b'l');
    assert_ne!(p.cell(10,10).unwrap().1,b'l');
    assert_ne!(p.cell(16,6).unwrap().1,b'l');
    assert_ne!(p.cell(20,16).unwrap().1,b'l');
}

#[cfg(test)]
#[test]
fn native_transfer_static_rail_warnings_do_not_replace_live_shutters_or_read_faces(){
    let p=plans().iter().find(|p|p.map=="MnIceTransfer").unwrap();
    let n=(0..p.height).flat_map(|z|(0..p.width).map(move|x|(x,z)))
        .filter(|&(x,z)|transfer_fixture_source(p,x,z).is_some()).count();
    assert_eq!(n,8);
    assert_eq!(transfer_fixture_source(p,16,10),Some(TransferFixture::Rail(true)));
    assert_eq!(transfer_fixture_source(p,22,12),Some(TransferFixture::SignalRail));
    for (x,z) in [(16,6),(20,16),(10,10),(4,18),(4,14),(6,16)]{
        assert!(transfer_fixture_source(p,x,z).is_none());
    }
}
