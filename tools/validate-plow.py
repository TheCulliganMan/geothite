import json,sys,math,collections,hashlib
from pathlib import Path
p=Path(sys.argv[1]);a=json.loads(p.read_text());assert a['schema']==1
allowed={'body','head','jaw','brush','left','right','tip_left','tip_right','crest','crest_right','foot_left','foot_right','hind_left','hind_right'}
stats={}
for s in ('scraplow','plowzer'):
 pieces=[x for x in a['parts'] if x['species']==s];assert len(pieces)==(36 if s=='scraplow' else 48)
 total_v=total_t=0
 for x in pieces:
  v=x['positions'];n=x['normals'];c=x['pigments'];i=x['indices'];assert x['joint'] in allowed
  assert len(v)==len(n)==len(c) and len(i)==6*(len(v)-2)
  assert all(0<=j<len(v) for j in i)
  assert all(math.isfinite(z) for row in v+n+c for z in row)
  assert all(abs(sum(z*z for z in row)-1)<.003 for row in n)
  assert all(min(row)>=0 and max(row)<=1 and sum(row)<=1.000004 for row in c)
  edges=collections.Counter();volume=0.
  for j in range(0,len(i),3):
   t=i[j:j+3];assert len(set(t))==3
   for e,f in zip(t,t[1:]+t[:1]):edges[tuple(sorted((e,f)))]+=1
   a0,b,d=[v[k] for k in t]
   u=[b[k]-a0[k] for k in range(3)];w=[d[k]-a0[k] for k in range(3)]
   cross=(u[1]*w[2]-u[2]*w[1],u[2]*w[0]-u[0]*w[2],u[0]*w[1]-u[1]*w[0])
   assert sum(z*z for z in cross)>1e-13,(s,x['name'],t)
   volume+=sum(a0[k]*cross[k] for k in range(3))/6
  assert all(q==2 for q in edges.values()) and len(v)-len(edges)+len(i)//3==2
  assert volume>0,(s,x['name'],volume)
  total_v+=len(v);total_t+=len(i)//3
 xyz=[v for x in pieces for v in x['positions']]
 bounds=[[min(q[j] for q in xyz)for j in range(3)],[max(q[j]for q in xyz) for j in range(3)]]
 assert 0<=bounds[0][1]<=1 and 89<=bounds[1][1]<=93
 assert -57<=bounds[0][2]<=-46 and 69<=bounds[1][2]<=82
 assert bounds[1][0]<=(49 if s=='scraplow' else 63) and total_v<=16500
 assert not any('wheel' in q['name'] for q in pieces)
 for joint in ('foot_left','foot_right','hind_left','hind_right'):
  boot=next(q for q in pieces if q['name']=='wide articulated tread boot' and q['joint']==joint)
  ankle=next(q for q in pieces if q['name']=='ribbed spring ankle' and q['joint']==joint)
  assert min(v[1] for v in boot['positions'])==0
  heights=[max(v[1] for v in boot['positions'][i:i+24]) for i in range(1,len(boot['positions'])-1,24)]
  widths=[max(v[0] for v in ankle['positions'][i:i+16])-min(v[0] for v in ankle['positions'][i:i+16]) for i in range(1,len(ankle['positions'])-1,16)]
  assert sum(a<b>c for a,b,c in zip(heights,heights[1:],heights[2:]))>=3
  assert sum(a<b>c for a,b,c in zip(widths,widths[1:],widths[2:]))>=3
 assert sum(q['name']=='short curled exhaust-like tail' for q in pieces)==1
 assert sum(q['name']=='swept armored crest blade' for q in pieces)==(2 if s=='plowzer' else 0)

 stats[s]={'components':len(pieces),'vertices':total_v,'triangles':total_t,'bounds_native':bounds,'joint_owners':sorted({x['joint']for x in pieces})}
assert set(x['species']for x in a['parts'])==set(stats)
print(json.dumps({'status':'PASS','mesh_sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'topology':'every part closed genus zero, positive winding and nonzero triangles, finite normalized normals and bounded four-ink coverage','species':stats},indent=2))
