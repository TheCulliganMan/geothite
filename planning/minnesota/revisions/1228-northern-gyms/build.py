"""Northern gym architectural finish. Native dd083 collision/blocks and
interactive inlays stay untouched; paint only authenticated static walls/deck."""
import json,pathlib,random
from PIL import Image,ImageDraw
H=pathlib.Path(__file__).parent
DATA=[
("MnBemidjiGym","mn_gym_7_spotlight",9,10,[5,5,11,5,5,5,5,5,5,5,27,34,1,32,5,7,27,5,5,5,5,35,36,37,38,5,5,5,5,5,2,15,5,5,5,5,5,1,9,18,27,5,39,40,5,30,24,9,19,41,42,43,5,5,13,6,5,4,8,5,44,45,5,28,20,25,7,1,5,5,5,5,5,21,46,42,47,5,5,5,5,5,5,10,5,5,5,5,5,5],
["##################","##################","##......####....##","##......####....##","######........####","######........####","#######t##########","#######.##########","##...X....##....##","##...X....##....##","##...X........####","##...X........####","###t#####.##....##","###.#####.##....##","##........########","##........########","##........########","##........########","####..############","####XX############"],[(4,19),(5,19),(4,17),(1,15),(1,10),(8,2),(3,12),(7,6)]),
("MnBrainerdGym","mn_gym_6",9,7,[0,0,0,16,54,18,0,0,0,0,0,23,20,21,22,23,68,0,0,25,56,27,28,58,30,31,32,32,33,66,67,67,37,38,39,64,62,40,41,42,43,44,45,32,0,0,32,69,47,70,49,50,32,0,0,0,32,51,52,53,60,0,0],
["##################","##################","####.......#....##","####~~~....~~~..##","##...~....~~...###","##..~~....~.....##","###.~~~~~~~.....##","##..........~..###","###........~~.####","##.........~~.####","####.......~..####","####..........####","######......######","########XX########"],[(8,13),(9,13),(8,12),(12,12),(1,9),(16,6),(5,4),(4,5),(10,5),(11,4)])]
C=[('E4D5A1','B4B78B','7E8E6B','3B5F4A','C3DCCE','7FB5AE','457D7D','244F51'),('E9D3A6','C19E68','846146','414A47','D2E2D9','91BBC2','4D899B','31586C')]
def rgb(h):return tuple(round(int(h[i:i+2],16)*31/255) for i in (0,2,4))
tiles={};palettes={};plans=[]
for kind,(name,bank,w,h,blocks,grid,protect) in enumerate(DATA):
 roles=[];draw=[];palette=[list(sum((rgb(c) for c in C[kind][k:k+4]),())) for k in (0,4)];palette*=4;palettes['ng'+str(kind)]=palette
 special={(x//2,y//2) for x,y in protect}
 for y,row in enumerate(grid):
  assert len(row)==w*2
  for x,c in enumerate(row):
   b=blocks[y//2*w+x//2]
   role='.'
   if (x//2,y//2) not in special:
    if c=='#' and b==(5 if kind==0 else 0):
     # Leave native central hero facade. Only actual blocked outer plots
     # become glazing/wall or low cutaway; no puzzle hedge or buoy touched.
     if x in (1,16) and 2<=y<h*2-2:role='W'
     elif y in (0,1) and ((kind==0 and x<=8)or(kind==1 and (x<=5 or x>=12))):role='W'
     elif y in (h*2-2,h*2-1) and 1<=x<=16:role='R'
    if c=='.':
     if kind==0 and b in (1,7,18,19,20,21,24,25,27,34,35,36,37,38,39,40,41,42,43,44,45,46,47):
      if y in (2,3) and x>=12 or 4<=y<=5 or y in (8,9,10,11,14,15,16,17): role='F'
     elif kind==1 and b in (20,21,25,27,28,30,31,33,37,38,39,40,41,44,45,47,49,50,51,53,68,69,70):
      # Wet/wading sub-blocks 42/43 and both red buoy blocks intentionally excluded.
      if y>=2:role='F'
   roles.append(role)
   if role=='.':draw.append(None);continue
   im=Image.new('L',(16,16),1);d=ImageDraw.Draw(im);ink=0
   if role=='W':
    # Tall translucent greenhouse glazing or cool boathouse panels, metal
    # mullion every pane; native tree canopy remains exterior.
    ink=1;d.rectangle((0,0,15,15),fill=1)
    if y==0:
     d.rectangle((0,0,15,2),fill=3);d.line((0,3,15,3),fill=0);d.line((0,14,15,14),fill=2)
     if x%3==0:d.line((0,3,15,14),fill=2,width=1)
    elif y==1:
     d.rectangle((0,13,15,15),fill=2);d.line((0,13,15,13),fill=0)
     if x%2==0:d.rectangle((0,0,2,13),fill=3);d.line((3,0,3,12),fill=0)
     else:d.line((1,11,12,2),fill=0)
    else:
     # Continuous vertical sash with alternate cross beams, not one
     # isolated square panel in every core cell.
     d.rectangle((0,0,2,15),fill=3);d.rectangle((13,0,15,15),fill=2)
     d.line((3,0,3,15),fill=0)
     if y%2==0:d.line((0,14,15,14),fill=3);d.line((0,15,15,15),fill=0)
     else:d.line((4,12,11,3),fill=0)
   elif role=='R':
    ink=1;d.rectangle((0,0,15,15),fill=3);d.rectangle((1,2,14,12),fill=2)
    d.rectangle((3,4,12,10),fill=1);d.line((2,3,13,3),fill=0)
   elif kind==0:
    # A planted conservatory, not a cloned route. Sandstone/birch walkway
    # with brass edge tiles and leaf inlays at the leader's gallery.
    d.rectangle((0,0,15,15),fill=1)
    d.line((0,0,15,0),fill=2);d.line((0,0,0,15),fill=2)
    d.line((1,1,14,1),fill=0)
    rng=random.Random(x*313+y*733)
    for _ in range(3):d.point((rng.randrange(2,14),rng.randrange(3,14)),fill=0)
    if 2<=y<=3 and x>=12:
     ink=1;d.rectangle((0,0,15,15),fill=2);d.line((0,0,15,0),fill=0)
     d.ellipse((4,4,11,11),outline=0,width=1);d.line((3,12,12,3),fill=0)
   else:
    # Dry training boardwalk. Wet boundaries remain the existing live
    # water art, so no painted path appears crossable across deep water.
    d.rectangle((0,0,15,15),fill=1)
    for j in (0,5,10,15):
     d.line((0,j,15,j),fill=2)
     if j<15:d.line((0,j+1,15,j+1),fill=0)
    d.line(((x*7+y*3)%14,0,(x*7+y*3)%14,4),fill=2)
    if y==2 and x in range(6,11):
     ink=1;d.rectangle((0,0,15,15),fill=2)
     d.line((0,0,15,0),fill=0);d.line((2,13,13,2),fill=1)
   key=f'ng{kind}_{x}_{y}';tiles[key]={'inks':str(ink)*4,'rows':[''.join(str(im.getpixel((u,v))) for u in range(16)) for v in range(16)]};draw.append(key+'|ng'+str(kind))
 plans.append({'map':name,'bank':bank,'width':w,'height':h,'blocks':blocks,'roles':''.join(roles),'draw':draw})
(H/'art.json').write_text(json.dumps({'palettes':palettes,'tiles':tiles,'rooms':{}},separators=(',',':'))+'\n')
(H/'plans.json').write_text(json.dumps(plans,separators=(',',':'))+'\n')
