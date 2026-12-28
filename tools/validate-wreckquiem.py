"""Validate the original Wreckquiem closed bell and real toroidal chain geometry."""
import collections
import hashlib
import json
import math
import sys
from pathlib import Path

path = Path(sys.argv[1])
parts = json.loads(path.read_text())["parts"]
assert len(parts) == 45
total = rings = 0
for p in parts:
    v, n, ink, ids = (p[k] for k in ("positions", "normals", "pigments", "indices"))
    assert len(v) == len(n) == len(ink)
    assert all(math.isfinite(x) for row in v+n+ink for x in row)
    assert all(abs(sum(x*x for x in row)-1) < .003 for row in n)
    assert all(min(row) >= 0 and max(row) <= 1 and sum(row) <= 1.000004 for row in ink)
    ring = p["name"].startswith(("cast open chain link", "cast shoulder chain eyelet"))
    assert len(ids) == 6 * (len(v) if ring else len(v)-2)
    assert all(0 <= i < len(v) for i in ids)
    edges = collections.Counter()
    volume = 0.
    for i in range(0, len(ids), 3):
        tri = ids[i:i+3]
        assert len(set(tri)) == 3
        for a,b in zip(tri,tri[1:]+tri[:1]):
            edges[tuple(sorted((a,b)))] += 1
        a,b,c = [v[j] for j in tri]
        u,w = ([q[j]-a[j] for j in range(3)] for q in (b,c))
        cross = (u[1]*w[2]-u[2]*w[1],u[2]*w[0]-u[0]*w[2],u[0]*w[1]-u[1]*w[0])
        assert sum(x*x for x in cross)>1e-13, p["name"]
        volume += sum(a[j]*cross[j] for j in range(3))/6
    assert volume>0 and set(edges.values())=={2},p["name"]
    assert len(v)-len(edges)+len(ids)//3==(0 if ring else 2),p["name"]
    total += len(v)
    rings += ring
assert total<=16500 and rings==18
# Exact front rays prove there is physically open volume, rather than a
# dark texture patch. A side-of-clapper ray from the front must travel
# well past z=34 mouth lip before hitting the actual recessed chamber.
def hit(x,y):
    result = (-math.inf,"")
    for p in parts:
        v,ids=p["positions"],p["indices"]
        for i in range(0,len(ids),3):
            a,b,c=[v[j]for j in ids[i:i+3]]
            u=[b[j]-a[j]for j in range(3)]
            w=[c[j]-a[j]for j in range(3)]
            den=u[0]*w[1]-u[1]*w[0]
            if abs(den)<1e-9:
                continue
            q,r=x-a[0],y-a[1]
            t=(q*w[1]-r*w[0])/den
            s=(u[0]*r-u[1]*q)/den
            if t>=0 and s>=0 and t+s<=1:
                z=a[2]+t*u[2]+s*w[2]
                if z>result[0]: result=(z,p["name"])
    return result
rays=[]
for x,y in [(-8,38),(8,38),(-6,43),(6,43)]:
    z,name=hit(x,y)
    assert name=="open concave bell chamber and silver rolled lip" and z<18
    rays.append([x,y,round(z,4),name])
z,name=hit(0,36)
assert name=="separate solid bell clapper" and 30<z<32
rays.append([0,36,round(z,4),name])
print(json.dumps({"status":"PASS","sha256":hashlib.sha256(path.read_bytes()).hexdigest(),"vertices":total,"parts":len(parts),"true_closed_genus_one_metal_rings":rings,"bell_front_depth_rays":rays},indent=2))
