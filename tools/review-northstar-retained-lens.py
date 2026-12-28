"""Independent camera arithmetic for the actual 0b848ed7 R16 pair receipt.
The original wide shot and complete native motion envelope use the same
reciprocal anchors, scale, HUD and FOV. This is a source/frustum check, not a
claim that authentic map geometry, lighting or gameplay was rerendered."""
import math,itertools
A=[(4.,-.018357873,0.),(-4.,.018357992,0.)]; S=[.87503,.40386003]
neutral=[((-.35399494,0,-.49675414),(.35399494,1,.49675414)),((-.7440894,0,-.65858185),(.7440894,1,.65858185))]
motion=[((-.5599564,-.0001,-.789152),(.5472438,1.1486223,.7839401)),((-.882367,-.09011161,-.7901811),(.90302664,1.378119,1.155123))]
source=[((-1.9821323,-.0001,-1.9821323),(1.9821323,4.072381,1.9821323)),((-2.9527557,-.09011161,-2.9527557),(2.9527557,9.448819,2.9527557))]
sub=lambda a,b:tuple(x-y for x,y in zip(a,b));dot=lambda a,b:sum(x*y for x,y in zip(a,b));norm=lambda a:tuple(x/math.sqrt(dot(a,a))for x in a);cross=lambda a,b:(a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def points(bounds):
 for i,(lo,hi) in enumerate(bounds):
  for x,y,z in itertools.product(*zip(lo,hi)):
   q=(-z,y,x) if i==0 else(z,y,-x)
   yield tuple(A[i][k]+S[i]*q[k]for k in range(3))
T=math.tan(.29);aspect=1024/576; H=T*aspect*.80;U=T*(1-2*.235);D=T*(2*.745-1)
def review(yaw,pitch):
 yaw,pitch=map(math.radians,(yaw,pitch));back=(math.cos(yaw)*math.cos(pitch),math.sin(pitch),-math.sin(yaw)*math.cos(pitch));right=norm(cross((0,1,0),back));up=cross(back,right);basis=(right,up,back)
 local=lambda p:tuple(dot(p,b)for b in basis)
 def tight(bounds):
  ps=[local(p)for p in points(bounds)];zmax=max(p[2]for p in ps)
  def feasible(z):
   l=[max(p[0]-H*(z-p[2])for p in ps),max(p[1]-U*(z-p[2])for p in ps)];h=[min(p[0]+H*(z-p[2])for p in ps),min(p[1]+D*(z-p[2])for p in ps)];return [(a+b)/2 for a,b in zip(l,h)]if all(a<=b for a,b in zip(l,h))else None
  lo=zmax+.65;hi=lo+2
  while feasible(hi)is None:hi=zmax+(hi-zmax)*2
  for _ in range(20):
   mid=(lo+hi)*.5
   if feasible(mid)is None:lo=mid
   else:hi=mid
  z=hi+.15;x,y=feasible(z);return(x,y,z)
 def project(cam,bounds):
  pr=[]
  for p in points(bounds):
   p=sub(local(p),cam);assert p[2]<0.;pr.append((.5+p[0]/(-p[2]*2*T*aspect),.5-p[1]/(-p[2]*2*T)))
  return pr
 def height(cam):
  pr=project(cam,neutral);return [max(q[1]for q in pr[i*8:i*8+8])-min(q[1]for q in pr[i*8:i*8+8])for i in range(2)]
 wide=tight(source);close=tight(motion)
 for cam,bounds in [(wide,source),(close,motion)]:
  assert all(.0899<=x<=.9101 and .23<=y<=.75 for x,y in project(cam,bounds))
 old,new=height(wide),height(close);print('wide full-source neutral heights:',old,'close full-motion neutral heights:',new)
 assert max(old)<.15<=max(new)
 assert max(new)>max(old)*1.8
 print('all sixteen actual full-motion corners and all sixteen source-bank corners fit separate native cameras')
review(110,32)
