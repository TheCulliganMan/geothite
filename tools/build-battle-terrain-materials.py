"""Original tileable battle terrain material atlas, generated from authored
procedural grain, stone, wind and frost fields. Uses only NumPy and Pillow.
The renderer uses every albedo, normal and roughness map below, with no
external asset downloads or source game graphics.
python tools/build-battle-terrain-materials.py assets/terrain/battle
"""
from pathlib import Path
import sys, numpy as np
from PIL import Image,ImageDraw,ImageFilter
N=512
OUT=Path(sys.argv[1]);OUT.mkdir(parents=True,exist_ok=True)

def noise(cells,seed):
    r=np.random.default_rng(seed).random((cells,cells),dtype=np.float32)
    t=np.arange(N,dtype=np.float32)*cells/N
    i=t.astype(int);f=t-i;f=f*f*(3-2*f)
    a=r[i[:,None],i[None,:]];b=r[i[:,None],(i[None,:]+1)%cells]
    c=r[(i[:,None]+1)%cells,i[None,:]];d=r[(i[:,None]+1)%cells,(i[None,:]+1)%cells]
    return (a*(1-f[None,:])+b*f[None,:])*(1-f[:,None])+(c*(1-f[None,:])+d*f[None,:])*f[:,None]

def fractal(seed):
    return .40*noise(5,seed)+.26*noise(13,seed+1)+.18*noise(35,seed+2)+.09*noise(91,seed+3)+.07*noise(181,seed+4)

def ellipses(seed,count,maximum=6.4):
    # Seamless scattered grains with an actual sloping rim and broad
    # top plane. A periodic image displacement map is used for the normals.
    r=np.random.default_rng(seed);pixels=np.zeros((N,N),np.float32)
    for _ in range(count):
        x,y=r.integers(0,N,2);a=r.uniform(1.4,maximum);b=r.uniform(1.3,a);angle=r.uniform(0,np.pi)
        size=int(np.ceil(max(a,b)))+1;yy,xx=np.mgrid[-size:size+1,-size:size+1]
        u=(xx*np.cos(angle)+yy*np.sin(angle))/a;v=(-xx*np.sin(angle)+yy*np.cos(angle))/b
        z=np.maximum(0,1-u*u-v*v)**1.15
        rows=(y+yy)%N;cols=(x+xx)%N
        pixels[rows,cols]=np.maximum(pixels[rows,cols],z*r.uniform(.45,1))
    return pixels

def streaks(seed,count,maxlen):
    r=np.random.default_rng(seed)
    image=Image.new('L',(N,N),0);d=ImageDraw.Draw(image)
    for _ in range(count):
        x,y=r.uniform(0,N,2);length=r.uniform(maxlen*.22,maxlen);theta=r.uniform(-.2,.2)+.75
        points=[(x,y),(x+np.cos(theta)*length*.56,y+np.sin(theta)*length*.56),
                     (x+np.cos(theta+.08)*length,y+np.sin(theta+.08)*length)]
        ink=int(r.uniform(62,190))
        for dx in [-N,0,N]:
            for dy in [-N,0,N]:
                d.line([(p[0]+dx,p[1]+dy)for p in points],fill=ink,width=int(r.integers(1,3)))
    return np.array(image.filter(ImageFilter.GaussianBlur(.45)),dtype=np.float32)/255

def fracture(cells,seed):
    # Periodic irregular mineral/ice boundaries. Distance to the two nearest
    # points of a jittered lattice yields an actual connected crack network.
    r=np.random.default_rng(seed);yy,xx=np.mgrid[0:N,0:N].astype(np.float32)/N*cells
    nearest=np.full((N,N),1e6,np.float32);second=nearest.copy()
    for y in range(cells):
        for x in range(cells):
            sx=x+r.uniform(.17,.83);sy=y+r.uniform(.17,.83)
            dx=np.abs(xx-sx);dy=np.abs(yy-sy);dx=np.minimum(dx,cells-dx);dy=np.minimum(dy,cells-dy)
            d=dx*dx+dy*dy
            second=np.minimum(second,np.maximum(nearest,d));nearest=np.minimum(nearest,d)
    return np.exp(-((second-nearest)*14.)**2)

def leaves(seed,count):
    r=np.random.default_rng(seed);texture=Image.new("L",(N,N));d=ImageDraw.Draw(texture)
    for _ in range(count):
        x,y=r.uniform(0,N,2);length=r.uniform(5,18);w=length*r.uniform(.22,.45);theta=r.uniform(0,2*np.pi)
        axis=np.array([np.cos(theta),np.sin(theta)]);side=np.array([-axis[1],axis[0]])
        a=np.array([x,y]);points=[a-axis*length*.55,a-axis*length*.2+side*w,a+axis*length*.28+side*w*.75,a+axis*length*.54,a+axis*length*.19-side*w*.75,a-axis*length*.22-side*w]
        for dx in (-N,0,N):
            for dy in (-N,0,N):
                poly=[(p[0]+dx,p[1]+dy)for p in points]
                d.polygon(poly,fill=int(r.uniform(85,188)))
                d.line([poly[0],poly[3]],fill=218,width=1)
    return np.asarray(texture.filter(ImageFilter.GaussianBlur(.25)),dtype=np.float32)/255.
def save(kind,albedo,height,roughness):
    # Values here are neutral relative reflectance in linear light. Store
    # sRGB correctly so multiplying native vertex pigment remains physical.
    albedo=np.clip(albedo,.15,1.)
    srgb=np.where(albedo<=.0031308,12.92*albedo,1.055*np.power(albedo,1/2.4)-.055)
    Image.fromarray((srgb*255+.5).astype(np.uint8),'RGB').save(OUT/(kind+'-albedo.png'),optimize=True)
    gx=(np.roll(height,-1,axis=1)-np.roll(height,1,axis=1))*1.9
    gy=(np.roll(height,-1,axis=0)-np.roll(height,1,axis=0))*1.9
    v=np.stack([-gx,-gy,np.ones_like(gx)],axis=2);v/=np.linalg.norm(v,axis=2,keepdims=True)
    Image.fromarray(((v*.5+.5)*255+.5).astype(np.uint8),'RGB').save(OUT/(kind+'-normal.png'),optimize=True)
    rough=np.clip(roughness,0,1);r=np.stack([np.ones_like(rough),rough,np.zeros_like(rough)],axis=2)
    Image.fromarray((r*255+.5).astype(np.uint8),'RGB').save(OUT/(kind+'-roughness.png'),optimize=True)
def rgb(v,coeff):
    return v[:,:,None]*np.asarray(coeff,dtype=np.float32)[None,None,:]
# Frost crystals over cloudy clear ice and packed snow: pale wind-scoured
# ribbons, fine granular snow and a limited number of crystalline scratches.
f=fractal(71);small=noise(111,75);cloud=fractal(89);scr=streaks(91,40,33);grain=ellipses(93,1200,4.8);fault=fracture(5,913)
powder=np.clip((cloud-.43)*5.5,0,1)
v=.38+.28*f+.30*powder+.13*grain+.10*scr-.11*fault*(1-powder)-.055*small
ice_rgb=rgb(v,(.84,.96,1.06))
save('ice',ice_rgb,.17*f+.17*small+.24*grain+.06*scr-.12*fault,.29+.64*powder)
# Forest duff and grassy earth: distinct organic mottles and mineral grains.
f=fractal(101);soil=fractal(104);grain=ellipses(109,2200,7.8);litter=leaves(113,150)
v=.38+.35*f+.17*grain+.17*litter
green=np.clip((soil-.35)*2.5,0,1)
v3=rgb(v,(.98,.96,.87));v3[:,:,1]*=.80+.24*green;v3[:,:,0]*=1.04-.17*green;v3[:,:,0]+=litter*.10
save('woodland',v3,.21*f+.24*grain+.12*litter,.81+.17*soil)
# Wet sand and fine basalt shingle. Individual pebbles are rounded rather
# than square tile noise and alternate under the actual sandy beach geometry.
f=fractal(127);g=ellipses(129,1800,9.7);small=noise(164,131)
rim=np.maximum(0,np.roll(g,-1,axis=0)-g)
v=.37+.24*f+.40*g-.25*rim-.055*small
save('shore',rgb(v,(1.04,1.0,.89)),.14*f+.35*g+.085*small,.68+.27*f)
# Silver-grey cave minerals, granular layered slate fissures.
f=fractal(149);grain=ellipses(151,900,8.);vein=streaks(153,110,48);fault=fracture(7,154)
v=.35+.36*f+.27*grain-.15*vein-.19*fault
save('slate',rgb(v,(.94,.98,1.04)),.29*f+.22*grain-.13*vein-.18*fault,.74+.22*f)
print("Authored",len(list(OUT.glob('*.png'))),"seamless PBR material maps")
