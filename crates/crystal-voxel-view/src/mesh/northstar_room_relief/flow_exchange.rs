use super::*;
const STEEL:Paint=[0.36,0.52,0.55];const CASE:Paint=[0.16,0.34,0.38];
const DARK:Paint=[0.055,0.12,0.15];const WHITE:Paint=[0.78,0.85,0.79];
const GREEN:Paint=[0.17,0.55,0.40];const MINT:Paint=[0.47,0.88,0.69];
const CYAN:Paint=[0.31,0.74,0.84];const GOLD:Paint=[0.79,0.59,0.22];
const SLOTS:[(u8,[usize;4]);6]=[(b'D',[2,2,6,2]),(b'D',[10,2,6,2]),(b'B',[2,6,4,2]),(b'D',[12,6,4,2]),(b'M',[4,10,2,2]),(b'D',[14,10,2,2])];
fn source(p:&Plan)->bool {
    p.map=="MnMinneapolisFlowExchange"&&p.bank=="house"&&(p.width,p.height)==(18,14)&&
    SLOTS.iter().all(|&(role,[x,z,w,h])|(z..z+h).all(|j|(x..x+w).all(|i|p.cell(i,j)==Some((0x0a,role)))))
}
fn owns(p:&Plan,x:usize,z:usize)->bool{source(p)&&SLOTS.iter().any(|&(_,[a,b,w,h])|(a..a+w).contains(&x)&&(b..b+h).contains(&z))}
pub(super) fn fixture(k:&mut Kit<'_>,p:&Plan)->bool{
    if !owns(p,k.plot.x,k.plot.z){return false;}
    k.block([0.,16.,0.,0.13,0.,16.],[0.42,0.54,0.55]);
    true
}
fn bench(k:&mut Kit<'_>,h:f32){
    k.block([0.25,15.75,0.05,1.0,0.55,15.45],DARK);
    k.block([0.55,15.45,1.0,h-0.7,0.95,15.05],CASE);
    k.block([0.35,15.65,h-0.7,h,0.72,15.28],STEEL);
    for i in 0..4{
        let x=0.7+i as f32*3.8;
        k.block([x,x+3.45,1.45,h-1.1,15.05,15.23],DARK);
        k.block([x+0.2,x+3.25,1.66,h-1.29,15.23,15.42],STEEL);
        k.block([x+1.12,x+2.19,h-2.1,h-1.79,15.42,15.55],WHITE);
    }
}
fn long_tube(k:&mut Kit<'_>,a:f32,b:f32,z:f32,y:f32,r:f32,c:Paint){
    for i in 0..20{
        let u=std::f32::consts::TAU*i as f32/20.;let v=std::f32::consts::TAU*(i+1)as f32/20.;
        let at=|x:f32,a:f32|[x,y+r*a.cos(),z+r*0.5*a.sin()];
        k.face([at(a,u),at(a,v),at(b,v),at(b,u)],c);
    }
}
fn loop_end(k:&mut Kit<'_>,cx:f32,cz:f32,side:f32,y:f32) {
    for j in 0..20 {
        let angle=std::f32::consts::PI*j as f32/20.;let next=std::f32::consts::PI*(j+1)as f32/20.;
        for q in 0..12{
            let a=std::f32::consts::TAU*q as f32/12.;let b=std::f32::consts::TAU*(q+1)as f32/12.;
            let at=|theta:f32,r:f32|[cx+side*(0.68+0.15*r.sin())*theta.sin(),y+0.9*r.cos(),cz+(2.04+0.45*r.sin())*theta.cos()];
            let mut v=[at(angle,a),at(next,a),at(next,b),at(angle,b)];
            if side>0.{v.swap(1,3);}
            k.face(v,GREEN);
        }
    }
}
fn flow_loop(k:&mut Kit<'_>){
    // Actual model tubing story bench: connected return loop and three
    // sensor stations, not a waveform/medical bed repeated.
    bench(k,6.5);
    k.block([0.85,15.15,6.5,6.88,1.4,14.6],DARK);
    for z in [4.5,8.58] {
        long_tube(k,1.8,14.2,z,8.45,0.9,GREEN);
        for (a,b) in [(1.7,2.2),(7.7,8.3),(13.8,14.3)]{
            long_tube(k,a,b,z,8.45,1.12,STEEL);
        }
    }
    loop_end(k,1.8,6.54,-1.,8.45);
    loop_end(k,14.2,6.54,1.,8.45);
    for x in [1.95,8.,14.05]{
        k.block([x-0.35,x+0.35,6.88,8.10,3.1,10.0],STEEL);
        k.block([x-0.52,x+0.52,8.1,10.15,5.05,8.07],CASE);
        k.block([x-0.40,x+0.40,8.15,10.0,8.07,8.35],WHITE);
        k.block([x-0.25,x+0.25,8.70,9.55,8.35,8.48],GREEN);
        k.block([x-0.11,x+0.11,8.90,9.42,8.48,8.57],MINT);
    }
}
fn monitor(k:&mut Kit<'_>,x:f32,w:f32,base:f32,mode:u8){
    k.block([x,x+w,base,base+0.5,2.0,13.8],DARK);
    k.block([x+0.15,x+w-0.15,base+0.5,base+8.55,3.4,12.25],CASE);
    k.block([x+0.25,x+w-0.25,base+1.4,base+8.2,12.25,12.55],STEEL);
    k.block([x+0.38,x+w-0.38,base+2.0,base+7.95,12.55,12.70],DARK);
    let c=if mode%2==0{MINT}else{CYAN};
    let a=x+0.57;let b=x+w-0.57;let center=base+5.0;
    let path=[[a,center],[a+(b-a)*0.22,center+1.05],[a+(b-a)*0.43,center-0.95],[a+(b-a)*0.60,center+1.5],[a+(b-a)*0.77,center-0.45],[b,center]];
    for p in path.windows(2){
        k.face([[p[0][0],p[0][1]-0.12,12.72],[p[1][0],p[1][1]-0.12,12.72],[p[1][0],p[1][1]+0.12,12.72],[p[0][0],p[0][1]+0.12,12.72]],c);
    }
    for j in 0..3 {let xx=x+0.37+(w-0.74)*j as f32/3.;k.block([xx,xx+(w-0.74)*0.23,base+0.83,base+1.12,12.56,13.05],WHITE);}
}
fn calibration(k:&mut Kit<'_>){
    bench(k,5.9);
    for i in 0..4 {monitor(k,0.65+3.75*i as f32,3.45,5.9,i);}
}
fn dial(k:&mut Kit<'_>,x:f32,y:f32,z:f32,r:f32){
    let pt=|i:usize,a:f32,z:f32|{let v=std::f32::consts::TAU*i as f32/24.;[x+r*a*v.cos(),y+4.*r*a*v.sin(),z]};
    for i in 0..24 {
        k.face([pt(i,1.,z),pt(i+1,1.,z),pt(i+1,0.80,z),pt(i,0.80,z)],STEEL);
        k.face([pt(i,0.80,z+0.05),pt(i+1,0.80,z+0.05),[x,y,z+0.05],[x,y,z+0.05]],WHITE);
    }
    for i in 0..8{let a=std::f32::consts::TAU*i as f32/8.;let xx=x+0.58*r*a.cos();let yy=y+2.32*r*a.sin();k.block([xx-0.05,xx+0.05,yy-0.14,yy+0.14,z+0.06,z+0.15],DARK);}
    k.block([x-0.045,x+0.045,y,y+1.7,z+0.08,z+0.18],DARK);
    k.block([x-0.25,x+0.25,y-0.15,y+0.15,z+0.09,z+0.19],DARK);
}
fn pressure(k:&mut Kit<'_>){
    bench(k,6.3);
    k.block([0.8,15.2,6.3,7.45,1.8,14.1],GREEN);
    for x in [3.0,8.0,13.0]{
        k.block([x-0.42,x+0.42,7.45,9.1,7.1,10.15],STEEL);
        k.block([x-1.27,x+1.27,9.1,17.3,5.85,10.1],DARK);
        dial(k,x,13.2,10.15,1.08);
    }
    for x in [1.35,14.15]{k.block([x-0.3,x+0.3,7.45,8.25,12.25,13.1],GOLD);}
}
fn calibration_bay(k:&mut Kit<'_>){bench(k,5.8);for i in 0..4 {monitor(k,0.65+3.75*i as f32,3.45,5.8,i+1);}}
fn coils(k:&mut Kit<'_>){
    bench(k,3.7);
    // Native double coiled tubing in the front-left storage fixture.
    for x in [4.6,11.4] {
        k.ring([x,8.],&[(2.2,3.7,DARK),(3.1,4.05,STEEL),(3.1,6.35,STEEL),(2.7,6.65,WHITE),(1.65,6.65,STEEL),(1.65,4.35,DARK)]);
        for y in [4.5,5.25,6.0]{k.ring([x,8.],&[(3.12,y,CYAN),(3.23,y+0.12,CYAN),(3.12,y+0.24,STEEL)]);}
    }
}
fn pack(k:&mut Kit<'_>){
    bench(k,5.35);
    // Actual two amber sealed device packages in the right lower bay.
    for x in [1.1,8.3]{
        k.block([x,x+6.3,5.35,8.15,3.05,12.95],GOLD);
        k.block([x+0.3,x+6.0,8.15,8.43,3.4,12.6],WHITE);
        k.block([x+1.1,x+5.2,8.43,8.62,4.8,11.2],CASE);
        k.block([x+1.55,x+4.75,8.62,8.80,5.2,10.8],WHITE);
        for i in 0..4{let xx=x+1.75+i as f32*0.7;k.block([xx,xx+0.18,8.8,8.88,6.1,9.7],DARK);}
    }
}
pub(super) fn append(mesh:&mut TerrainMeshData,g:&GridGeometry,plots:&[Plot]){
    let Some(p)=plots.first().map(|p|&plans()[p.plan])else{return;};
    if !source(p){return;}
    for (i,&(role,r)) in SLOTS.iter().enumerate(){
        let Some(group)=link::group(mesh,g,plots,role,r)else{continue;};
        let mut k=link::model(mesh,g,&group,finish(&p.style));
        let start=k.mesh.solid.positions.len();
        match i{0=>flow_loop(&mut k),1=>calibration(&mut k),2=>pressure(&mut k),3=>calibration_bay(&mut k),4=>coils(&mut k),_=>pack(&mut k)}
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        let end=k.mesh.solid.positions.len();k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn exact_flow_exchange_fixtures_stay_off_walkway_and_actor_slots(){
        let p=plans().iter().find(|p|p.map=="MnMinneapolisFlowExchange").unwrap();
        assert!(source(p));
        assert_eq!((0..p.height).flat_map(|z|(0..p.width).map(move|x|(x,z))).filter(|&(x,z)|owns(p,x,z)).count(),48);
        assert!(!owns(p,9,4)&&!owns(p,10,9));
    }
}
