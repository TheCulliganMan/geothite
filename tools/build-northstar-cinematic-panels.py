"""Original hand-pixel scenic art, source-aligned to existing solid native furniture."""
from pathlib import Path
from PIL import Image, ImageDraw
ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'crates/crystal-bevy/src/bevy_shell/place_pixels/legends/cinematic-panels'
OUT.mkdir(parents=True,exist_ok=True)
P={'ink':'#111a2d','shadow':'#1e2b43','steel':'#43546e','steel2':'#69839b','light':'#9fbbc2','cream':'#e0ead9','cyan':'#52c6ce','teal':'#287f91','mint':'#a0efd8','gold':'#f3c46d','amber':'#b47c39','rust':'#8f493a','red':'#b94350','redhi':'#ed7770','wood':'#56323d','oak':'#864d40','honey':'#be8c51','brown':'#382435'}
F={
'A':[2,5,7,5,5],'B':[6,5,6,5,6],'C':[7,4,4,4,7],'D':[6,5,5,5,6],'E':[7,4,6,4,7],'F':[7,4,6,4,4],'G':[7,4,5,5,7],'H':[5,5,7,5,5],'I':[7,2,2,2,7],'J':[1,1,1,5,7],'K':[5,5,6,5,5],'L':[4,4,4,4,7],'M':[5,7,7,5,5],'N':[5,7,7,7,5],'O':[7,5,5,5,7],'P':[7,5,7,4,4],'Q':[7,5,5,7,1],'R':[6,5,6,5,5],'S':[7,4,7,1,7],'T':[7,2,2,2,2],'U':[5,5,5,5,7],'V':[5,5,5,5,2],'W':[5,5,7,7,5],'X':[5,5,2,5,5],'Y':[5,5,2,2,2],'Z':[7,1,2,4,7],
'0':[7,5,5,5,7],'1':[2,6,2,2,7],'2':[7,1,7,4,7],'3':[7,1,7,1,7],'4':[5,5,7,1,1],'>':[4,2,1,2,4],' ':[0]*5,'-':[0,0,7,0,0]}
class C:
 def __init__(self,w,h,bg='ink'):
  self.im=Image.new('RGBA',(w,h),P.get(bg,bg));self.d=ImageDraw.Draw(self.im);self.w=w;self.h=h
 def c(self,k):return P.get(k,k)
 def r(self,x,y,w,h,k):
  if w>0 and h>0:self.d.rectangle((x,y,x+w-1,y+h-1),fill=self.c(k))
 def l(self,pts,k,width=1):self.d.line(pts,fill=self.c(k),width=width)
 def poly(self,pts,k):self.d.polygon(pts,fill=self.c(k))
 def e(self,x,y,w,h,k): self.d.ellipse((x,y,x+w-1,y+h-1),fill=self.c(k))
 def text(self,x,y,s,k='cream',scale=1):
  for i,ch in enumerate(s):
   for j,v in enumerate(F[ch]):
    for bit in range(3):
     if v&(4>>bit):self.r(x+(i*4+bit)*scale,y+j*scale,scale,scale,k)
 def frame(self,x,y,w,h,body='steel',edge='light'):
  self.r(x,y,w,h,'ink');self.r(x+1,y+1,w-2,h-2,'shadow');self.r(x+1,y+1,w-3,h-3,edge);self.r(x+2,y+2,w-4,h-5,body)
  for a,b in [(x+2,y+2),(x+w-4,y+2),(x+2,y+h-5),(x+w-4,y+h-5)]:self.r(a,b,1,1,'cream')
 def save(self,n):self.im.save(OUT/(n+'.png'))
def panel(kind,live):
 c=C(32,32);c.frame(0,0,32,32,'steel','steel2')
 c.r(3,3,26,7,'shadow');c.text(4,4,['1 PREV','2 TAPE','3 LAKE'][kind], 'mint' if live else 'cream')
 c.r(3,12,26,12,'ink');lamp='mint' if live else 'gold'
 if kind==0:
  c.l([(5,19),(8,19),(10,14),(12,21),(15,17),(17,19),(22,19)],'cyan');c.r(24,15,3,6,'teal')
  c.r(5,27,6,2,'gold');c.r(13,26,12,4,'shadow');c.r(14,27,9,2,'light')
 elif kind==1:
  for x in (5,18):
   c.e(x,13,9,9,'steel2');c.e(x+2,15,5,5,'cream');c.e(x+3,16,3,3,'ink')
  c.l([(9,21),(16,23),(22,21)],'amber');c.r(13,25,7,5,'red');c.r(15,26,3,3,'cream')
 else:
  c.r(15,15,2,9,'light');c.l([(14,16),(11,13),(8,13)],'cyan');c.l([(17,16),(20,13),(23,13)],'cyan')
  c.l([(5,19),(10,17),(13,19)],'teal');c.l([(19,19),(23,17),(26,19)],'teal');c.r(7,26,17,3,'teal')
 c.r(27,27,2,2,lamp);c.save(f'studio-{kind+1}-'+('on' if live else 'off'))
for i in range(3):
 for on in (False,True):panel(i,on)
c=C(32,32);c.frame(0,0,32,32,'wood','honey');c.r(3,3,26,26,'brown')
c.text(4,5,'ORDER','gold');c.text(4,12,'2>3>1','cream')
c.r(4,19,24,1,'honey');c.text(4,22,'2-3-1','light')
c.save('studio-order')
for live in (False,True):
 c=C(96,32);c.frame(0,0,96,32,'steel','light')
 lamp='mint' if live else 'redhi'
 c.r(3,3,90,6,'shadow');c.text(5,4,'UNION RADIO','cream');c.text(68,4,'LIVE' if live else 'ON AIR',lamp)
 c.r(5,12,26,10,'ink');c.l([(6,18),(10,18),(12,14),(16,20),(19,15),(21,18),(27,18)],'mint' if live else 'redhi')
 for j in range(5): c.r(5+j*5,24,3,5,'shadow');c.r(5+j*5,25+j%3,3,1,'gold')
 c.frame(34,11,28,18,'shadow','steel2')
 c.e(43,13,9,11,'steel2');c.r(46,14,3,8,'light')
 for y in (16,18,20):c.r(43,y,9,1,'shadow')
 c.r(46,24,3,3,'ink');c.r(42,27,11,1,'light')
 c.r(65,12,26,10,'ink')
 for x,h in enumerate([4,7,5,8,3,6,2,8]):
  c.r(67+x*3,20-h,2,h,'cyan' if live else 'amber')
 c.r(65,25,26,4,'shadow')
 for x in range(67,90,5):c.r(x,26,2,2,lamp)
 c.save('transmitter-desk-'+('on' if live else 'off'))
 c=C(32,64)
 c.frame(0,0,32,64,'shadow','steel2')
 c.r(3,3,26,10,'steel');c.e(3,1,26,15,'rust' if not live else 'teal');c.e(6,2,20,13,lamp);c.e(9,3,14,11,'ink');c.e(12,4,8,9,lamp)
 c.l([(4,4),(1,7),(4,12)],lamp,2);c.l([(27,4),(30,7),(28,12)],lamp,2)
 for y in range(17,48,8):
  c.r(6,y,20,8,'steel');c.r(7,y+1,18,6,'ink');c.l([(3,y+5),(8,y+2),(23,y+2),(28,y+5)],lamp,3)
  c.r(5,y+6,22,1,'rust' if not live else 'teal');c.r(10,y+2,6,1,'cream')
 c.frame(4,49,24,12,'steel','steel2');c.r(9,53,14,4,'ink');c.text(10,53,'RF','mint' if live else 'gold')
 c.save('transmitter-carrier-'+('on' if live else 'off'))
# Painted double portrait, deliberately original, native palette and strong faces.
c=C(64,64,'brown');c.frame(0,0,64,64,'oak','honey')
c.r(4,4,56,56,'brown');c.r(5,5,54,54,'honey');c.r(7,7,50,50,'shadow')
for a,b in [(2,2),(56,2),(2,56),(56,56)]:
 c.poly([(a,b+5),(a+5,b),(a+5,b+5)],'gold');c.r(a+3,b+3,2,2,'honey')
for a in range(8,56,7):c.r(a,2,3,1,'gold');c.r(a,60,3,1,'gold');c.r(2,a,1,3,'gold');c.r(60,a,1,3,'gold')
c.r(9,9,46,44,'#35586a')
for x,y,w,h in [(12,11,7,31),(39,10,5,37),(47,10,5,28)]:c.r(x,y,w,h,'#3f6370')
c.r(10,43,44,9,'#27404f');c.l([(13,11),(13,29),(10,33)],'#658180');c.l([(51,11),(51,24),(55,30)],'#658180')
# Lady Maren in wine silk, Iona in dark work dress and ivory apron.
c.poly([(11,49),(13,38),(19,32),(26,31),(32,36),(36,49)],'#502a43')
c.poly([(13,48),(16,39),(21,35),(24,40),(25,49)],'#965268')
c.poly([(24,34),(27,33),(32,37),(31,49),(25,49)],'#6d3955')
c.poly([(15,37),(22,34),(28,36),(24,40),(20,40)],'#e1c49b')
c.e(16,14,15,20,'#533b42');c.e(19,18,10,14,'#dba989')
c.r(18,20,2,7,'#aa786b');c.r(22,19,5,2,'#f4cba5')
c.poly([(16,21),(16,16),(21,12),(27,13),(31,17),(30,22),(27,19),(25,19),(24,16),(20,17),(19,20)],'#b1a1a0')
c.l([(17,18),(20,14),(26,14),(29,17)],'#dfd2bc')
c.r(21,23,2,1,'#57394c');c.r(26,23,2,1,'#57394c');c.r(24,28,3,1,'#9e6263');c.r(23,26,2,1,'#bd8277')
c.r(23,33,2,2,'gold');c.r(24,36,1,4,'gold');c.l([(17,38),(20,42),(18,48)],'#ba7a7d');c.l([(28,40),(30,45),(30,48)],'#352443')
c.poly([(29,49),(31,38),(36,32),(44,32),(49,37),(53,49)],'#2a3040')
c.poly([(37,34),(42,34),(46,43),(46,49),(34,49)],'#d8d4bd')
c.poly([(37,33),(40,39),(43,33),(45,36),(40,43),(35,36)],'#ece4cc')
c.e(34,14,14,19,'#49333b');c.e(36,18,10,14,'#c68e76')
c.poly([(34,20),(34,15),(38,12),(45,13),(49,18),(46,21),(44,17),(41,17),(38,19)],'#5c4b4c')
c.l([(35,17),(38,14),(44,14),(47,18)],'#b4aaa1')
c.r(38,23,2,1,'#4a3543');c.r(43,23,2,1,'#4a3543');c.r(40,28,3,1,'#8c5157');c.l([(38,43),(38,47),(36,49)],'#a5b0a4');c.l([(44,42),(44,47),(46,49)],'#a5b0a4')
c.poly([(30,45),(34,43),(37,44),(38,46),(34,47),(32,47)],'#c68e76')
c.poly([(23,46),(27,44),(31,46),(33,47),(29,49),(24,48)],'#e2ab88')
c.r(7,52,50,5,'brown');c.text(9,52,'MAREN IONA','gold');c.save('manor-portrait')
# The gallery's actual model ore steamer, with visible winding wheel.
c=C(64,32,'brown');c.frame(0,0,64,32,'oak','honey')
c.r(4,3,56,22,'#375668');c.r(5,4,54,2,'#8aaba5');c.r(5,24,54,2,'#273d4c')
c.poly([(8,20),(54,20),(57,17),(56,22),(50,25),(15,25),(10,23)],'#2b2f45');c.r(13,21,40,2,'#c96554');c.r(14,23,38,1,'#ec9370')
c.r(14,16,36,4,'#bba477');c.r(20,11,13,5,'#dfd5b5');c.r(22,12,3,2,'#35485c');c.r(27,12,3,2,'#35485c')
c.r(36,7,4,10,'#945145');c.r(35,7,6,2,'#353b4d');c.r(44,14,7,3,'#806143')
c.r(10,9,1,11,'#e9c189');c.l([(10,9),(17,16)],'#bba477');c.r(51,9,1,10,'#e9c189');c.l([(51,9),(44,15)],'#bba477')
for x in (16,21,26,31,36,41,46):c.r(x,18,2,1,'#e5c79a')
c.e(49,23,9,7,'gold');c.e(51,25,5,3,'brown');c.r(53,25,1,3,'honey');c.r(51,26,5,1,'honey')
c.r(4,27,56,2,'honey');c.save('manor-steamer')
# Locked toy in the attic, no visible will before its native opening.
c=C(32,32,'brown');c.frame(0,0,32,32,'wood','honey');c.r(3,3,26,21,'#386c7d');c.r(4,4,24,1,'#a5ebd8');c.r(4,5,1,16,'#56bec1');c.r(27,5,1,16,'#56bec1')
c.poly([(4,17),(27,17),(29,14),(27,23),(8,23)],'#322d45');c.r(7,19,20,3,'#9e4d51')
c.r(8,13,17,4,'#c29e6e');c.r(12,9,9,4,'#d8c2a2');c.r(14,10,3,2,'#554665')
c.r(22,6,3,8,'#b85f4a');c.r(21,6,5,1,'#2a2638')
c.r(5,24,22,5,'wood');c.r(11,24,11,5,'honey');c.r(13,25,7,3,'brown')
c.r(13,24,7,5,'gold');c.r(15,25,3,3,'brown');c.r(16,25,1,1,'cream');c.save('manor-toy')
# Intake controls are actual break, outlet and bypass mechanisms, not three
# copies of a number. Both status art variants retain their original footprint.
for kind,name in enumerate(('DRILL','OUTLET','BYPASS'),1):
 for done in (False,True):
  c=C(32,32);c.frame(0,0,32,32,'steel','light')
  lamp='mint' if done else 'gold'
  c.r(3,3,26,7,'shadow');c.text(4,4,name,'cream')
  c.frame(3,12,18,16,'shadow','steel2')
  if kind==1:
   c.r(6,15,11,8,'ink');c.r(8,15,8,2,'redhi' if not done else 'teal')
   c.r(10,17,3,5,'steel2');c.r(8,20 if done else 14,8,4,lamp);c.r(8,20 if done else 14,8,1,'cream')
  elif kind==2:
   c.r(5,19,14,4,'teal');c.r(6,19,13,1,'cyan');c.e(8,14,9,9,'rust');c.e(10,16,5,5,'gold');c.r(12,15,1,7,'ink');c.r(9,18,7,1,'ink')
   c.r(6,24,12,1,'mint' if done else 'redhi')
  else:
   c.r(5,18,7,4,'teal');c.r(11,14,4,12,'teal');c.r(13,14,6,3,'cyan' if done else 'steel2');c.r(13,23,6,3,'steel2' if done else 'redhi')
   c.e(9,17,7,7,'ink');c.e(11,19,3,3,lamp)
  c.r(22,12,7,16,'teal' if done else 'red');c.text(22,14,str(kind),lamp,2);c.r(24,25,3,2,lamp)
  c.save(f'intake-{kind}-'+('on' if done else 'off'))
c=C(160,32);c.frame(0,0,160,32,'steel','steel2');c.r(4,3,152,26,'shadow')
c.text(7,4,'INTAKE','cream',2);c.text(65,6,'CONTROL SEQUENCE','mint')
c.l([(11,23),(11,20),(58,20),(58,23),(107,23),(107,20),(150,20)],'teal',2)
for i,n in enumerate(('1 DRILL','2 OUTLET','3 BYPASS')):
 x=7+i*52;c.r(x,13,39,10,'ink');c.text(x+3,15,n,'gold' if i==0 else 'mint')
 c.r(x+39,17,6,1,'cyan');c.poly([(x+45,15),(x+48,17),(x+45,19)],'cyan')
c.save('intake-board')
# Waterworks B1-B3. Each label describes the actual existing control event.
# Strong brass safety frames make the human-scale panel visible against rock.
def basin_panel(name,caption,kind,done):
 c=C(32,32);c.frame(0,0,32,32,'steel','honey')
 c.r(3,3,26,7,'shadow');c.text(3,4,caption,'gold')
 c.r(3,12,26,16,'ink'); lamp='mint' if done else 'redhi'
 if kind=='breaker':
  c.r(7,13,6,13,'steel2');c.r(9,14,2,10,'shadow')
  c.r(7,21 if done else 14,6,4,lamp);c.r(7,21 if done else 14,6,1,'cream')
  c.r(18,14,7,9,'steel');c.r(19,15,5,3,lamp);c.r(19,20,5,2,'light')
 elif kind=='wheel':
  c.r(0,17,32,6,'rust');c.r(0,18,32,2,'amber');c.r(4,18,24,1,'gold')
  c.e(5,11,22,20,'brown');c.e(6,12,20,18,'amber');c.e(8,13,16,16,'gold')
  c.e(9,14,14,14,'brown');c.e(11,16,10,10,'rust')
  c.r(15,13,2,15,'gold');c.r(9,20,14,2,'gold');c.e(12,17,8,8,'steel2')
  c.r(14,19,4,3,'cream');c.r(26,13,2,3,lamp)
 elif kind=='drain':
  c.r(7,13,10,13,'steel2');c.r(9,14,6,10,'teal');c.r(9,21 if done else 16,6,4,'cyan')
  c.l([(21,14),(25,14),(25,23),(18,23)],'honey',2)
  c.poly([(18,21),(18,25),(15,23)],'honey');c.r(22,15,2,5,lamp)
 elif kind=='winch':
  c.r(4,18,23,7,'rust');c.e(5,13,13,13,'honey');c.e(7,15,9,9,'brown');c.e(10,17,4,5,'gold')
  for y in (15,18,21):c.r(19,y,6,1,'light')
  c.l([(20,13),(25,13),(25,24)],'steel2');c.r(25,25,3,2,lamp)
 elif kind=='ladder':
  c.r(5,13,21,13,'teal');c.r(6,14,19,11,'cyan')
  for j in range(3): c.r(8+j*5,22-j*3,5,2,'steel');c.r(8+j*5,21-j*3,5,1,'cream')
  c.poly([(15,17),(18,16),(20,17),(18,19)],'gold');c.r(26,13,2,3,lamp)
 elif kind=='reeds':
  c.r(5,14,22,12,'teal');c.r(5,22,22,3,'cyan')
  for x,y in [(8,14),(12,17),(20,14),(24,16)]:
   c.l([(x,y),(x,y+9)],'gold');c.r(x-1,y,3,2,'amber')
  c.l([(14,22),(18,21),(20,22)],lamp,2)
 elif kind=='lake':
  c.r(5,14,20,12,'teal');c.l([(7,17),(13,17),(15,15),(21,15)],'cyan',2)
  c.l([(7,22),(13,22),(15,20),(22,20)],'mint' if done else 'steel2',2)
  c.poly([(20,13),(25,15),(20,17)],lamp);c.r(26,22,2,2,lamp)
 else:
  c.r(5,13,22,14,'teal');c.r(5,22,22,2,'cyan');c.r(14,12,4,16,'steel2')
  for y in (13,17,21,25):c.r(6,y,5,1,'cream');c.r(21,y,5,1,'cream')
  c.r(9,13 if done else 22,14,4,lamp);c.r(10,13 if done else 22,12,1,'cream')
  c.r(25,13,2,3,lamp)
 c.r(4,29,23,1,'steel2');c.r(4,29,7,1,lamp)
 c.save('basin-'+name+'-'+('on' if done else 'off'))
for n,caption,k in [('valve','VALVE','wheel'),('ecut','1 E CUT','breaker'),('wstart','W START','breaker'),('drain','3 DRAIN','drain'),('winch','4 WINCH','winch'),('west','WEST','wheel'),('east','E FISH','ladder'),('reeds','1 REEDS','reeds'),('lake','2 LAKE','lake'),('float-w','W FLOAT','float'),('float-e','E FLOAT','float')]:
 for done in (False,True):basin_panel(n,caption,k,done)
