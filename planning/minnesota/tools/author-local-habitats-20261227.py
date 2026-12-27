import json,glob,collections,re,os,sys
base=sys.argv[1] # existing native Guide /guide/v1/encounters; never use mock data
tables={}
for f in glob.glob(base+'/*.json'):
 d=json.load(open(f)); tables[d['id']]=[a for a in d['items'] if a['method'] in ('grass','water')]
# Apply the candidate's already-reviewed progression overlay before deriving exact new slot receipts.
prior=json.load(open('planning/minnesota/pokemon/quality-progression-20261227.json'))['nurseries']
reserved={(r['map'],r['method'],r['zone'],r['phase'],r['index']) for r in prior}
for r in prior:
 ts=[a for a in tables.get(r['map'],[]) if a['method']==r['method'] and a.get('zone')==r['zone']]
 if not ts: continue
 slot=ts[0]['slots'][r['phase']][r['index']]
 if slot['species']==r['species'] and slot['level']==r['before']:
  slot['species']=r.get('replacement') or r['species'];slot['level']=r['after']
# Deliberately chosen base-form residents from actual regional species.
land={
1:'SNUGSLUG BURROWBILL HUSHBAT',2:'PENDULOP SETTKIT',3:'RICELING SNUGSLUG TACTUNNEL BURROWBILL',4:'CACHEEK FLOSSAIL PUCKLET JOTLET',5:'BERRYBOO PUCKLET SNUGSLUG JOTLET',6:'LOOBIT FLAPIP OWLETCH TRAILPUP PASQUIB',7:'WRIGGLET TACTUNNEL CROSSPOUT SKIMNYMPH LOOBIT',8:'TRAPNACK TACTUNNEL EMBERM SKIMNYMPH WRIGGLET',9:'CINDORE CARTICK CANALARM AGATOT TACONIB HUSHBAT',10:'HUSHBAT CUBLUFF CINDORE LOOMLET TACONIB AGATOT',11:'LOOMLET AGATOT CUBLUFF FLURRIT SNUGSLUG HUSHBAT WICKIT',12:'TRAILPUP FLURRIT SNOWPIP SKIMNYMPH LOOBIT OWLETCH',13:'CUBLUFF SKIMNYMPH FENCICLE FLURRIT OWLETCH HUSHBAT',14:'WRIGGLET TACTUNNEL RICELING BURROWBILL MAYQUIP',15:'REKINK PENDULOP VANECHICK KNOTLET SETTKIT',16:'SODCALF KNOTLET VANECHICK BLUESTIP TUSSNIP',17:'FLURRIT SNOWPIP HUSHBAT SKIMNYMPH TACTUNNEL',18:'WADEBUD WRIGGLET LOOBIT RICELING SKIMNYMPH',19:'PASQUIB REKINK KNOTLET SETTKIT SODCALF',20:'FLURRIT SNOWPIP SKIMNYMPH FENCICLE DRIFTPEG HUSHBAT'}
water={1:'HISSIP CHORIP RILLBOW',2:'RICELING HISSIP',3:'LEECHIMP RICELING HISSIP',4:'RIFFBIT CLINKLAW TAPDUCK',5:'LEECHIMP RICELING RILLBOW',6:'KEYPOUT JIGLET YODELOON',7:'JIGLET KEYPOUT TROLLURE',8:'LEECHIMP RICELING CROSSPOUT',9:'TUGGET KEYPOUT RILLBOW',10:'TORROUT TUGGET RILLBOW',11:'TORROUT TUGGET RILLBOW LOOBIT',12:'KEYPOUT JIGLET LOOBIT',13:'SKIMNYMPH KEYPOUT JIGLET',14:'RICELING LEECHIMP HISSIP',15:'JIGLET KEYPOUT TROLLURE',16:'RICELING HISSIP CLINKLAW',17:'SKIMNYMPH KEYPOUT PIKELING',18:'JIGLET TROLLURE KEYPOUT',19:'RICELING HISSIP CHORIP',20:'SKIMNYMPH KEYPOUT RIMEFOIL'}
special={
'MnBemidjiNorthwoods':6,'MnBoundaryWaters':12,'MnBoundaryIntake':12,'MnBemidji':6,'MnBrainerd':6,'MnDetroitLakes':15,'MnDetroitLakesApproach':15,'MnDevilsKettle':11,'MnDriftlessLampGallery':1,'MnDuluth':11,'MnElyShorePass':12,'MnFieldMargin':19,'MnFormerShores':6,'MnGrandMarais':11,'MnGrandRapids':9,'MnIronDrillApproach':9,'MnIronSump':9,'MnLakeItasca':6,'MnLayeredFen':8,'MnLeechLake':7,'MnMaraisCedarApproach':12,'MnMilleLacs':18,'MnMinneapolis':4,'MnMoorhead':19,'MnPreservePineEntry':12,'MnRainyRiverIcefields':20,'MnStCloud':5,'MnStPaul':4,'MnTallTaleTrail':6,'MnVoyageursIce1F':20,'MnVoyageursIceB1F':20,'MnWinona':1,
}
def route(m):
 x=re.match(r'MnR(\d\d)',m)
 if x:return int(x.group(1))
 if m.startswith('MnMississippi'):return 3
 return special.get(m)
phases=['morning','day','night']
rows=[]
stats=collections.Counter(); byroute=collections.Counter()
for m,ts in sorted(tables.items()):
 rr=route(m)
 if not rr:continue
 for t in ts:
  z=t.get('zone')
  if z and not z.startswith('MN_GLADE'):continue
  pool=(land if t['method']=='grass' else water)[rr].split()
  # Lighthouse-only WICKIT deliberately stays unique to its existing local zone.
  pool=[s for s in pool if s!='WICKIT']
  # Caves favor cave-dwelling types, not generic route species.
  if 'Cave' in m or 'Gallery' in m or 'Sump' in m:
   if t['method']=='grass':pool=({'1':'TACTUNNEL SNUGSLUG HUSHBAT DRIPTIP','3':'TACTUNNEL DRIPTIP HUSHBAT SNUGSLUG','9':'HUSHBAT CINDORE CARTICK CANALARM','10':'HUSHBAT CINDORE CANALARM TACONIB AGATOT','17':'HUSHBAT TACTUNNEL FLURRIT','20':'HUSHBAT SKIMNYMPH SNOWPIP FLURRIT'}.get(str(rr),'HUSHBAT TACTUNNEL AGATOT')).split()
  allslots=lambda:[s for phase in phases for s in t['slots'][phase]]
  species=set(s['species'] for s in allslots())
  before=len(species)
  # Vary the preferred phase and habitat alternatives with genuine map cell location.
  rot=sum(ord(ch) for ch in m+(z or ''))%len(pool); pool=pool[rot:]+pool[:rot]
  preferred=['night','morning','day'] if t['method']=='grass' else ['morning','night','day']
  if rr in (2,15,16,19):preferred=['morning','day','night']
  count=0
  for new in pool:
   if new in species:continue
   # Restrict additions to one phase each; preserve all old exact encounter origins.
   choices=[]
   for rank,p in enumerate(preferred):
    for i in range(len(t['slots'][p])-1, max(-1,len(t['slots'][p])-4),-1):
     if t['method']=='grass' and i<4 or t['method']=='water' and i<1:continue
     if (m,t['method'],z,p,i) in reserved:continue
     old=t['slots'][p][i]
     if old['species']==new or sum(s==old for s in allslots())<2:continue
     if any(r['map']==m and r['method']==t['method'] and r.get('zone')==z and r['phase']==p for r in rows):continue
     choices.append((rank,-i,p,i,old))
   if not choices:continue
   _,_,p,i,old=min(choices)
   rows.append({'map':m,'method':t['method'],'zone':z,'phase':p,'index':i,'before':old['species'],'level':old['level'],'after':new})
   t['slots'][p][i]={'species':new,'level':old['level']};species=set(s['species'] for s in allslots())
   count+=1
   if count==(2 if t['method']=='grass' and not z else 1):break
  if count:
   stats[t['method']]+=count;stats['tables']+=1
   byroute[rr]+=count
print('stats',stats,'by route',byroute,'maps',len(set(r['map'] for r in rows)))
# Derive map-specific local fishing habitats from earlier authored ecological group assignments.
rod_profiles={
'limestone-stream':['RILLBOW','CLINKLAW','HISSIP','PINGLET','CHORIP'],
'river-backwater':['LEECHIMP','RICELING','HISSIP','PINGLET','CROSSPOUT','CLINKLAW'],
'central-lake':['KEYPOUT','JIGLET','TROLLURE','PIKELING','SCUTLET','RILLBOW'],
'peat-water':['LEECHIMP','RICELING','HISSIP','CROSSPOUT','CLINKLAW'],
'northwoods-lake':['KEYPOUT','JIGLET','TROLLURE','PIKELING','SCUTLET','SKIMNYMPH'],
'superior-current':['TUGGET','TORROUT','RILLBOW','SCUTLET','KEYPOUT','PIKELING'],
'cold-water':['SKIMNYMPH','KEYPOUT','PIKELING','SCUTLET','RILLBOW','JIGLET']}
rp=json.load(open('planning/minnesota/pokemon/acquisition-v01/region-ecology-v01/habitats.json'))['rod_habitats']
rods=[]
for g,b in rp.items():
 if b not in rod_profiles:continue
 pool=rod_profiles[b]; offset=sum(ord(c) for c in g)%len(pool)
 rods.append({'group':g,'candidates':pool[offset:]+pool[:offset]})
print('rod groups',len(rods))
plan={'schema':1,'slots':rows,'rods':rods}
open('planning/minnesota/pokemon/local-habitats-20261227.json','w').write(json.dumps(plan,indent=2)+'\n')
