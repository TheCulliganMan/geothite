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
        // Actual signal-panel sign at (width-5,1) replaces this one native
        // window quarter. The functional clue must not be swallowed by glass.
        if p.map.ends_with("Lantern") && k.plot.z==1 && k.plot.x+5==p.width && block==0x29 {
            k.block([0.68,15.32,7.2,22.65,15.61,15.86],IRON);
            k.block([1.15,14.85,7.8,22.1,15.87,15.95],SILVER);
            k.block([1.60,14.4,8.35,21.65,15.96,15.98],GLASS);
            signal_gear(k,[8.,15.4],[4.3,4.5],15.995);
        } else if pane {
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
// Actual Grand Marais keeper quarters are deliberately offset from the
// even metatile grid. Their four B quarters are ONE bed, not four little
// beds; former generic D/C groups on the outer wall/void were not cabinets.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Keeper {Bed,SideTable,DayDesk,Lockers,Vent,HarborLog}
const KEEPER:&[(Keeper,u8,[usize;4])]=&[
    (Keeper::Bed,b'B',[3,4,2,2]),
    (Keeper::SideTable,b'D',[5,4,1,2]),
    (Keeper::DayDesk,b'D',[10,4,2,2]),
    (Keeper::Lockers,b'C',[12,4,2,2]),
    (Keeper::Vent,b'D',[4,8,2,2]),
    (Keeper::HarborLog,b'D',[10,8,2,2]),
];
fn marais_keeper(p:&Plan)->bool {p.map=="MnGrandMaraisLighthouseQuarters"&&p.width==16&&p.height==12&&admits(p)}
fn keeper_source(p:&Plan,role:u8,[x,z,w,h]:[usize;4])->bool {
    marais_keeper(p)&&(z..z+h).all(|zz|(x..x+w).all(|xx|p.cell(xx,zz)==Some((0x3e,role))))
}
fn open_book(k:&mut Kit<'_>,x:f32,z:f32,w:f32,h:f32,y:f32) {
    k.block([x,x+w,y,y+0.20,z,z+h],IRON);
    for (a,b) in [(x+0.15,x+w*0.49),(x+w*0.51,x+w-0.15)] {
        k.block([a,b,y+0.20,y+0.32,z+0.17,z+h-0.17],[0.93,0.83,0.53]);
        for dz in [0.48,0.92,1.36] {let zz=z+h*dz/2.;k.block([a+0.11,b-0.11,y+0.32,y+0.36,zz,zz+0.06],OAK);}
    }
}
fn keeper_fixture(k:&mut Kit<'_>,kind:Keeper) {
    let cool=[0.58,0.72,0.74];let pale=[0.85,0.87,0.78];let teal=[0.20,0.48,0.41];let light=[0.43,0.70,0.58];
    // Only the completed source rectangle covers its fallback art. Keep the
    // original fixture foot and room collision, rather than add walkable area.
    k.block([0.,16.,0.025,0.12,0.,16.],IRON);
    match kind {
        Keeper::Bed=>{
            for x in [0.75,13.8] {for z in [0.75,13.8] {k.block([x,x+1.02,0.12,2.4,z,z+1.02],IRON);}}
            k.block([0.40,15.60,2.4,3.10,0.45,15.55],SILVER);
            k.block([0.70,15.30,3.1,4.8,0.7,15.25],pale);
            k.block([0.72,15.28,4.8,5.5,6.05,15.26],teal);
            k.block([1.60,14.40,5.5,5.64,6.5,14.9],light);
            for z in [8.5,11.0,13.4] {k.block([1.0,15.0,5.65,5.73,z,z+0.16],teal);}
            k.block([1.0,15.0,4.84,6.0,1.3,5.5],[0.94,0.91,0.70]);
            k.block([0.45,15.55,2.5,7.6,0.45,1.08],IRON);
            k.block([0.7,15.3,6.8,7.6,0.37,1.15],SILVER);
            for x in [1.0,14.0] {k.block([x,x+0.60,3.0,6.0,14.7,15.35],IRON);}
        }
        Keeper::SideTable=>{
            drawers(k,cool,SILVER);k.block([1.7,14.3,6.3,6.65,1.1,14.8],pale);
        }
        Keeper::DayDesk=>{
            drawers(k,cool,SILVER);
            // Cup rests beside the keeper's open paper on actual blue cabinet.
            k.ring([3.1,6.1],&[(1.15,6.3,IRON),(1.20,6.5,pale),(1.12,8.1,pale),(0.87,8.1,SILVER),(0.73,7.7,IRON),(0.,7.7,IRON)]);
            k.block([4.18,4.8,6.85,7.9,5.75,6.4],pale);
            open_book(k,7.4,2.2,6.8,9.2,6.3);
        }
        Keeper::Lockers=>{
            for i in 0..2 {let x=0.65+i as f32*7.4;
                k.block([x,x+7.1,0.12,1.2,0.9,15.0],IRON);
                k.block([x+0.12,x+6.98,1.2,13.0,1.0,14.45],cool);
                k.block([x+0.46,x+6.65,7.0,12.4,14.46,14.71],IRON);
                for y in [7.5,8.65,9.8,10.95] {k.block([x+0.8,x+6.30,y,y+0.4,14.72,14.87],SILVER);}
                k.block([x+0.46,x+6.65,1.7,6.6,14.46,14.71],if i==0{GOLD}else{SILVER});
                k.block([x+3.0,x+4.1,4.4,4.8,14.72,14.98],IRON);
                k.block([x-0.04,x+7.14,13.0,13.45,0.7,14.75],SILVER);
            }
        }
        Keeper::Vent=>{
            k.block([0.6,15.4,0.12,1.05,0.7,15.15],IRON);
            k.block([0.8,15.2,1.05,12.7,0.95,14.1],SILVER);
            k.block([1.35,14.65,3.05,12.0,14.11,14.45],IRON);
            for i in 0..7 {let y=3.40+i as f32*1.19;k.block([1.62,14.38,y,y+0.42,14.46,14.93],pale);}
            k.block([10.25,13.75,1.5,2.65,14.11,14.51],cool);
            k.block([12.04,13.14,1.78,2.37,14.52,14.72],IRON);
        }
        Keeper::HarborLog=>{
            drawers(k,cool,SILVER);
            // Actual CLIMB DECK log sign at (10,8): readable physical harbor
            // channel chart beside the telemetry panel (not another lamp).
            open_book(k,1.2,2.0,6.4,9.6,6.3);
            k.block([1.65,4.1,6.68,6.76,3.3,3.6],IRON);
            k.block([4.1,4.45,6.68,6.76,3.3,7.1],IRON);
            k.block([4.45,6.5,6.68,6.76,7.0,7.35],IRON);
            k.block([8.25,14.8,6.3,7.7,1.1,10.75],IRON);
            k.block([8.8,14.25,7.7,8.05,1.7,10.15],SILVER);
            k.block([9.15,13.9,8.05,8.17,2.05,9.8],GLASS);
            for (a,b,z) in [(9.7,11.1,4.0),(11.0,12.4,4.7),(12.3,13.25,4.45)] {k.block([a,b,8.17,8.22,z,z+0.24],LENS);}
            for x in [9.3,11.05,12.8] {k.block([x,x+0.7,8.05,8.24,10.2,10.55],GOLD);}
        }
    }
}
// The historic Split Rock quarters have warm timber, a real stove, two
// pillows and the actual cliff-tram log exhibit. Each original 2x2 group
// is a distinct composed piece, never the shared cabinet fallback.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum HistoricKeeper {ReadingDesk,Library,Bed,Drawers,TramLog,Stove}
const HISTORIC_KEEPER:&[(HistoricKeeper,u8,[usize;4])]=&[
    (HistoricKeeper::ReadingDesk,b'D',[8,4,2,2]),
    (HistoricKeeper::Library,b'C',[2,6,2,2]),
    (HistoricKeeper::Bed,b'B',[10,6,2,2]),
    (HistoricKeeper::Drawers,b'C',[12,6,2,2]),
    (HistoricKeeper::TramLog,b'D',[4,8,2,2]),
    (HistoricKeeper::Stove,b'C',[12,8,2,2]),
];
fn split_keeper(p:&Plan)->bool {p.map=="MnR11SplitRockLighthouseQuarters"&&p.width==16&&p.height==12&&admits(p)}
fn historic_keeper_source(p:&Plan,role:u8,[x,z,w,h]:[usize;4])->bool {
    split_keeper(p)&&(z..z+h).all(|zz|(x..x+w).all(|xx|p.cell(xx,zz)==Some((0x3e,role))))
}
fn keeper_books(k:&mut Kit<'_>,x:f32,z:f32,base:f32,span:f32){
    let colors=[[0.17,0.29,0.44],[0.48,0.20,0.12],[0.76,0.57,0.27],[0.11,0.31,0.28],[0.28,0.20,0.13]];
    for i in 0..6 {let a=x+i as f32*span/6.;let w=span/6.-0.12;let h=3.3+(i%3) as f32*0.43;
        k.block([a,a+w,base,base+h,z,z+3.8],colors[i%colors.len()]);
        k.block([a+0.14,a+w-0.14,base+0.42,base+0.66,z+3.81,z+3.92],CREAM);
        k.block([a+0.14,a+w-0.14,base+h-0.55,base+h-0.34,z+3.81,z+3.92],GOLD);
    }
}
fn historic_keeper_fixture(k:&mut Kit<'_>,kind:HistoricKeeper){
    let walnut=[0.26,0.13,0.085];let trim=[0.52,0.29,0.14];let warm=[0.71,0.46,0.25];let cream=[0.90,0.81,0.60];let dark=[0.09,0.07,0.06];
    k.block([0.,16.,0.025,0.12,0.,16.],walnut);
    match kind {
        HistoricKeeper::ReadingDesk=>{
            drawers(k,warm,trim);open_book(k,1.1,2.0,6.1,8.0,6.3);
            k.ring([11.3,5.0],&[(1.65,6.3,walnut),(1.8,6.6,GOLD),(1.0,6.95,trim),(0.32,7.2,GOLD),(0.32,10.25,GOLD),(1.35,10.35,IRON),(2.15,10.6,[0.12,0.39,0.44]),(1.15,12.4,[0.34,0.62,0.66]),(0.,12.7,IRON)]);
        }
        HistoricKeeper::Library=>{
            drawers(k,warm,trim);
            k.block([0.65,15.35,6.3,13.4,0.75,2.1],walnut);
            for x in [0.65,14.3] {k.block([x,x+1.05,6.3,13.4,2.1,7.3],trim);}
            k.block([0.40,15.60,13.4,14.05,0.5,7.60],trim);
            keeper_books(k,1.85,2.4,6.3,12.3);
        }
        HistoricKeeper::Bed=>{
            for x in [0.8,13.8] {for z in [0.8,13.8] {k.block([x,x+1.0,0.12,2.45,z,z+1.0],walnut);}}
            k.block([0.4,15.6,2.45,3.2,0.45,15.55],trim);
            k.block([0.65,15.35,3.2,4.9,0.62,15.25],cream);
            k.block([0.68,15.32,4.9,5.55,6.04,15.28],[0.24,0.48,0.34]);
            k.block([0.9,15.1,5.55,5.68,6.55,14.95],[0.49,0.67,0.39]);
            for i in 0..6 {for j in 0..3 {let x=1.25+i as f32*2.3;let z=7.25+j as f32*2.5;let v=if (i+j)%2==0 {[0.29,0.49,0.31]}else{[0.66,0.74,0.41]};k.block([x,x+1.1,5.69,5.75,z,z+1.1],v);}}
            for x in [0.95,8.2] {k.block([x,x+6.75,4.95,6.45,1.45,5.55],cream);k.block([x+0.25,x+6.50,6.45,6.58,1.7,5.25],[0.96,0.88,0.67]);}
            k.block([0.4,15.6,2.5,8.35,0.45,1.15],trim);
            k.block([0.3,15.7,8.35,8.8,0.32,1.3],GOLD);
        }
        HistoricKeeper::Drawers=>{
            // Actual source two-tier gold-front cabinet with books above.
            k.block([0.65,15.35,0.12,1.0,0.75,15.25],walnut);
            k.block([0.8,15.2,1.0,10.9,1.0,14.75],trim);
            for x in [1.15,8.15] {for y in [1.55,4.6,7.65] {
                k.block([x,x+6.7,y,y+2.78,14.76,14.92],dark);
                k.block([x+0.21,x+6.49,y+0.19,y+2.59,14.93,15.07],warm);
                k.block([x+0.44,x+6.26,y+0.40,y+2.38,15.08,15.15],GOLD);
                k.block([x+2.32,x+4.38,y+1.47,y+1.78,15.16,15.34],cream);
            }}
            k.block([0.45,15.55,10.9,11.4,0.6,15.3],trim);
            k.block([0.8,15.2,11.4,15.9,0.8,2.0],walnut);
            for x in [0.8,14.25] {k.block([x,x+0.95,11.4,15.9,2.0,7.0],trim);}
            k.block([0.55,15.45,15.9,16.25,0.6,7.15],trim);
            keeper_books(k,1.8,2.12,11.4,12.4);
        }
        HistoricKeeper::TramLog=>{
            // Existing (4,8) SPLIT ROCK LOG explains how supplies rode the
            // cliff tram. The source's dark framed diagonal exhibit becomes
            // a low physical museum model, with its gold track and cart.
            k.block([0.45,15.55,0.12,1.2,0.65,15.35],walnut);
            k.block([0.55,15.45,1.2,4.4,0.75,15.25],trim);
            k.block([0.3,15.7,4.4,4.9,0.5,15.5],GOLD);
            let plane=|x:f32,z:f32,dy:f32|[x,5.0+(14.8-z)*0.45+dy,z];
            k.face([plane(0.75,0.65,0.),plane(0.75,14.8,0.),plane(15.25,14.8,0.),plane(15.25,0.65,0.)],dark);
            for (a,b) in [(2.7,3.2),(4.0,4.5)] {
                k.face([plane(a,12.5,0.10),plane(a+8.5,2.0,0.10),plane(b+8.5,2.0,0.10),plane(b,12.5,0.10)],GOLD);
            }
            for i in 0..7 {let t=i as f32/6.;let (x,z)=(2.45+t*8.5,12.5-t*10.5);k.face([plane(x,z,0.16),plane(x+2.2,z,0.16),plane(x+2.2,z+0.28,0.16),plane(x,z+0.28,0.16)],cream);}
            let c=[8.1,8.4];let y=plane(c[0],c[1],0.22)[1];
            k.block([6.85,9.75,y,y+1.25,6.95,9.1],warm);
            k.block([7.07,9.53,y+1.25,y+1.48,7.1,8.95],GOLD);
            k.block([7.15,9.45,y+0.32,y+1.0,9.11,9.26],dark);
            for x in [1.05,14.95] {k.block([x-0.15,x+0.15,4.9,11.3,0.65,1.0],trim);}
            k.block([0.65,15.35,11.3,11.75,0.4,0.95],GOLD);
        }
        HistoricKeeper::Stove=>{
            // Actual lower-left iron stove and upper pipe in the combined
            // source 2x2 slot; the right remains its own wooden dresser.
            for x in [0.75,6.0] {for z in [1.5,12.0] {k.block([x,x+0.70,0.12,1.8,z,z+0.65],IRON);}}
            k.block([0.75,6.85,1.8,9.2,1.0,13.0],IRON);
            k.block([0.45,7.15,9.2,9.85,0.7,13.3],SILVER);
            k.block([1.25,6.35,3.2,7.95,13.01,13.24],dark);
            k.block([1.63,5.97,3.65,7.55,13.25,13.45],[0.80,0.32,0.10]);
            for (x,y) in [(2.0,4.6),(3.0,6.1),(4.1,5.0),(5.1,6.5)] {k.block([x,x+0.53,3.8,y,13.46,13.52],[0.98,0.68,0.24]);}
            k.block([1.2,6.4,2.78,3.15,13.43,13.67],SILVER);
            k.ring([3.75,3.6],&[(1.28,9.85,IRON),(1.28,15.0,IRON),(1.43,15.26,SILVER),(1.2,15.54,IRON),(1.2,18.12,IRON),(0.,18.12,IRON)]);
            k.block([8.1,15.35,0.12,1.0,0.8,15.1],walnut);
            k.block([8.2,15.25,1.0,11.2,1.0,14.6],warm);
            for y in [2.0,5.0,8.0] {k.block([8.65,14.8,y,y+2.6,14.61,14.83],dark);k.block([8.85,14.6,y+0.18,y+2.42,14.84,15.0],GOLD);k.block([10.8,12.65,y+1.25,y+1.54,15.01,15.22],cream);}
            k.block([7.95,15.55,11.2,11.75,0.65,15.3],trim);
            k.block([8.85,14.55,11.75,11.95,1.65,7.0],cream);
            k.ring([12.1,10.0],&[(1.15,11.75,IRON),(1.20,12.0,cream),(1.10,13.2,cream),(0.86,13.2,SILVER),(0.66,12.9,IRON),(0.,12.9,IRON)]);
        }
    }
}
// Ground floor exhibit identities are the real lighthouse story signs,
// not three copies of a generic instrument drawer. The odd right halves of
// $49/$4e are old solid approaches, never another full instrument cabinet.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum EntryFixture {HarborGauge,HarborFeed,HistoricBeacon,DriveGear,FogLog}
const ENTRY:&[(EntryFixture,&str,u16,[usize;4])]=&[
    (EntryFixture::HarborGauge,"MnGrandMaraisLighthouse",0x47,[6,4,2,2]),
    (EntryFixture::HarborFeed,"MnGrandMaraisLighthouse",0x3e,[10,4,2,2]),
    (EntryFixture::HistoricBeacon,"MnR11SplitRockLighthouse",0x2f,[8,4,2,2]),
    (EntryFixture::DriveGear,"MnR11SplitRockLighthouse",0x3e,[12,4,2,2]),
    (EntryFixture::FogLog,"MnR11SplitRockLighthouse",0x3e,[12,6,2,2]),
];
fn entry_room(p:&Plan)->bool {admits(p)&&p.height==10&&((p.map=="MnGrandMaraisLighthouse"&&p.width==14)||(p.map=="MnR11SplitRockLighthouse"&&p.width==16))}
fn entry_source(p:&Plan,name:&str,block:u16,[x,z,w,h]:[usize;4])->bool {
    entry_room(p)&&p.map==name&&(z..z+h).all(|zz|(x..x+w).all(|xx|p.cell(xx,zz)==Some((block,b'M'))))
}
// Physical vertical stepped circular instrument face, y up, south-facing.
fn face_dial(k:&mut Kit<'_>,[x,y]:[f32;2],[rx,ry]:[f32;2],z:f32,c:Paint,inner:f32){
    let q=|i:usize,s:f32|{let a=i as f32*std::f32::consts::TAU/32.;[x+rx*s*a.cos(),y+ry*s*a.sin(),z]};
    for i in 0..32 {k.face([q(i,1.),q(i+1,1.),q(i+1,inner),q(i,inner)],c);}
}
fn entry_fixture(k:&mut Kit<'_>,kind:EntryFixture){
    let dark=[0.11,0.075,0.05];let warm=[0.65,0.37,0.16];let gold=[0.88,0.62,0.22];let cream=[0.91,0.83,0.60];
    k.block([0.,16.,0.025,0.12,0.,16.],IRON);
    match kind {
        EntryFixture::HarborGauge=>{
            drawers(k,warm,GOLD);
            k.block([0.7,7.5,6.3,13.0,0.7,6.8],OAK);
            k.block([0.95,7.25,6.55,12.75,6.81,7.35],GOLD);
            face_dial(k,[4.10,9.65],[2.55,2.72],7.36,IRON,0.);
            face_dial(k,[4.10,9.65],[2.30,2.46],7.38,cream,0.);
            for i in 0..12 {let a=i as f32*std::f32::consts::TAU/12.;let x=4.10+1.93*a.cos();let y=9.65+2.06*a.sin();k.block([x-0.10,x+0.10,y-0.12,y+0.12,7.39,7.43],dark);}
            k.block([4.0,4.20,9.62,11.15,7.44,7.50],dark);
            k.block([4.1,5.28,9.55,9.77,7.45,7.51],dark);
            open_book(k,8.25,2.0,6.7,9.1,6.3);
        }
        EntryFixture::HarborFeed=>{
            // Real beacon feed station at (10,4), amber controls at left,
            // blue telemetry screen at right with its source wiring return.
            drawers(k,warm,OAK);
            k.block([0.75,15.25,6.3,12.3,0.65,5.4],OAK);
            k.block([1.25,7.5,6.65,11.95,5.41,6.1],gold);
            k.block([1.80,6.95,8.88,11.37,6.11,6.30],IRON);
            k.block([2.1,6.65,9.20,11.05,6.31,6.49],cream);
            for x in [2.35,5.6] {k.block([x,x+1.12,7.2,8.4,6.14,6.38],dark);k.block([x+0.18,x+0.94,7.4,8.2,6.39,6.52],gold);}
            k.block([8.0,14.65,6.65,11.95,5.41,6.12],SILVER);
            k.block([8.42,14.23,7.55,11.35,6.13,6.35],IRON);
            k.block([8.75,13.90,7.85,11.05,6.36,6.55],GLASS);
            for (a,b,h) in [(9.1,10.8,8.6),(10.75,12.2,9.12),(12.15,13.55,8.94)] {k.block([a,b,h,h+0.15,6.56,6.60],LENS);}
            // Physical exposed signal conduit anchored to the case, never
            // running through the adjacent walkable approaches.
            k.block([7.40,7.75,10.9,11.25,3.50,5.65],IRON);
            k.block([7.40,7.75,11.25,13.05,3.50,3.83],IRON);
            k.block([7.40,7.75,13.05,13.33,2.0,3.83],IRON);
            k.block([7.5,8.7,6.3,6.55,8.1,11.5],IRON);
        }
        EntryFixture::HistoricBeacon=>{
            // Original brightly illuminated freestanding test beacon model,
            // separate from the big lantern on the upper gallery.
            k.block([0.6,15.4,0.12,1.0,0.7,15.25],IRON);
            k.block([0.95,15.05,1.0,4.65,1.0,14.95],[0.16,0.31,0.40]);
            for x in [2.0,5.2,8.4,11.6] {k.block([x,x+1.05,1.7,4.0,14.96,15.16],IRON);}
            k.block([0.5,15.5,4.65,5.4,0.6,15.35],SILVER);
            k.ring([8.,8.],&[(5.35,5.4,GOLD),(5.35,6.1,gold),(4.5,6.45,IRON),(4.3,6.8,gold),(4.5,8.0,[0.98,0.67,0.20]),(4.72,10.3,[1.,0.84,0.40]),(4.5,13.4,[1.,0.93,0.63]),(4.3,14.7,gold),(4.9,15.15,GOLD),(5.3,15.6,IRON),(3.5,16.8,IRON),(0.,17.7,SILVER)]);
            for x in [2.9,13.1] {for z in [3.0,13.0] {k.block([x-0.20,x+0.20,6.1,15.6,z-0.20,z+0.20],GOLD);}}
            face_dial(k,[8.,10.8],[3.15,3.9],12.98,gold,0.78);
            face_dial(k,[8.,10.8],[2.45,3.0],13.02,[1.,0.94,0.68],0.);
        }
        EntryFixture::DriveGear=>{
            // Existing (12,4) gear-train explanation, visible intermeshing
            // brass drive cogs inside the authentic dark framed exhibit.
            k.block([0.65,15.35,0.12,1.25,0.7,15.25],dark);
            k.block([0.8,15.2,1.25,5.5,0.9,14.95],OAK);
            k.block([0.4,15.6,5.5,6.05,0.55,15.35],warm);
            k.block([1.0,15.0,6.05,15.40,0.8,5.2],dark);
            k.block([1.0,15.0,15.4,15.95,0.6,5.45],GOLD);
            for (x,y,rx,ry) in [(5.5,11.0,3.1,3.8),(11.25,8.25,2.0,2.4)] {
                face_dial(k,[x,y],[rx,ry],5.35,gold,0.70);
                for i in 0..12 {let a=i as f32*std::f32::consts::TAU/12.;let xx=x+rx*a.cos();let yy=y+ry*a.sin();k.block([xx-0.27,xx+0.27,yy-0.35,yy+0.35,5.34,5.72],GOLD);}
                for i in 0..5 {let a=(i as f32+0.5)*std::f32::consts::TAU/5.;let q=|r:f32,d:f32|[x+rx*r*a.cos()-d*a.sin(),y+ry*r*a.sin()+d*a.cos(),5.70];k.face([q(0.15,-0.21),q(0.80,-0.21),q(0.80,0.21),q(0.15,0.21)],gold);}
                face_dial(k,[x,y],[rx*0.23,ry*0.23],5.78,GOLD,0.);
            }
        }
        EntryFixture::FogLog=>{
            // Original sign at (12,6) exposes fog-signal history through a
            // large red-bound upright volume and an open cream log book.
            drawers(k,warm,GOLD);
            k.block([1.0,6.7,6.3,10.8,1.3,5.0],[0.67,0.17,0.11]);
            k.block([1.3,6.4,10.8,11.1,1.57,4.7],cream);
            k.block([1.15,1.7,6.3,10.8,5.01,5.11],GOLD);
            for y in [7.0,9.9] {k.block([2.0,6.2,y,y+0.22,5.12,5.2],gold);}
            open_book(k,8.,1.65,6.9,10.5,6.3);
        }
    }
}
// Exact upper gallery art: two narrative telescopes, actual source gauge
// and drive panels, and the historic deck's calibration/map/winding stations.
// The remaining wall/void M quarters are not four generic instrument desks.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum DeckFixture {Scope,Gauge,Gear,Calibration,CliffView,Chart,Winder}
const DECK:&[(DeckFixture,&str,[usize;4])]=&[
    (DeckFixture::Scope,"MnGrandMaraisLighthouseLantern",[10,8,1,1]),
    (DeckFixture::Gauge,"MnGrandMaraisLighthouseLantern",[3,10,1,2]),
    (DeckFixture::Gear,"MnGrandMaraisLighthouseLantern",[10,10,1,2]),
    (DeckFixture::Calibration,"MnR11SplitRockLighthouseLantern",[12,2,2,2]),
    (DeckFixture::Scope,"MnR11SplitRockLighthouseLantern",[12,8,1,1]),
    (DeckFixture::CliffView,"MnR11SplitRockLighthouseLantern",[12,9,2,1]),
    (DeckFixture::Chart,"MnR11SplitRockLighthouseLantern",[2,10,2,2]),
    (DeckFixture::Winder,"MnR11SplitRockLighthouseLantern",[12,10,2,2]),
];
fn deck_room(p:&Plan)->bool {admits(p)&&p.height==14&&((p.map=="MnGrandMaraisLighthouseLantern"&&p.width==14)||(p.map=="MnR11SplitRockLighthouseLantern"&&p.width==16))}
fn deck_source(p:&Plan,name:&str,[x,z,w,h]:[usize;4])->bool {deck_room(p)&&p.map==name&&(z..z+h).all(|zz|(x..x+w).all(|xx|p.cell(xx,zz)==Some((0x3e,b'M'))))}
fn signal_gear(k:&mut Kit<'_>,[x,y]:[f32;2],[rx,ry]:[f32;2],z:f32){
    let gold=[0.91,0.65,0.24];
    face_dial(k,[x,y],[rx,ry],z,gold,0.63);
    for i in 0..8 {let a=i as f32*std::f32::consts::TAU/8.;let q=|r:f32,d:f32|[x+rx*r*a.cos()-d*a.sin(),y+ry*r*a.sin()+d*a.cos(),z];k.face([q(0.86,-0.32),q(1.12,-0.32),q(1.12,0.32),q(0.86,0.32)],gold);}
    face_dial(k,[x,y],[rx*0.20,ry*0.20],z,gold,0.);
}
// A genuinely angled, capped cylinder. The old telescope was an axis-
// aligned gold rectangular block on three vertical sticks.
fn scope_tube(k:&mut Kit<'_>,a:[f32;3],b:[f32;3],r:f32,s:f32,c:Paint,cap:Option<Paint>){
    let d=[b[0]-a[0],b[1]-a[1],b[2]-a[2]];let len=(d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt();let xz=(d[0]*d[0]+d[2]*d[2]).sqrt();
    let u=if xz<0.001 {[1.,0.,0.]}else{[d[2]/xz,0.,-d[0]/xz]};
    let v=[(d[1]*u[2]-d[2]*u[1])/len,(d[2]*u[0]-d[0]*u[2])/len,(d[0]*u[1]-d[1]*u[0])/len];
    let q=|j:usize,p:[f32;3],r:f32|{let t=j as f32*std::f32::consts::TAU/16.;std::array::from_fn(|i|p[i]+r*(u[i]*t.cos()+v[i]*t.sin()))};
    for i in 0..16 {k.face([q(i,a,r),q(i+1,a,r),q(i+1,b,s),q(i,b,s)],c);if let Some(cap)=cap{k.face([q(i,b,s),q(i+1,b,s),b,b],cap);}}
}
fn observation_scope(k:&mut Kit<'_>,historic:bool){
    let metal=if historic{GOLD}else{[0.72,0.49,0.24]};
    let hub=[7.7,10.7,8.4];
    for foot in [[2.5,0.65,3.4],[12.8,0.65,5.0],[8.0,0.65,14.1]] {
        scope_tube(k,foot,hub,0.28,0.52,IRON,Some(SILVER));
        k.block([foot[0]-0.63,foot[0]+0.63,0.12,0.7,foot[2]-0.63,foot[2]+0.63],IRON);
    }
    k.ring([hub[0],hub[2]],&[(1.06,10.55,IRON),(1.24,10.90,metal),(0.82,11.2,SILVER),(0.33,12.8,IRON)]);
    let a=[4.8,12.3,11.6];let b=[11.3,16.0,4.4];let at=|t:f32|std::array::from_fn(|i|a[i]+(b[i]-a[i])*t);
    scope_tube(k,at(0.0),at(0.18),0.66,0.83,IRON,Some(IRON));
    scope_tube(k,at(0.18),at(0.80),0.96,1.48,metal,None);
    for (lo,hi,r) in [(0.18,0.22,1.1),(0.53,0.57,1.30),(0.80,0.88,1.58)] {scope_tube(k,at(lo),at(hi),r,r,SILVER,None);}
    scope_tube(k,at(0.88),at(1.0),1.50,1.28,metal,Some(GLASS));
    scope_tube(k,at(1.0),at(1.015),1.16,1.03,GLASS,Some(LENS));
}
fn deck_fixture(k:&mut Kit<'_>,kind:DeckFixture,historic:bool){
    let warm=[0.64,0.38,0.17];let cream=[0.90,0.83,0.60];let dark=[0.09,0.13,0.17];
    k.block([0.,16.,0.025,0.12,0.,16.],IRON);
    match kind {
        DeckFixture::Scope=>observation_scope(k,historic),
        DeckFixture::Gauge|DeckFixture::Gear=>{
            k.block([0.55,15.45,0.12,1.3,0.75,15.1],IRON);
            k.block([0.75,15.25,1.3,14.65,1.0,12.65],IRON);
            k.block([0.52,15.48,14.65,15.15,0.65,12.92],SILVER);
            k.block([1.15,14.85,2.1,14.02,12.66,13.33],GLASS);
            if kind==DeckFixture::Gauge {
                face_dial(k,[8.,9.65],[4.4,4.25],13.35,SILVER,0.);
                face_dial(k,[8.,9.65],[3.7,3.75],13.40,cream,0.);
                k.block([7.78,8.22,9.6,12.6,13.43,13.53],dark);
                k.block([7.95,10.75,9.42,9.85,13.43,13.53],dark);
            }else{signal_gear(k,[8.,9.65],[4.2,4.25],13.36);}
            for x in [3.2,6.8,10.4] {k.block([x,x+2.0,3.0,4.65,13.35,13.65],SILVER);k.block([x+0.32,x+1.68,3.25,4.4,13.66,13.77],cream);}
        }
        DeckFixture::Calibration=>{
            drawers(k,warm,OAK);
            k.block([0.85,15.15,6.3,12.8,0.8,4.3],OAK);
            k.block([1.1,7.2,6.8,12.45,4.31,4.7],dark);
            face_dial(k,[4.15,9.6],[2.55,2.47],4.71,cream,0.);
            k.block([4.0,4.30,9.5,11.5,4.72,4.8],IRON);
            k.block([7.85,14.83,6.8,12.45,4.31,4.85],SILVER);
            k.block([8.3,14.4,7.55,11.6,4.86,5.15],IRON);
            k.block([8.65,14.05,7.85,11.3,5.16,5.27],GLASS);
            for y in [8.4,9.15,9.9] {k.block([9.1,13.6,y,y+0.20,5.28,5.33],SILVER);}
        }
        DeckFixture::CliffView=>{
            // Existing source lower two blue lake/cliff illustrations under
            // the telescope; no new floor traversals or interaction panel.
            k.block([0.42,15.58,0.12,1.2,0.72,15.3],dark);
            k.block([0.6,15.4,1.2,5.9,0.9,14.6],SILVER);
            for (a,b) in [(1.0,7.8),(8.2,15.0)] {
                k.block([a,b,2.1,5.6,14.61,14.84],GLASS);
                k.block([a+0.23,b-0.23,2.3,3.7,14.85,14.93],[0.34,0.64,0.73]);
                let x=(a+b)*0.5;k.face([[a+0.2,3.7,14.94],[x,5.1,14.94],[b-0.2,4.15,14.94],[b-0.2,3.7,14.94]],IRON);
            }
            k.block([0.4,15.6,5.9,6.25,0.6,14.92],OAK);
        }
        DeckFixture::Chart=>{
            drawers(k,warm,OAK);open_book(k,1.15,1.65,7.35,10.4,6.3);
            k.block([1.7,3.7,6.68,6.76,3.6,3.88],IRON);
            k.block([3.5,3.8,6.68,6.76,3.6,7.0],IRON);
            k.block([3.8,6.5,6.68,6.76,6.72,7.0],IRON);
            k.ring([11.55,6.0],&[(2.25,6.3,OAK),(2.38,6.55,GOLD),(2.04,6.60,IRON),(1.9,6.63,cream),(0.,6.63,cream)]);
            k.block([11.36,11.74,6.64,6.76,4.55,7.32],IRON);
        }
        DeckFixture::Winder=>{
            drawers(k,warm,OAK);
            k.block([0.65,15.35,6.3,7.04,0.75,14.92],SILVER);
            for (x,r) in [(4.15,2.0),(11.2,1.78)] {
                k.block([x-r-0.45,x+r+0.45,7.04,11.9,1.2,10.65],IRON);
                for z in [2.0,9.4] {scope_tube(k,[x,9.65,z],[x,9.65,z+0.46],r+0.27,r+0.27,SILVER,Some(IRON));}
                scope_tube(k,[x,9.65,2.46],[x,9.65,9.4],r*0.72,r*0.72,GOLD,None);
                k.block([x-0.58,x+0.58,8.4,10.8,10.66,11.15],SILVER);
            }
            k.block([2.0,14.0,11.9,12.27,1.0,10.9],OAK);
        }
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
    if marais_keeper(p) && id==0x3e {
        // Exact visible masonry/room void in the native 2D source is not
        // another cabinet; keep its source fallback when clipped.
        k.top(0.02);
        if matches!((k.plot.x,k.plot.z),(2,4)|(3,6|7|8)|(12,6|7|8)) {
            k.block([0.,16.,0.025,2.35,0.,16.],[0.58,0.72,0.74]);
            k.block([0.,16.,2.35,2.65,0.,16.],SILVER);
        }
        return true;
    }
    if split_keeper(p) && id==0x3e {k.top(0.02);return true;}
    if deck_room(p)&&id==0x3e&&role==b'M' {
        k.top(0.02);
        if matches!((p.map.as_str(),k.plot.x,k.plot.z),
          ("MnGrandMaraisLighthouseLantern",2|3,8)|( "MnGrandMaraisLighthouseLantern",3,9)|( "MnGrandMaraisLighthouseLantern",10,9)|( "MnGrandMaraisLighthouseLantern",11,8)|( "MnR11SplitRockLighthouseLantern",13,8)) {
            let (body,cap)=colors(p);k.block([0.,16.,0.025,2.3,0.,16.],body);k.block([0.,16.,2.3,2.6,0.,16.],cap);
        }
        return true;
    }
    if entry_room(p)&&role==b'M' {
        k.top(0.02);
        // Existing half-block source wall strips at (7,6/7) and (3,4/5)
        // must remain visibly solid, but are not four duplicate consoles.
        if matches!((p.map.as_str(),id,k.plot.x,k.plot.z),("MnGrandMaraisLighthouse",0x49,7,6|7)|("MnR11SplitRockLighthouse",0x4e,3,4|5)) {
            let metal=if modern(p){SILVER}else{OAK};
            k.block([0.4,15.6,0.025,0.9,0.0,16.],IRON);
            k.block([2.0,14.0,0.9,2.7,0.0,16.],metal);
            k.block([1.45,14.55,2.7,3.1,0.0,16.],GOLD);
        }
        return true;
    }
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
    if marais_keeper(p) {
        for &(kind,role,rect) in KEEPER {
            if !keeper_source(p,role,rect){continue;}
            if let Some(pp)=link::group(mesh,g,plots,role,rect){
                let start=mesh.solid.positions.len();let mut k=link::model(mesh,g,&pp,finish(&p.style));keeper_fixture(&mut k,kind);
                k.mesh.solid.cutaway_ranges.push(start..k.mesh.solid.positions.len());
            }
        }
        return;
    }
    if split_keeper(p) {
        for &(kind,role,rect) in HISTORIC_KEEPER {
            if !historic_keeper_source(p,role,rect){continue;}
            if let Some(pp)=link::group(mesh,g,plots,role,rect){
                let start=mesh.solid.positions.len();let mut k=link::model(mesh,g,&pp,finish(&p.style));historic_keeper_fixture(&mut k,kind);
                k.mesh.solid.cutaway_ranges.push(start..k.mesh.solid.positions.len());
            }
        }
        return;
    }
    if entry_room(p) {
        for &(kind,name,block,rect) in ENTRY {
            if !entry_source(p,name,block,rect){continue;}
            if let Some(pp)=link::group(mesh,g,plots,b'M',rect){
                let start=mesh.solid.positions.len();let mut k=link::model(mesh,g,&pp,finish(&p.style));entry_fixture(&mut k,kind);
                k.mesh.solid.cutaway_ranges.push(start..k.mesh.solid.positions.len());
            }
        }
        return;
    }
    if deck_room(p) {
        for &(kind,name,rect) in DECK {
            if !deck_source(p,name,rect){continue;}
            if let Some(pp)=link::group(mesh,g,plots,b'M',rect){
                let start=mesh.solid.positions.len();let mut k=link::model(mesh,g,&pp,finish(&p.style));deck_fixture(&mut k,kind,!modern(p));
                k.mesh.solid.cutaway_ranges.push(start..k.mesh.solid.positions.len());
            }
        }
        return;
    }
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
    fn lantern_deck_scopes_and_signal_panel_keep_actual_narrative_positions() {
        let grid=GridGeometry{width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        for &(kind,name,[x,z,w,h]) in DECK {
            let id=plans().iter().position(|p|p.map==name).unwrap();let p=&plans()[id];assert!(deck_source(p,name,[x,z,w,h]));assert_eq!(p.cell(p.width-5,1),Some((0x29,b'W')));
            if kind==DeckFixture::Scope {assert_eq!((x,z,w,h),(p.width-4,8,1,1));}
            let mut mesh=TerrainMeshData::default();let mut k=Kit{mesh:&mut mesh,grid:&grid,plot:Plot{column:0,row:0,x,z,role:b'M',plan:id},p:finish(&p.style),origin:[0.,0.],scale:[1.,1.,1.]};deck_fixture(&mut k,kind,!modern(p));
            assert!(mesh.solid.positions.iter().all(|p|p.iter().all(|v|v.is_finite())&&(0.0..=16.).contains(&p[0])&&(0.0..=16.).contains(&p[2])&&(0.0..=19.).contains(&p[1])));
            assert!(mesh.authored_cells.is_empty()&&mesh.footing_heights.is_empty());
        }
    }
    #[test]
    fn lighthouse_ground_story_stations_keep_exact_native_block_and_half_wall_approaches() {
        let grid=GridGeometry{width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        for &(kind,name,block,[x,z,w,h]) in ENTRY {
            let id=plans().iter().position(|p|p.map==name).unwrap();let p=&plans()[id];assert!(entry_source(p,name,block,[x,z,w,h]));
            let mut mesh=TerrainMeshData::default();let mut k=Kit{mesh:&mut mesh,grid:&grid,plot:Plot{column:0,row:0,x,z,role:b'M',plan:id},p:finish(&p.style),origin:[0.,0.],scale:[1.,1.,1.]};entry_fixture(&mut k,kind);
            assert!(mesh.solid.positions.iter().all(|p|p.iter().all(|v|v.is_finite())&&(0.0..=16.).contains(&p[0])&&(0.0..=16.).contains(&p[2])&&(0.0..=18.).contains(&p[1])));
            assert!(mesh.authored_cells.is_empty()&&mesh.footing_heights.is_empty());
        }
        let p=plans().iter().find(|p|p.map=="MnGrandMaraisLighthouse").unwrap();assert_eq!(p.cell(7,6),Some((0x49,b'M')));assert_eq!(p.cell(6,6),Some((0x49,b'.')));
        let p=plans().iter().find(|p|p.map=="MnR11SplitRockLighthouse").unwrap();assert_eq!(p.cell(3,4),Some((0x4e,b'M')));assert_eq!(p.cell(2,4),Some((0x4e,b'.')));
    }
    #[test]
    fn splitrock_six_historic_fixtures_keep_actual_log_and_bed_stove_footprints() {
        let id=plans().iter().position(|p|p.map=="MnR11SplitRockLighthouseQuarters").unwrap();let p=&plans()[id];
        assert_eq!(HISTORIC_KEEPER.len(),6);assert_eq!(HISTORIC_KEEPER[4],(HistoricKeeper::TramLog,b'D',[4,8,2,2]));
        let grid=GridGeometry{width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        for &(kind,role,[x,z,w,h]) in HISTORIC_KEEPER {
            assert!(historic_keeper_source(p,role,[x,z,w,h]));let mut mesh=TerrainMeshData::default();let mut k=Kit{mesh:&mut mesh,grid:&grid,plot:Plot{column:0,row:0,x,z,role,plan:id},p:finish(&p.style),origin:[0.,0.],scale:[1.,1.,1.]};historic_keeper_fixture(&mut k,kind);
            assert!(mesh.solid.positions.iter().all(|p|p.iter().all(|v|v.is_finite())&&(0.0..=16.).contains(&p[0])&&(0.0..=16.).contains(&p[2])&&(0.0..=19.).contains(&p[1])));
            assert!(mesh.authored_cells.is_empty()&&mesh.footing_heights.is_empty());
        }
        assert!(!historic_keeper_source(p,b'C',[2,8,2,2])); // actual floor source must not become crate geometry
    }
    #[test]
    fn offset_marais_bed_and_harbor_log_own_only_exact_existing_keeper_fixtures() {
        let id=plans().iter().position(|p|p.map=="MnGrandMaraisLighthouseQuarters").unwrap();let p=&plans()[id];
        assert_eq!(KEEPER.iter().map(|(_,_,[_,_,w,h])|w*h).sum::<usize>(),22);
        assert_eq!(KEEPER[0],(Keeper::Bed,b'B',[3,4,2,2]));assert_eq!(KEEPER[5],(Keeper::HarborLog,b'D',[10,8,2,2]));
        let grid=GridGeometry{width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        for &(kind,role,[x,z,w,h]) in KEEPER {
            assert!(keeper_source(p,role,[x,z,w,h]));
            let mut mesh=TerrainMeshData::default();let mut k=Kit{mesh:&mut mesh,grid:&grid,plot:Plot{column:0,row:0,x,z,role,plan:id},p:finish(&p.style),origin:[0.,0.],scale:[1.,1.,1.]};keeper_fixture(&mut k,kind);
            assert!(mesh.solid.positions.iter().all(|p|p.iter().all(|v|v.is_finite())&&(0.0..=16.).contains(&p[0])&&(0.0..=16.).contains(&p[2])&&(0.0..=14.).contains(&p[1])));
            assert!(mesh.authored_cells.is_empty()&&mesh.footing_heights.is_empty());
        }
        assert!(!keeper_source(p,b'B',[2,4,2,2]));assert!(!keeper_source(p,b'B',[4,4,2,2]));
    }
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
