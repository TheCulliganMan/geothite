"""Original tile-sized Duluth sill, casing and cornice patterns."""
import json
from pathlib import Path
HERE=Path(__file__).resolve().parent
BASE=json.loads((HERE.parent/'rooms-v01/duluth-rooms.json').read_text())
groups={
"industrial":["BoatBuilder","OreWarehouse1F","OreWarehouse2F","TrainingAnnex","MaritimeCoop3F","QuarryPractice"],
"retail":["DockSupplies","HillSupplies","LakeOutfitter","PointOutfitter","ToolExchange","MaritimeCoop1F","MaritimeCoop2F"],
"civic":["HistoryHouse","ReadingHall1F","ReadingHall2F","UnionHall1F","UnionHall2F","WeatherStudy1F","WeatherStudy2F","HillRanger","BoatClub1F","BoatClub2F"],
"domestic":["FisherCottage","ForemanHome","HillGardenHouse","LakesideHome","PointGardenHome","PotteryHouse","SandHouse","SlipHouse","TerraceHome"],
"hospitality":["BeachShelter","CommunityKitchen","HillsideHostel1F","HillsideHostel2F","LookoutLodge1F","LookoutLodge2F","SailorClub1F","SailorClub2F"]}
assert len(set(sum(groups.values(),[])))==40
# Preserve the exact dark cutaway ink, not just the old palette range.
def color(hex):return [round(int(hex[i:i+2],16)*31/255) for i in (0,2,4)]
dark=BASE['palettes']['duluthPort'][7][9:]
# Main material, reveal, architectural inset, each distinct but same actual outer shadow.
colors={
"industrial":("B5C1BA","718D92","435967","E2A96A","8B6349","423C37"),
"retail":("F1C27C","B67F46","785030","E6C98B","947647","59442F"),
"civic":("DDD5B9","A79E87","746E62","C2D1C7","819D9B","4E666B"),
"domestic":("E5BB88","AB7850","764732","F5DCA3","B58D59","75533A"),
"hospitality":("D1D9C1","879E91","4F766F","E6C48A","B88B55","735039")}
tiles={};palettes={}
for role,col in colors.items():
 main=sum((color(c) for c in col[:3]),[])+dark
 trim=sum((color(c) for c in col[3:]),[])+dark
 p=BASE['palettes']['duluthPort'][:]
 p=[v[:] for v in p];p[0]=main[:9]+BASE['palettes']['duluthPort'][0][9:];p[7]=main;p[1]=trim
 palettes['df_'+role]=p
 for part in ('Crown','Front','Foot','PostL','PostR'):
  old=BASE['tiles']['dl'+part];a=[list(r) for r in old['rows']]
  def h(y,s):a[y]=list(s)
  def line(y,n):h(y,str(n)*16)
  def v(x,y0,y1,n):
   for y in range(y0,y1):a[y][x]=str(n)
  if part=='Crown':
   # six-pixel deep lintel; top 10 rows retain identical void.
   specs={
    'industrial':['2222222222222222','0000000000000000','1111111111111111','1201111111102111','2222222222222222','3333333333333333'],
    'retail':['0000000000000000','2111111111111112','1201111111102111','1111111111111111','2222222222222222','3333333333333333'],
    'civic':['0000000000000000','1111111111111111','2222222222222222','0110011001100110','1111111111111111','3333333333333333'],
    'domestic':['0000000000000000','1111111111111111','1121111112111111','2111111111111112','2222222222222222','3333333333333333'],
    'hospitality':['0000000000000000','1111111111111111','2222222222222222','0101010101010101','1111111111111111','3333333333333333']}
   for i,s in enumerate(specs[role],10):h(i,s)
  elif part=='Foot':
   line(0,0);h(1,{'industrial':'2212222222122222','retail':'2111111111111112','civic':'2221222222212222','domestic':'1111112111111111','hospitality':'2121212121212121'}[role])
  elif part=='Front':
   line(1,0);line(2,1);line(13,0);line(14,1)
   if role=='industrial':
    for y in range(3,13):h(y,'2111111111111112')
    for y in (4,11):
     for x in (2,13):a[y][x]='0'
    line(7,2);line(8,1)
   elif role=='retail':
    for y in range(3,13):h(y,'2111111111111112')
    h(4,'2100000000000012');h(5,'2102222222222012');h(10,'2101111111111012');h(11,'2122222222222212')
    for y in range(6,10):h(y,'2101111111111012')
   elif role=='civic':
    for y in range(3,13):h(y,'2111211111111112' if y<8 else '2111111111121112')
    line(7,2)
    for x in (2,9):a[4][x]='0';a[11][x]='0'
   elif role=='domestic':
    for y in range(3,13):h(y,'2111111211111112')
    h(5,'2110101211011112');h(10,'2111111211010112');line(8,2)
   else:
    for y in range(3,13):h(y,'2112111211121112')
    line(4,0);line(11,2);line(12,1)
  else:
   # Both posts are reflected in the correct direction. Outside remains void.
   left=[]
   for y in range(16):
    s={'industrial':'3333322111111022','retail':'3333322011120122','civic':'3333322011210122','domestic':'3333322011110122','hospitality':'3333322011211122'}[role]
    r=list(s)
    if role=='industrial' and y in (2,13):r[9]='0';r[10]='2'
    if role=='retail' and y in (1,14):r[7:14]=list('0000000')
    if role=='civic' and y in (3,11):r[6:14]=list('22111122')
    if role=='domestic' and y in (5,12):r[10:13]=list('201')
    if role=='hospitality' and y in (3,12):r[7:14]=list('1111111')
    left.append(r)
   a=left if part=='PostL' else [r[::-1] for r in left]
  name='df_'+role+'_'+part
  # Retain old cutaway-dark extents pixel for pixel.
  for y,row in enumerate(a):
   for x,k in enumerate(row):
    if ((part=='Crown' and y<10) or (part=='Foot' and y>1) or (part=='Front' and y in (0,15)) or (part=='PostL' and x<5) or (part=='PostR' and x>10)):
     assert k==old['rows'][y][x],(name,x,y,k)
  tiles[name]={'inks':old['inks'],'rows':[''.join(r) for r in a]}
(HERE/'art.json').write_text(json.dumps({'palettes':palettes,'tiles':tiles,'rooms':{}},indent=2)+'\n')
(HERE/'profiles.json').write_text(json.dumps({f'MnDuluth{n}':r for r,ns in groups.items() for n in ns},indent=2)+'\n')
