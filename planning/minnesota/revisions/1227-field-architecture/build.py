"""Native 16px forest, shoreline, civic, and workroom architectural casings."""
from pathlib import Path
import json
H=Path(__file__).resolve().parent
old=json.loads((H.parent/'rooms-v01/field-rooms.json').read_text())
station=json.loads((H.parent/'rooms-v01/brainerd-station.json').read_text())
tiles=old['tiles']|station['tiles'];pals=old['palettes']|station['palettes']
groups={
"forest":["MnBoundaryWatersSurveyShelter","MnDetroitLakesRangerCabin","MnR12RangerHut","MnR17RangerHut","MnRainyRiverWarmingHut","MnTallTaleForestGate","MnBrainerdRangerStation"],
"shore":["MnGrandMaraisFieldStation","MnDetroitLakesCanoeCabin","MnLeechLakeFisherHouse","MnR15LakeCabin","MnNorthShoreSmokehouse"],
"civic":["MnBoundaryVisitorCenter","MnItascaGatehouse","MnR19DetroitGate","MnGymReviewHall","MnWinonaFieldStation","MnBemidjiHeritageHouse"],
"work":["MnGrandRapidsSurveyDepot","MnR02ToolShed","MnFairBarn"],
"shop":["MnBemidjiMart","MnBrainerdMart","MnStCloudMart","MnBrainerdOutfitter","MnFairDairy","MnNorthShorePieShop","MnBoundaryRootBeerCabin"],
"home":["MnR06NeedleCabin","MnRochesterClerkHouse","MnRochesterPatientHouse"]}
# Exact family: old outer edge outline stays dark; old source drawing's ink
# controls the palette slot. Material ramp introduces distinct physical finish.
parts=['rangerWall','rangerLeft','rangerRight','rangerSill','keeperColumn','rangerWainscotL','rangerWainscotR']
colors={
 'forest':('D6B27B','A0784D','66523C'),
 'shore':('B5D3CD','779C9E','46696F'),
 'civic':('E6D4AB','B6A17E','776A57'),
 'work':('BFC6C0','838A84','4E585B'),
 'shop':('F0D6A0','B9A07A','82725D'),
 'home':('EFC68F','B88659','805237')}
def color(h):return [round(int(h[x:x+2],16)*31/255) for x in (0,2,4)]
out={};outp={}
for role,inks in colors.items():
 for pn,p in pals.items():
  ramp=sum((color(c) for c in inks),[])
  # New shade3 is the original material's exact occlusion color.
  outp[f'fa_{role}_{pn}']=[(ramp+v[9:]) if i in (0,1,6) else v for i,v in enumerate(p)]
 for t in parts:
  q=tiles[t];a=[list(r) for r in q['rows']]
  def setrow(y,s):a[y]=list(s)
  def rect(x0,y0,x1,y1,k):
   for y in range(y0,y1):
    for x in range(x0,x1):a[y][x]=k
  if t=='rangerWall' or t.startswith('rangerWainscot'):
   # Body only. The common silhouette, side reveal and lower edge stay intact.
   y0,y1=(3,12) if t=='rangerWall' else (5,13)
   x0=1 if t.endswith('L') else 0;x1=15 if t.endswith('R') else 16
   for y in range(y0,y1):
    for x in range(x0,x1):
     a[y][x]='1'
     if role=='forest':
      # Split cedar siding, irregular joins with small dark wood knots.
      if y in (y0+2,y0+5):a[y][x]='2'
      elif y in (y0+3,y0+6):a[y][x]='0'
      elif (x,y-y0) in ((4,1),(12,4),(7,7)):a[y][x]='2'
     elif role=='shore':
      # Narrow painted clapboard with subtle staggered lap seams.
      if (y-y0)%3==1:a[y][x]='2'
      elif (y-y0)%3==2:a[y][x]='0'
      elif x==(6 if (y-y0)<4 else 12):a[y][x]='2'
     elif role=='civic':
      # Polished stone block wall; shallow two-course recessed joints.
      if y==y0+4:a[y][x]='2'
      elif x==(8 if y<y0+4 else 3):a[y][x]='2'
      elif y==y0 or y==y0+5:a[y][x]='0'
     elif role=='work':
      if y in (y0+1,y1-2):a[y][x]='2'
      elif x in (2,13) and y in (y0+2,y1-3):a[y][x]='0'
      elif x in (0,15):a[y][x]='2'
     elif role=='shop':
      # Framed smooth enamel panel and tiny brass inset corners.
      if y in (y0,y1-1) or x in (2,13):a[y][x]='2'
      elif y in (y0+1,y1-2):a[y][x]='0'
     else:
      # Birch tongue-and-groove vertical boarding.
      if x in (3,8,13):a[y][x]='2'
      elif x in (4,9,14):a[y][x]='0'
      elif (x,y-y0) in ((6,5),(11,3)):a[y][x]='2'
  elif t in ('rangerLeft','rangerRight','keeperColumn'):
   # Retain existing exterior dark and interior seam, texture only central stroke.
   x0,x1=(8,12) if t=='rangerLeft' else (4,8) if t=='rangerRight' else (6,12)
   for y in range(1,15):
    for x in range(x0,x1):
     if role in ('home','forest'):
      a[y][x]='2' if x==x0 or (y in (5,12) and x==x0+2) else '1'
     elif role=='shore':a[y][x]='2' if y in (5,10) else '0' if y in (6,11) else '1'
     elif role=='work':a[y][x]='2' if x in (x0,x1-1) else '0' if y in (3,12) else '1'
     elif role=='civic':a[y][x]='2' if y in (4,8,12) else '1'
     else:a[y][x]='0' if x==x0+1 else '2' if x==x0 else '1'
  else:
   for y in (3,4,5):
    for x in range(16):
     if role=='work':a[y][x]='0' if y==4 and x in (2,13) else '2' if y==5 else '1'
     elif role=='civic':a[y][x]='2' if x==(6 if y<5 else 12) else '1'
     elif role in ('shore','shop'):a[y][x]='0' if y==3 else '2' if y==5 else '1'
     else:a[y][x]='2' if x in (4,11) and y==4 else '1'
  # Any existing dark pixel belonging to the outer silhouette never moves.
  for y in range(16):
   for x in range(16):
    if (x==0 or x==15 or y==0 or y==15) and q['rows'][y][x]=='3':a[y][x]='3'
  out[f'fa_{role}_{t}']={'inks':q['inks'],'rows':[''.join(r) for r in a]}
(H/'art.json').write_text(json.dumps({'tiles':out,'palettes':outp,'rooms':{}},indent=2)+'\n')
(H/'profiles.json').write_text(json.dumps({n:r for r,ns in groups.items() for n in ns},indent=2)+'\n')
assert len(set(sum(groups.values(),[])))==31
