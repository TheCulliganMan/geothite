"""CPU evaluation of the formal-pool shader's optical core, not a game screenshot.
Uses original source UV coordinates, exact native contours, a fixed hypothetical
view/sun and phase. The real engine is still authoritative for final lighting."""
from pathlib import Path
import math, re, sys
import numpy as np
from PIL import Image, ImageDraw
OUT=Path(sys.argv[1]);OUT.mkdir(exist_ok=True,parents=True)
shader=Path('crates/crystal-voxel-view/src/voxel_surface.wesl').read_text()
def contour(label):
 t=shader.split('const '+label+':')[1].split('= array')[1].split(');')[0]
 return np.array([[float(a),float(b)] for a,b in re.findall(r'vec2<f32>\(([-.\d]+),([-.\d]+)\)',t)])
north=contour('FORMAL_NORTH_BOUNDARY');south=contour('FORMAL_SOUTH_BOUNDARY')
assert len(north)==24 and len(south)==12
def smooth(a,b,x):
 t=np.clip((x-a)/(b-a),0,1);return t*t*(3-2*t)
def fract(x):return x-np.floor(x)
def hash3(x,y,z):return fract(np.sin(x*127.1+y*311.7+z*74.7)*43758.5453)
def field(x,y,z):
 X,Y,Z=np.floor(x),np.floor(y),np.floor(z);u,v,w=fract(x),fract(y),fract(z)
 u,v,w=[t*t*(3-2*t) for t in (u,v,w)]
 def mix(a,b,t):return a+(b-a)*t
 a=mix(hash3(X,Y,Z),hash3(X+1,Y,Z),u);b=mix(hash3(X,Y+1,Z),hash3(X+1,Y+1,Z),u)
 c=mix(hash3(X,Y,Z+1),hash3(X+1,Y,Z+1),u);d=mix(hash3(X,Y+1,Z+1),hash3(X+1,Y+1,Z+1),u)
 return mix(mix(a,b,v),mix(c,d,v),w)
def noise_grad(x,y,seed):
 X,Y=np.floor(x),np.floor(y);u,v=fract(x),fract(y)
 fu,fv=[t*t*t*(t*(t*6-15)+10) for t in (u,v)]
 du,dv=[30*t*t*(t-1)*(t-1) for t in (u,v)]
 a,b,c,d=[hash3(X+i,Y+j,seed) for i,j in ((0,0),(1,0),(0,1),(1,1))]
 lo=a+(b-a)*fu;hi=c+(d-c)*fu
 return lo+(hi-lo)*fv,((b-a)+(d-c-b+a)*fv)*du,(hi-lo)*dv
def wave(x,z,d,f,phase,seed):
 qx=(x*d[0]+z*d[1])*f;qy=(-x*d[1]+z*d[0])*f
 a,ax,ay=noise_grad(qx*.38,qy*.38,seed)
 b,bx,by=noise_grad(qx*.38+2.51,qy*.38+1.63,seed+19.19)
 t=qx*.81+phase;S,C=np.sin(t),np.cos(t)
 h=(a-.5)*S+(b-.5)*C
 gx=(ax*S+bx*C)*.38+((a-.5)*C-(b-.5)*S)*.81;gy=(ay*S+by*C)*.38
 return 1.38*h,1.38*(d[0]*gx-d[1]*gy),1.38*(d[1]*gx+d[0]*gy)
def distance(x,z,poly):
 closest=np.full_like(x,1e5);inside=np.zeros(x.shape,bool)
 for a,b in zip(poly,np.roll(poly,-1,axis=0)):
  vx,vz=b-a;dx,dz=x-a[0],z-a[1]
  along=np.clip((dx*vx+dz*vz)/(vx*vx+vz*vz),0,1)
  closest=np.minimum(closest,(dx-along*vx)**2+(dz-along*vz)**2)
  if vz!=0:inside^=((a[1]>z)!=(b[1]>z))&(x<(a[0]+vx*(z-a[1])/vz))
 return np.sqrt(closest),inside
def vec(a):return np.asarray(a)
def normalized(v):return v/np.maximum(np.linalg.norm(v,axis=-1,keepdims=True),1e-8)
def view_render(x,z,new,phase):
 # Old north contour was a glyph-only shape. New north contour includes
 # actual wet wings and real indent piers; south seed uses actual source.
 dn,ni=distance(x,z,north);ds,si=distance(x,z,south)
 u=(x-58)/9;center=48.3+.40*u+.14*np.sin(np.pi*u);width=6.9+.65*u
 exp=1.6+.72*np.clip((u+.55)/1.1,0,1)
 v=np.abs((z-center)/width);curve=1-np.sqrt(u*u+v**exp)
 si&=curve>0;ds=np.minimum(ds,np.maximum(0,curve)*6.7)
 mask=ni|si;dist=np.where(ni,dn,ds)
 f0,f1=(1.75,2.65) if new else (1.4,2.1)
 a,ax,az=wave(x,z,(.940,.342),f0,-phase*2,47.1)
 b,bx,bz=wave(x,z,(-.447,.894),f1,phase*3,83.9)
 factor=(.15 if new else .12)*smooth(.02 if new else .05,.95 if new else 1.2,dist)
 N=normalized(np.stack((-(ax+(.67 if new else .8)*bx)*factor,np.ones(x.shape),-(az+(.67 if new else .8)*bz)*factor),axis=-1))
 V=normalized(vec([0,.70,.714]));dot=np.clip(np.sum(N*V,axis=-1),0,1)
 fresnel=.025+.975*(1-dot)**5
 depth=(.12+1.16*smooth(0,3.9,dist)) if new else (.26+.70*smooth(0,3,dist))
 refr=-V*.75+N*(.75*dot-np.sqrt(1-.75*.75*(1-dot*dot)))[...,None]
 opt=depth/np.maximum(np.abs(refr[...,1]),.56) if new else depth
 shift=np.minimum(opt,1.9) if new else depth/np.maximum(np.abs(refr[...,1]),.5)
 xx,zz=x+refr[...,0]*shift,z+refr[...,2]*shift
 stone=field(xx*(.70 if new else .78),zz*(.70 if new else .78),17.3);grain=field(xx*4.1,zz*4.1,8.7)
 lo,hi,body,atten=([.20,.30,.28],[.39,.42,.31],[.017,.100,.168],[2.60,1.15,.70]) if new else ([.21,.27,.23],[.34,.38,.30],[.023,.105,.132],[2.15,.80,.54])
 substrate=(vec(lo)+(vec(hi)-vec(lo))*stone[...,None])*(.96+grain[...,None]*.08)
 pigment=vec(body)+(substrate-vec(body))*np.exp(-opt[...,None]*vec(atten))
 if new:pigment*=.99+.047*a[...,None]
 # Fixed illustrative exposure. Use same sun/view for both models.
 refl=-V+2*dot[...,None]*N
 if new:
  h=smooth(0,.85,refl[...,1]);cloud=field(refl[...,0]*1.7,refl[...,1]*2.2,refl[...,2]*1.7)
  sky=vec([.42,.64,.78])+(vec([.16,.38,.68])-vec([.42,.64,.78]))*h[...,None]
  sky+=(vec([.80,.88,.94])-sky)*(smooth(.37,.76,cloud)*.22)[...,None]
  horizon=1-smooth(.10,.63,refl[...,1]);sky+=(vec([.145,.24,.19])-sky)*(horizon*.34)[...,None]
  glint=smooth(.14,.62,a*.68+b*.45)*smooth(.02,.95,dist)
  sky_weight=np.clip((.125+fresnel*.93+glint*.14)*.67,0,.35)
  sun_scale=(.17+fresnel*.48+glint*.075)*.67;power=52
 else:
  sky=vec([.15,.30,.36])+(vec([.46,.64,.68])-vec([.15,.30,.36]))*np.clip(N[...,1]*.5+.5,0,1)[...,None]
  sky_weight=np.clip((fresnel*.65+.38*.045)*.42,0,.35)
  sun_scale=(.035+fresnel*.16)*.42;power=96
 sun=normalized(vec([.2,.85,-.48]));half=normalized(V+sun)
 direct=np.maximum(np.sum(N*half,axis=-1),0)**power
 result=pigment*(1-sky_weight[...,None])+sky*sky_weight[...,None]+(direct*sun_scale)[...,None]*vec([1.,.94,.82])
 result=np.clip(result,0,1);result=np.where(result<=.0031308,12.92*result,1.055*result**(1/2.4)-.055)
 dry=np.broadcast_to(vec([.63,.60,.51]),result.shape)
 return np.uint8(np.where(mask[...,None],result,dry)*255)
X,Z=np.meshgrid(np.linspace(47.5,68.5,420),np.linspace(11.5,56.5,900))
old=view_render(X,Z,False,.60);new=view_render(X,Z,True,.60);next_phase=view_render(X,Z,True,1.02)
sheet=Image.new('RGB',(1290,930),'#182330');d=ImageDraw.Draw(sheet)
for i,(arr,label) in enumerate([(old,'Old optical core'),(new,'Refined park-only optical core'),(next_phase,'Refined, later phase')]):
 d.text((i*430+5,5),label,fill='white');sheet.paste(Image.fromarray(arr),(i*430+4,24))
sheet.save(OUT/'formal-park-optical-cpu.png')
