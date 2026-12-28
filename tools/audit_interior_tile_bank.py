"""Read-only interior art inventory: CRYSTALPACK raw preimage + exact Guide pixels.

Usage: uv run --with cbor2 --with pillow python tools/audit_interior_tile_bank.py PACK GUIDE OUTPUT
The raw archive is not the materialized runtime. Source visual equivalence is
not "approved": native code owners and dynamic overlays still need review.
"""
from pathlib import Path
from collections import defaultdict,Counter
import argparse,csv,hashlib,io,json,math,re,struct
import cbor2
from PIL import Image,ImageDraw

ROOT=Path(__file__).resolve().parents[1]
ENV={'INDOOR','DUNGEON','CAVE','GATE','ENVIRONMENT_5'}
def digest(data):return hashlib.sha256(data).hexdigest()
def norm(n):return (n<<3)|(n>>2) if n<=31 else n
def readpack(path):
 b=path.read_bytes();assert b[:12]==b'CRYSTALPACK\0'
 version,length,checksum=struct.unpack('>HII',b[12:22]);assert version==13 and len(b[22:])==length
 h=2166136261
 for byte in memoryview(b)[22:]:h=((h^byte)*16777619)&0xffffffff
 assert h==checksum,'pack integrity'
 a=cbor2.loads(b[22:]);return a,digest(b)
def rawfile(pack,path):return bytes(pack['runtime_files'].get(path,[]))
def rawglyph(blob):
 assert len(blob)==16
 return bytes(((blob[y*2]>>(7-x))&1)|(((blob[y*2+1]>>(7-x))&1)<<1) for y in range(8) for x in range(8))
def canonical(seq):
 values=[];p=[]
 for n in seq:
  if n not in values:values.append(n)
  p.append(values.index(n))
 return bytes(p),tuple(values)
def rgbs(raw):
 return Image.frombytes('RGB',(8,8),raw)
def grayscale(idx):return bytes(v for n in idx for v in (255-85*n,)*3)
def put_sheet(entries,path,cols=12,rows=12):
 page=cols*rows;cell=(85,58)
 for n in range(0,len(entries),page):
  batch=entries[n:n+page];im=Image.new('RGB',(cols*cell[0],rows*cell[1]),(19,28,42));d=ImageDraw.Draw(im)
  for i,(raw,caption,detail,bg) in enumerate(batch):
   x=i%cols*cell[0];y=i//cols*cell[1]
   d.rectangle((x+1,y+1,x+cell[0]-2,y+cell[1]-2),outline=bg)
   im.paste(rgbs(raw).resize((32,32),Image.Resampling.NEAREST),(x+4,y+3))
   d.text((x+3,y+37),caption[:15],fill=(240,244,250))
   d.text((x+3,y+47),detail[:15],fill=(163,180,199))
  target=path.parent/(path.stem+f'-{n//page+1:03}'+path.suffix);im.save(target)
def source_art():
 # Authenticate against the source actually loaded by Collection::load, not
 # every historical JSON artifact in planning. Include explicit cabin file.
 src=(ROOT/'crates/crystal-assets/src/timber_interiors.rs').read_text()
 paths=[(ROOT/'crates/crystal-assets/src'/p).resolve() for p in re.findall(r'include_str!\(\s*"([^"]+\.json)"',src)]
 art={};palettes={};owners={}
 for p in paths:
  if not p.exists():continue
  obj=json.loads(p.read_text(encoding='utf-8'))
  for name,t in obj.get('tiles',{}).items():
   if not isinstance(t,dict) or not isinstance(t.get('rows'),list) or len(t['rows'])!=16:continue
   if len(t.get('inks',''))!=4:continue
   art[name]=t;owners[name]=str(p.relative_to(ROOT)).replace('\\','/')
  for name,pal in obj.get('palettes',{}).items():
   if isinstance(pal,list) and len(pal)==8 and all(isinstance(row,list) and len(row)==12 for row in pal):palettes[name]=pal
 # Canonical glyph pattern -> authored tile names, ink, original index order.
 patterns=defaultdict(list)
 for name,t in art.items():
  for q in range(4):
   idx=bytes(int(t['rows'][q//2*8+y][q%2*8+x]) for y in range(8) for x in range(8))
   key,order=canonical(idx)
   if len(order)>1:patterns[key].append((name,q,int(t['inks'][q]),order))
 # Unique real palette color tuples indexed by the used index order.
 palette_keys=defaultdict(set)
 for pal in palettes.values():
  for ink,colors in enumerate(pal):
   cols=tuple(tuple(norm(n) for n in colors[i:i+3]) for i in range(0,12,3))
   palette_keys[ink].add(cols)
 return art,palettes,owners,patterns,palette_keys
def map_scope(data,name):
 m=data['maps'].get(name)
 return bool(m and (name.startswith('Mn') or name in {'Pokecenter2F','TradeCenter','Colosseum','TimeCapsule','MobileBattleRoom','MobileTradeRoom'}) and m['attributes'].get('environment') in ENV)
def physical_address(count,logical,vram):
 # Exact renderer resolve_tileset_tile_index in bitmap_font.rs.
 if not count:return 0
 if vram==1 and count%2==0:
  candidate=(logical&127)+count//2
  if candidate<count:return candidate
 if vram==1:
  bank1=(logical&127)+128
  if bank1<count:return bank1
 if logical<count:return logical
 if logical>=128 and logical-128<count:return logical-128
 return 0

def physical_glyphs(pack,b):
 # Actual renderer uses PNG source pixels; the 2bpp payload is independently
 # compared for provenance. Transparent PNG source index 0 is always opaque
 # on BG, and only separately composed priority masks clear it.
 png=rawfile(pack,f'gfx/tilesets/{b}.png');blob=rawfile(pack,f'gfx/tilesets/{b}.2bpp')
 if not png:return [],[],[]
 im=Image.open(io.BytesIO(png)).convert('RGBA');assert im.width%8==im.height%8==0
 idx=[];alpha=[]
 for y in range(0,im.height,8):
  for x in range(0,im.width,8):
   pix=list(im.crop((x,y,x+8,y+8)).getdata())
   idx.append(bytes(0 if a==0 or r>=213 else 1 if r>=128 else 2 if r>=43 else 3 for r,g,b,a in pix))
   alpha.append(sum(a==0 for r,g,b,a in pix))
 native=[rawglyph(blob[i:i+16]) for i in range(0,len(blob),16)] if blob and len(blob)%16==0 else []
 return idx,alpha,native

def meta_sheets(entries,path,cols=12,rows=12):
 page=cols*rows;cell=(84,83)
 for n in range(0,len(entries),page):
  im=Image.new('RGB',(cols*cell[0],rows*cell[1]),(19,28,42));d=ImageDraw.Draw(im)
  for i,(pix,title,detail,used) in enumerate(entries[n:n+page]):
   x=i%cols*cell[0];y=i//cols*cell[1]
   im.paste(pix.resize((64,64),Image.Resampling.NEAREST),(x+3,y+2))
   d.text((x+2,y+66),title[:15],fill=(238,244,249))
   d.text((x+2,y+75),detail[:15],fill=(163,180,199))
   d.rectangle((x+1,y+1,x+cell[0]-2,y+cell[1]-2),outline=(92,172,125) if used else (61,66,75))
  im.save(path.parent/(path.stem+f'-{n//page+1:03}'+path.suffix))

def collect_raw(pack,out):
 data=pack['data'];maps={k:v for k,v in data['maps'].items() if map_scope(data,k)}
 uses=defaultdict(lambda:defaultdict(Counter));roles=defaultdict(lambda:defaultdict(Counter))
 metauses=defaultdict(lambda:defaultdict(Counter));bankmaps=defaultdict(list);glyphs={};layouts={}
 for name,m in maps.items():
  b=m['attributes']['tileset_name'];bankmaps[b].append(name)
  layout=layouts.setdefault(b,rawfile(pack,f'data/tilesets/{b}_metatiles.bin'))
  collision=data['tilesets'][b]['collision']
  for block in m['blocks']:
   metauses[b][block][name]+=1
   for i,tile in enumerate(layout[block*16:block*16+16]):
    uses[b][tile][name]+=1
    role=collision.get(f'{block:02x}',[])
    if len(role)==4:roles[b][tile][role[(i//8)*2+(i%4)//2]]+=1
 def bank_art(b):
  if b not in glyphs:glyphs[b]=physical_glyphs(pack,b)
  return glyphs[b]
 raw_patterns=defaultdict(set)
 for b in bankmaps:
  idx,_,_=bank_art(b);pal=data['tilesets'][b]['palette_map']
  for i in uses[b]:
   if idx:
    address=physical_address(len(idx),i,(pal[i]>>3)&1 if i<len(pal) else 0)
    raw_patterns[canonical(idx[address])[0]].add((b,i))
 raw_ledger=[];physical_ledger=[];meta_ledger=[]
 raw_contact=out/'raw-bank-contact';raw_contact.mkdir()
 meta_contact=out/'raw-metatile-contact';meta_contact.mkdir()
 for b in sorted(bankmaps):
  idx,alpha,native=bank_art(b)
  collision=data['tilesets'][b]['collision'];pal=data['tilesets'][b]['palette_map']
  layout=layouts[b];rp=rawfile(pack,f'data/tilesets/{b}_repaint.json')
  donor,remap=json.loads(rp) if rp else (None,{})
  donor_layout=rawfile(pack,f'data/tilesets/{donor}_metatiles.bin') if donor else b''
  dg,_,_=bank_art(donor) if donor else ([],[],[])
  dp=data['tilesets'].get(donor,{}).get('palette_map',[]) if donor else []
  links=defaultdict(set)
  for block,source in remap.items():
   q=int(block);p=int(source)
   for t,u in zip(layout[q*16:q*16+16],donor_layout[p*16:p*16+16]):links[t].add(u)
  foreground=rawfile(pack,f'data/tilesets/{b}_foregrounds.json')
  fg=json.loads(foreground) if foreground else {}
  entries=[];metas=[];physical_users=defaultdict(list)
  logical_count=max(len(idx),len(pal),max(uses[b],default=-1)+1)
  for i in range(logical_count):
   consumers=uses[b].get(i,{})
   used=sum(consumers.values())
   if not idx:
    raw_ledger.append({'bank':b,'tile':i,'raw_uses':used,'raw_maps':len(consumers),
      'raw_map_uses':dict(consumers),'roles':dict(roles[b].get(i,{})),'classification':'missing_index_source'})
    continue
   pv=pal[i] if i<len(pal) else 0;vb=(pv>>3)&1;phys=physical_address(len(idx),i,vb);g=idx[phys]
   physical_users[phys].append((i,used));uniform=len(set(g))==1
   linked=sorted(links[i]);equal=[q for q in linked if dg and dg[physical_address(len(dg),q,(dp[q]>>3)&1 if q<len(dp) else 0)]==g]
   state='uniform_base' if uniform else 'identical_donor_glyph' if equal else 'changed_donor_glyph' if linked else 'no_donor_relation'
   row={'bank':b,'tile':i,'vram_bank':vb,'physical_index':phys,'raw_uses':used,'raw_maps':len(consumers),'roles':dict(roles[b].get(i,{})),
    'raw_map_uses':dict(consumers),'source':'native_png','raw_index_sha256':digest(g),'palette_slot':pv&7,'palette_byte':pv,
    'foreground_color_override':fg.get(str(i)) if isinstance(fg,dict) else None,
    'uniform_index':g[0] if uniform else None,'zero_mask_pixels':g.count(0),'source_png_transparent_pixels':alpha[phys],
    'native_2bpp_matches_png':phys<len(native) and native[phys]==g,'donor_bank':donor,'donor_tile_ids':linked,
    'equal_donor_tile_ids':equal,'classification':state}
   raw_ledger.append(row)
   entries.append((grayscale(g),f'{i:02x}>{phys:02x} x{used}',state[:15],(92,172,125) if used else (61,66,75)))
  for phys,g in enumerate(idx):
   aliases=physical_users.get(phys,[])
   physical_ledger.append({'bank':b,'physical_index':phys,'index_sha256':digest(g),'source':'native_png',
    'logical_aliases':[i for i,n in aliases],'active_logical_aliases':[i for i,n in aliases if n],
    'raw_uses':sum(n for i,n in aliases),'uniform_index':g[0] if len(set(g))==1 else None,
    'source_png_transparent_pixels':alpha[phys],'native_2bpp_matches_png':phys<len(native) and native[phys]==g})
  for key,coll in collision.items():
   i=int(key,16);counts=metauses[b].get(i,{})
   recipe=list(layout[i*16:i*16+16]);use=sum(counts.values())
   addresses=[physical_address(len(idx),t,(pal[t]>>3)&1 if t<len(pal) else 0) for t in recipe]
   meta_ledger.append({'bank':b,'metatile':key,'raw_uses':use,'raw_maps':len(counts),
    'raw_map_uses':dict(counts),'collision':coll,'raw_tile_ids':recipe,'physical_tile_ids':addresses,
    'donor_bank':donor,'donor_metatile':remap.get(str(i))})
   if idx and len(recipe)==16:
    im=Image.new('RGB',(32,32))
    for n,phys in enumerate(addresses):im.paste(rgbs(grayscale(idx[phys])),(n%4*8,n//4*8))
    metas.append((im,f'{key} x{use}','/'.join(x[:2] for x in coll),use))
  if entries:put_sheet(entries,raw_contact/f'{b}.png',16,16)
  if metas:meta_sheets(metas,meta_contact/f'{b}.png')
 return maps,raw_ledger,physical_ledger,meta_ledger,raw_patterns
def guide_pixels(guide,maps,raw_patterns,src_patterns,source_palettes,source_owners,out):
 mf=guide/'manifest.json';manifest=json.loads(mf.read_text())
 visible={};mapcounts={};unknown_maps=[];hashes={}
 for view in manifest['maps']:
  for s in view['sections']:
   name=s['map']
   if not view.get('generatedRoom') and name not in maps:continue
   # All generated-room views are reviewed; newer absent archive identities
   # are explicitly declared not raw-preimage matched.
   if name not in maps:unknown_maps.append(name)
   phase_data={}
   for phase in ('day','night'):
    image=guide/view[phase]['file']
    if image not in hashes:
     actual=digest(image.read_bytes());assert actual==view[phase]['sha256'],f'image hash {image}'
     hashes[image]=actual
    im=Image.open(image).convert('RGBA')
    assert im.size==(view['width']*16,view['height']*16)
    x0=s['x']*16;y0=s['y']*16;w=s['width']*16;h=s['height']*16
    count=Counter();bank=maps.get(name,{}).get('attributes',{}).get('tileset_name')
    for y in range(0,h,8):
     for x in range(0,w,8):
      crop=im.crop((x0+x,y0+y,x0+x+8,y0+y+8));raw=crop.tobytes();key=digest(raw)
      if key not in visible:
       rgba=list(crop.getdata());alpha=[v[3] for v in rgba]
       cols=[v[:3] for v in rgba];pat,ordcol=canonical(cols)
       rawrefs=sorted(raw_patterns.get(pat,())) if 1<len(ordcol)<=4 else []
       authored=set()
       if 1<len(ordcol)<=4 and max(alpha)==min(alpha)==255:
        for title,q,ink,order in src_patterns.get(pat,()):
         if any(tuple(cols[i] for i in order)==ordcol for cols in source_palettes[ink]):
          authored.add((title,q,source_owners[title]))
       state=('transparent_image_void' if max(alpha)==0 else 'partial_alpha_image' if min(alpha)<255
              else 'uniform_opaque' if len(ordcol)==1 else 'authored_rgb_equivalent' if authored
              else 'raw_index_pattern_equivalent' if rawrefs else 'review_unmatched')
       visible[key]={'hash':key,'classification':state,'rgb':crop.convert('RGB').tobytes(),'raw_index_equivalent':rawrefs,
        'authored_equivalent':sorted(authored),'usage':Counter(),'examples':[]}
      v=visible[key];v['usage'][(name,phase,bank or 'UNKNOWN_EFFECTIVE_BANK')]+=1
      if len(v['examples'])<6:v['examples'].append([name,phase,x//8,y//8])
      count[v['classification']]+=1
    phase_data[phase]={'counts':dict(count),'size':[s['width'],s['height']],'raw_archive_bank':bank,'file':image.name}
   mapcounts[name]=phase_data
 # 8px exact RGB contact sheet; repeated palette variants are retained. The
 # complete visual ledger can be joined to effective bank data later.
 listrows=[]
 for key,v in sorted(visible.items(),key=lambda p:(-sum(p[1]['usage'].values()),p[0])):
  row={k:x for k,x in v.items() if k not in ('rgb','usage')}
  row['map_phase_bank_usage']=[{'map':m,'phase':p,'raw_bank':b,'count':n} for (m,p,b),n in sorted(v['usage'].items())]
  row['uses']=sum(v['usage'].values());row['maps']=len({m for m,p,b in v['usage']})
  listrows.append(row)
 for cls in sorted({v['classification'] for v in visible.values()}):
  entries=[]
  for row in listrows:
   if row['classification']!=cls:continue
   v=visible[row['hash']];entries.append((v['rgb'],f'{row["hash"][:7]} x{row["uses"]}',f'{row["maps"]} maps',(92,172,125) if cls=='authored_rgb_equivalent' else (205,160,76)))
  put_sheet(entries,out/'guide-glyph-contact'/f'{cls}.png',14,16)
 return {'guide_source':manifest['capture'].get('source'),'manifest_sha256':digest(mf.read_bytes()),'guide_maps':mapcounts,
  'guide_unknown_raw_map_names':sorted(set(unknown_maps)),'guide_glyphs':listrows,
  'guide_glyph_classifications':dict(Counter(v['classification'] for v in visible.values())),
  'guide_occurrences':dict(Counter({c:sum(sum(v['usage'].values()) for v in visible.values() if v['classification']==c) for c in {v['classification'] for v in visible.values()}}))}
def csvwrite(path,rows):
 names=sorted(set().union(*(r.keys() for r in rows))) if rows else []
 with path.open('w',newline='',encoding='utf-8') as f:
  w=csv.DictWriter(f,fieldnames=names);w.writeheader()
  for row in rows:w.writerow({k:json.dumps(v,sort_keys=True) if isinstance(v,(list,dict,tuple)) else v for k,v in row.items()})
def room_role(name,bank):
 # An explicit review grouping, not collision/ownership data. The raw or
 # effective native bank remains separately recorded for every placement.
 n=name.lower();b=bank.lower()
 if any(k in n for k in ('cave','rockcut','ironhaulage','ironsump','irondrill','ironventilation','ironpump','voyageursice','innerbasin','lampgallery')):return 'natural_geology_mine'
 if n.startswith('mnice') or n.startswith('mndepot') or ('boundary' in n and any(w in n for w in ('intake','crossing','landing','reservoir','works'))):return 'industrial_hideout'
 if any(k in n for k in ('devicelab','deviceworks','pulselab','mobilitylab','hatcherylab','workshop','millwright','graniteworks','stoneworks','lockworks','factory','foundry')):return 'laboratory_workshop'
 if 'clinic' in b or 'pokecenter' in n or 'fieldclinic' in n or 'hospital' in n:return 'medical_center'
 if any(k in n for k in ('gym','league','champion','battleclub','arena','colosseum')):return 'arena_league'
 if any(k in n for k in ('lighthouse','gatehouse','shoregate','forestgate','station','oredeck','orebridge','orehold','oremess')):return 'transport_landmark'
 if any(k in n for k in ('mart','department','shop','market','exchange','outfitter','tackle','bakery','cafe','store','restaurant')):return 'retail_hospitality'
 if any(k in n for k in ('library','archive','museum','campushall','capitol','exhibit','history','readinghall','quizpavilion','visitorcenter')):return 'civic_education'
 if any(k in n for k in ('home','house','cabin','flat','lodge','inn','duplex','shelter','hostel','hut','farm')):return 'residential'
 return 'other_review'
def rank_repeats(guide,out):
 ranked=defaultdict(list);families=defaultdict(lambda:defaultdict(lambda:{'maps':set(),'glyph_uses':0,'glyphs':set()}))
 for r in guide['guide_glyphs']:
  if r['classification'] in ('uniform_opaque','transparent_image_void','partial_alpha_image'):continue
  roles=defaultdict(lambda:Counter())
  for u in r['map_phase_bank_usage']:
   role=room_role(u['map'],u['raw_bank']);roles[role][u['map']]+=u['count']
  for role,counts in roles.items():
   names=sorted({q[0] for q in r['authored_equivalent']})
   row={'role':role,'visible_rgb_hash':r['hash'],'classification':r['classification'],
    'distinct_rooms':len(counts),'occurrences_day_and_night':sum(counts.values()),'rooms':dict(counts),
    'candidate_authored_tiles':names,'sample_coordinates':r['examples']}
   ranked[role].append(row)
   for tile in names:
    f=families[role][tile];f['maps'].update(counts);f['glyph_uses']+=sum(counts.values());f['glyphs'].add(r['hash'])
 rows=[];tops=[]
 for role,l in sorted(ranked.items()):
  l.sort(key=lambda row:(-row['distinct_rooms'],-row['occurrences_day_and_night'],row['visible_rgb_hash']))
  for i,r in enumerate(l,1):
   r['rank']=i;rows.append(r)
   if i<=100:tops.append(r)
 familyrows=[]
 for role,vals in sorted(families.items()):
  for tile,v in vals.items():
   familyrows.append({'role':role,'candidate_source_tile':tile,'distinct_rooms':len(v['maps']),
     'glyph_occurrences':v['glyph_uses'],'distinct_rgb_glyphs':len(v['glyphs']),'rooms':sorted(v['maps']),
     'disposition':'visual equivalence only; effective owner and quality approval need review'})
 familyrows.sort(key=lambda r:(r['role'],-r['distinct_rooms'],-r['glyph_occurrences'],r['candidate_source_tile']))
 csvwrite(out/'visible-repeat-rank-all-by-room-role.csv',rows);csvwrite(out/'visible-repeat-rank-top100-by-room-role.csv',tops)
 csvwrite(out/'candidate-authored-families-by-room-role.csv',familyrows)
def main():
 p=argparse.ArgumentParser();p.add_argument('pack',type=Path);p.add_argument('guide',type=Path);p.add_argument('output',type=Path);a=p.parse_args()
 a.output.mkdir(parents=True,exist_ok=False);(a.output/'guide-glyph-contact').mkdir()
 pack,sha=readpack(a.pack);art,pals,owners,patterns,pkeys=source_art()
 maps,tiles,physical,metas,rawpat=collect_raw(pack,a.output)
 guide=guide_pixels(a.guide,maps,rawpat,patterns,pkeys,owners,a.output)
 rank_repeats(guide,a.output)
 rawstats={'map_count':len(maps),'banks':len({r['bank'] for r in tiles}),'defined_tile_slots':len(tiles),
  'used_tile_slots':sum(r['raw_uses']>0 for r in tiles),'used_metatiles':sum(r['raw_uses']>0 for r in metas),'physical_tile_slots':len(physical),'active_physical_slots':sum(r['raw_uses']>0 for r in physical),
  'used_classes':dict(Counter(r['classification'] for r in tiles if r['raw_uses']>0)),
  'used_occurrences_by_class':{c:sum(r['raw_uses'] for r in tiles if r['classification']==c) for c in {r['classification'] for r in tiles}}}
 result={'schema':1,'pack_sha256':sha,'scope_note':'Raw baseline and authenticated earlier native Guide, not frozen effective runtime. RGB equivalence is visual only, not approval or source ownership. Uniform base slots may be purposeful; zero is transparent only in the priority mask. Foreground color overrides do not prove a runtime priority layer.',
  'raw_summary':rawstats,'raw_tiles':tiles,'raw_physical_tiles':physical,'raw_metatiles':metas,'known_current_source_art':{'tiles':len(art),'palettes':len(pals)},**guide}
 (a.output/'interior-tiles.json').write_text(json.dumps(result,separators=(',',':')),encoding='utf-8')
 csvwrite(a.output/'raw-bank-tile-usage.csv',tiles);csvwrite(a.output/'raw-bank-physical-usage.csv',physical);csvwrite(a.output/'raw-bank-metatile-usage.csv',metas)
 csvwrite(a.output/'guide-visible-glyph-usage.csv',guide['guide_glyphs'])
 summary={k:v for k,v in result.items() if k not in ('raw_tiles','raw_physical_tiles','raw_metatiles','guide_glyphs','guide_maps')}
 summary['guide_room_count']=len(guide['guide_maps']);(a.output/'summary.json').write_text(json.dumps(summary,indent=2),encoding='utf-8')
 print(json.dumps(summary,indent=2))
if __name__=='__main__':main()
