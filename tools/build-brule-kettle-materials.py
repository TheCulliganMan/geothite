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
    # One periodic irregular lattice, not painted repetitive dirt.
    # Use the true signed distance to the nearest shared fracture boundary.
    count=5; xx=(u+.027*sin(TAU*(v*2+u)))*count; yy=(v+.024*sin(TAU*(u*3-v)))*count
    ix=floor(xx);iy=floor(yy);nearest=(1e10,0,0);second=1e10
    for dy in (-1,0,1):
        for dx in (-1,0,1):
            cx=ix+dx;cy=iy+dy; px=cx+.19+.62*h(cx%count,cy%count,101);py=cy+.20+.60*h(cx%count,cy%count,139)
            d=(xx-px)**2+(yy-py)**2
            if d<nearest[0]:second=nearest[0];nearest=(d,cx%count,cy%count)
            elif d<second:second=d
    dist=(sqrt(second)-sqrt(nearest[0]))*.65
    dist=max(0., dist+.025*(grid(u,v,47,47,281)-.5))
    micro=grid(u,v,72,72,271);grain=h(x,y,197);vein=grid(u,v,13,13,270)
    seam=1-ease(dist/.085);rim=(1-ease(abs(dist-.06)/.045))*(1-seam)
    slab=.79+.12*h(nearest[1],nearest[2],209)+.10*(vein-.5)+.105*(micro-.5)+.05*(grain-.5)
    moss=seam*ease((grid(u,v,11,11,211)-.47)*3.8)
    pebble=seam*ease((micro-.66)*3.)
    val=slab-.30*seam+.11*rim+.12*pebble
    color=tint(val,(.98+.015*vein-.15*moss,1.0+.035*moss,.99-.21*moss))
    height=.55+.035*(micro-.5)+.014*(grain-.5)-.17*seam+.04*rim+.06*pebble
    return color,height,.78+.13*seam-.08*rim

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
    p=argparse.ArgumentParser();p.add_argument('output',type=Path);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=True)
    for key,fn in [('brule-basalt',cliff),('brule-shelf',shelf),('brule-falls',falling)]:emit(a.output,key,fn)
