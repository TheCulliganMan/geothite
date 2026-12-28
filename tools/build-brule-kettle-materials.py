"""Original Northstar Brule stage materials, no source image or network.

Basalt is fissured bedrock, the walkable shelf is separately weathered slab
and gravel, and falling water has long advected threads, not cloudy rock.
The generated 512px albedo files are sRGB relative reflectance; tangent
normal and metallic-roughness channels are linear. All fields tile exactly.
"""
from pathlib import Path
from math import sin, cos, pi, sqrt, floor, exp
import argparse, struct, zlib
N=512; TAU=2*pi

def clamp(v,a=0.,b=1.):return max(a,min(b,v))
def ease(v):v=clamp(v);return v*v*(3.-2.*v)
def h(x,y,s):
    v=((x*374761393+y*668265263+s*1442695041)&0xffffffff);v=((v^(v>>13))*1274126177)&0xffffffff
    return ((v^(v>>16))&0xffffff)/16777215.
def grid(u,v,nx,ny,s):
    x=u*nx;y=v*ny;ix=floor(x);iy=floor(y);a=ease(x-ix);b=ease(y-iy)
    A=h(ix%nx,iy%ny,s);B=h((ix+1)%nx,iy%ny,s);C=h(ix%nx,(iy+1)%ny,s);D=h((ix+1)%nx,(iy+1)%ny,s)
    return (A*(1-a)+B*a)*(1-b)+(C*(1-a)+D*a)*b

def tint(v,coeff):return tuple(clamp(v*c,.12,1.) for c in coeff)
def shelf(u,v,x,y):
    # Exposed river-worn basalt: three staggered, anisotropic boundaries,
    # interrupted by continuing faces. Not a closed polygon/cobblestone
    # lattice. Long basalt fracture bands bend and fork around mineral seams.
    coarse=grid(u,v,3,3,220); weather=grid(u,v,8,5,221)
    flecks=grid(u,v,89,67,271); medium=grid(u,v,23,19,270)
    grain=h(x,y,197)
    # Fracture directions are periodic and nonparallel; the patch mask breaks
    # many entirely so the visible rock faces cannot resemble laid pavers.
    A=2*u+3*v+.26*(grid(u,v,7,8,201)-.5)+.12*sin(TAU*(u-v))+.105*(grid(u,v,29,25,225)-.5)
    B=4*u-v+.32*(grid(u,v,9,6,202)-.5)+.10*sin(TAU*(2*v+u))+.085*(grid(u,v,27,31,226)-.5)
    da=abs(A-round(A));db=abs(B-round(B))
    gap_a=ease((grid(u,v,5,6,203)-.30)*3.3)
    gap_b=ease((grid(u,v,6,4,204)-.54)*4.)
    crack_a=(1-ease(da/.031))*gap_a
    crack_b=(1-ease(db/.021))*gap_b*.74
    crack=max(crack_a,crack_b)
    # Thin offshoots and chips follow the parent fissures; sparse rough
    # mineral grain is fine-scale, not cloudy displacement.
    fork=(1-ease(abs(B-round(B)-.055)/.017))*gap_b*ease((medium-.47)*4.)*.55
    crack=max(crack,fork)
    lip=(1-ease(abs(da-.043)/.038))*gap_a*(1-crack)*.52
    # Mineral layers extend across cracks and change gradually over broad
    # worn faces, rather than assigning a random uniform color to every cell.
    flow=grid((u+v)%1,v,5,20,251)
    mineral=ease((flow-.62)*3.5)*ease((weather-.28)*2.1)
    wet=ease((grid(u,v,9,7,244)-.47)*2.6)*(.30+.70*coarse)
    moss=ease((grid(u,v,14,11,241)-.62)*4.)*(.17+.83*crack)*(.50+.50*weather)
    # Fine mottled rock granularity, subtle cool-gray/iron minerals, no thick
    # green grout and no golden or pale paving pigment.
    face=.36+.14*(coarse-.5)+.09*(weather-.5)+.072*(medium-.5)+.070*(flecks-.5)+.045*(grain-.5)
    val=face-.115*crack-.060*wet+.070*mineral+.045*lip+.034*ease((flecks-.68)*6.)
    color=tint(val,(.94+.10*mineral-.14*moss,1.0+.055*moss,1.055-.11*mineral-.19*moss))
    height=.53+.052*(weather-.5)+.026*(medium-.5)+.019*(flecks-.5)+.010*(grain-.5)-.067*crack+.025*lip
    return color,height,clamp(.77+.07*weather-.20*wet+.07*crack)

def cliff(u,v,x,y):
    # Stacked volcanic flow horizons have chipped irregular vertical joints,
    # actual shadowed fissures and cool fractured faces, not cloud noise.
    yfold=v*7+.58*(grid(u,v,9,7,310)-.5)+.22*(grid(u,v,21,14,312)-.5)
    band=floor(yfold); f=yfold-band
    edge=min(f,1-f); bed=1-ease(edge/.085); chipped=(1-ease(abs(edge-.06)/.05))*(1-bed)
    xfract=u*7+.70*(grid(u,v,11,9,357)-.5)+.30*(grid(u,v,27,18,358)-.5)+.91*h(0,band%7,354)
    fx=xfract-floor(xfract); joint=1-ease(min(fx,1-fx)/.045)
    joint*=.42+.58*grid(u,v,7,12,322)
    seam=max(bed,joint)
    micro=grid(u,v,88,88,351);grain=h(x,y,273);fine=grid(u,v,38,14,317)
    mineral=chipped*ease((grid(u,v,18,7,311)-.44)*3.2)
    v0=.80+.12*h(band%7,floor(xfract)%7,372)+.11*(fine-.5)+.095*(micro-.5)+.048*(grain-.5)
    val=v0-.29*seam+.15*mineral
    color=tint(val,(.96+.04*mineral,.99-.02*mineral,1.02-.10*mineral))
    return color,.58-.17*seam+.064*chipped+.028*micro+.012*grain,.82+.105*seam-.08*mineral

def falling(u,v,x,y):
    # Advected vertical tubes of air/water. Long narrow bands remain coherent
    # down the image, with shorter white foam splinters inside those channels.
    drift=.004*sin(TAU*(v*3+u*2))+.003*sin(TAU*(v*7-u))
    lanes=grid((u+drift)%1,v,67,5,403)
    stream=sin(TAU*(u*43+.105*sin(TAU*(v*2+u*4))))*.5+.5
    fine=grid(u,v,121,19,427);jet=grid((u+drift)%1,v,101,11,439)
    crest=ease((stream-.62)*3.7)*(.08+.92*lanes)*(.28+.72*jet)
    aerated=ease((lanes-.42)*2.6);shard=ease((jet-.61)*4.5)*(.45+.55*crest)
    val=.56+.23*aerated+.17*crest+.11*shard+.075*(fine-.5)
    color=tint(val,(.87+.12*aerated+.05*crest,.98+.03*crest,1.04))
    return color,.51+.045*lanes+.036*crest+.013*fine,.25+.10*aerated+.08*shard

def png(path,rows):
    def chunk(k,d):return struct.pack('>I',len(d))+k+d+struct.pack('>I',zlib.crc32(k+d)&0xffffffff)
    raw=b''.join(b'\x00'+bytes(r) for r in rows)
    path.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',N,N,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b''))
def byte(v):return round(clamp(v)*255)
def srgb(v):return byte(12.92*v if v<=.0031308 else 1.055*v**(1/2.4)-.055)
def emit(out,name,fn):
    rows=[];rough=[];height=[]
    for y in range(N):
        c=[];r=[];H=[]
        for x in range(N):
            rgb,z,k=fn(x/N,y/N,x,y);c.extend(srgb(v) for v in rgb);H.append(z);r.extend((255,byte(k),0))
        rows.append(c);rough.append(r);height.append(H)
    normals=[]
    for y in range(N):
        row=[]
        for x in range(N):
            gx=(height[y][(x+1)%N]-height[y][(x-1)%N])*2.0;gy=(height[(y+1)%N][x]-height[(y-1)%N][x])*2.0
            q=sqrt(1+gx*gx+gy*gy);row.extend((byte(.5-.5*gx/q),byte(.5-.5*gy/q),byte(.5+.5/q)))
        normals.append(row)
    for channel,pixels in [('albedo',rows),('normal',normals),('roughness',rough)]:png(out/f'{name}-{channel}.png',pixels)
    print(name,'512px periodic RGB, original geometry-informed channels')
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('output',type=Path);p.add_argument('--only',choices=['brule-basalt','brule-shelf','brule-falls']);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=True)
    for key,fn in [('brule-basalt',cliff),('brule-shelf',shelf),('brule-falls',falling)]:
        if a.only is None or a.only==key:emit(a.output,key,fn)
