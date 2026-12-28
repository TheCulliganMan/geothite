"""Review all city-bank source block identity and actual native Guide pigment
coverage. A complete raw match across a cell is evidence of unchanged source
art, not proof it needs replacement. Native custom paintings retain ownership."""
import cbor2,json,sys,collections,re,hashlib
from pathlib import Path
from PIL import Image,ImageDraw
out=Path(sys.argv[1]);native=Path(sys.argv[2]);pack=Path(sys.argv[3]);d=cbor2.loads(pack.read_bytes()[22:]);f=d['runtime_files']; inventory=json.loads((out/'city-bank-inventory.json').read_text());
report={};samples={}
for bank,blocks in inventory.items():
 mt=f[f'data/tilesets/{bank}_metatiles.bin'];gfx=f[f'gfx/tilesets/{bank}.2bpp'];
 def raw(g): return tuple((gfx[g*16+2*y]>>(7-x)&1)+2*(gfx[g*16+2*y+1]>>(7-x)&1) for y in range(8) for x in range(8))
 cache={g:raw(g) for g in set(mt)}; im={}
 for bid,r in blocks.items():
  if 'WALL' not in r['collision']:continue
  known=mt[int(bid,16)*16:(int(bid,16)+1)*16];scores=[]
  for m,bx,by in r['sites']:
   if m not in im:
    slug=re.sub(r'(?<!^)(?=[A-Z])','-',m[2:]).lower().replace('state-fairgrounds','fairgrounds');im[m]=Image.open(next(native.glob(slug+'-day-*.png'))).convert('RGB')
   img=im[m];pixels=img.load();matches=0
   if bx*32+32>img.width or by*32+32>img.height:continue
   for i,g in enumerate(known):
    pal={};st=cache[g];sx=bx*32+i%4*8;sy=by*32+i//4*8
    for k,z in enumerate(st):
     pigment=pixels[sx+k%8,sy+k//8]
     if z in pal and pal[z]!=pigment:break
     pal[z]=pigment
    else:matches+=1
   scores.append(matches)
   key=r['source_sha']; rec=report.setdefault(key,{'banks':set(),'ids':set(),'raw_full':0,'raw_12plus':0,'total':0,'collision':r['collision']});rec['banks'].add(bank);rec['ids'].add(bid);rec['total']+=1;rec['raw_full']+=matches==16;rec['raw_12plus']+=matches>=12
   if matches>=12 and (key not in samples or matches>samples[key][0]):samples[key]=(matches,img.crop((bx*32,by*32,bx*32+32,by*32+32)),m,bx,by)
result=[]
for key,rec in report.items():rec['banks']=sorted(rec['banks']);rec['ids']=sorted(rec['ids']);rec['source_sha']=key;result.append(rec)
result.sort(key=lambda r:r['raw_12plus'],reverse=True);(out/'native-city-source-coverage.json').write_text(json.dumps(result,indent=2));
interesting=[r for r in result if r['raw_12plus']>0][:90];sheet=Image.new('RGB',(1000,((len(interesting)+7)//8)*100),'#162331');draw=ImageDraw.Draw(sheet)
for i,r in enumerate(interesting):
 _,img,m,bx,by=samples[r['source_sha']];x=i%8*125;y=i//8*100;sheet.paste(img.resize((64,64),Image.Resampling.NEAREST),(x+3,y+4));draw.text((x+3,y+70),f'{"/".join(r["ids"][:3])} {r["raw_12plus"]}/{r["total"]}',fill='white');draw.text((x+3,y+83),m[2:14],fill='white')
sheet.save(out/'city-native-unchanged-family-contact.png');print('authored raw groups:',len(report),'actual source 12plus:',len(samples),'placement count:',sum(r['total'] for r in result),'full raw:',sum(r['raw_full'] for r in result));print([(r['ids'],r['raw_12plus'],r['total'],r['banks'][:2]) for r in interesting[:30]])
