#!/usr/bin/env python3
"""Offline audit of every Guide view, native room, outdoor metatile and glyph.

Raw pack fallback is explicitly NOT effective runtime attribution. For exact
materialized IDs/animation, supply native test export via --effective.
No game launch, network, build, third-party dependency, or asset mutation.
"""
import argparse, base64, collections as C, csv, hashlib, html, json, pathlib, struct, zlib

OUTDOOR = {'ROUTE','TOWN','FOREST','WATER'}
DONORS = ('johto','johto_modern','johto_modern_generated','kanto','forest','park')

def decode_pack(path):
    data=memoryview(path.read_bytes()); i=22
    def dec():
        nonlocal i
        x=data[i];i+=1;t=x>>5;n=x&31
        if 24<=n<28:
            l=1<<(n-24);n=int.from_bytes(data[i:i+l],'big');i+=l
        if t==0:return n
        if t==1:return -n-1
        if t in (2,3):
            v=data[i:i+n].tobytes();i+=n
            return v if t==2 else v.decode()
        if t==4:
            if x&31==31:
                a=[]
                while data[i]!=255:a.append(dec())
                i+=1;return a
            return [dec() for _ in range(n)]
        if t==5:
            if x&31==31:
                a={}
                while data[i]!=255:
                    k=dec();a[k]=dec()
                i+=1;return a
            return {dec():dec() for _ in range(n)}
        if t==6:return dec()
        if t==7:
            if n==20:return False
            if n==21:return True
            if n==22:return None
            if x&31 in (25,26,27):return struct.unpack({25:'>e',26:'>f',27:'>d'}[x&31],n.to_bytes(1<<( (x&31)-24),'big'))[0]
        raise ValueError((t,n,i))
    return dec()

def raw_data(pack):
    d=pack['data'];f=pack['runtime_files']
    maps={k:{'bank':m['attributes']['tileset_name'],'width':m['attributes']['width'], 'height':m['attributes']['height'],'environment':m['attributes']['environment'],'border':m['attributes']['border_block'],'blocks':m['blocks'],'connections':m['attributes']['connections']} for k,m in d['maps'].items()}
    def bytes_at(k): return bytes(f[k]) if k in f else None
    def json_at(k):
        b=bytes_at(k);return json.loads(b) if b else None
    banks={k:{'collision':v['collision'],'paletteMap':v['palette_map'],'layout':bytes_at(f'data/tilesets/{k}_metatiles.bin'),'glyphBitplanes':bytes_at(f'gfx/tilesets/{k}.2bpp'),'repaint':json_at(f'data/tilesets/{k}_repaint.json'),'foregrounds':json_at(f'data/tilesets/{k}_foregrounds.json'),'backgrounds':json_at(f'data/tilesets/{k}_backgrounds.json'),'animations':None} for k,v in d['tilesets'].items()}
    return maps,banks

def source_family(map_id,bank):
    # Conservative map-family coverage only; individual cells are NOT proven
    # painted by these programs unless an exact effective native trace exists.
    p=map_id[:5]; southern=False
    if p=='MnR01': southern=bank=='mn_outdoor_johto_stairs'
    elif p=='MnR02':southern=bank=='mn_prairie_kanto'
    elif p=='MnR04':southern=bank=='mn_river_park'
    elif p=='MnR15':southern=bank=='mn_shiner_narrows'
    elif p=='MnR16':southern=bank=='mn_prairie_headwaters'
    elif p=='MnR18' or map_id=='MnMilleLacs':southern=bank in ('mn_r18_shore','mn_headwaters')
    elif p=='MnR08':southern=bank in ('mn_winter_headwaters_stairs','mn_winter_headwaters','mn_headwaters_thaw')
    elif map_id=='MnDevilsKettle':southern=bank=='mn_north_shore'
    elif p in ('MnR03','MnR05','MnR06','MnR07') or map_id.startswith(('MnMississippiConfluence','MnMississippiUpstreamWoods')):
        southern=bank in ('mn_outdoor_headwaters_stairs','mn_headwaters') or (bank=='johto' and map_id.startswith('MnMississippi'))
    if southern:return 'world_art_south map-family eligible (cell guards still apply)'
    if p in ('MnR09','MnR10','MnR11','MnR12','MnR13','MnR19','MnR20'):
        return 'world_art_north mineral family only (not general terrain cover)'
    return 'no world_art_south/north map-family match; other compositor may still apply'

def png(rgb,width,height):
    def chunk(tag,b):return struct.pack('>I',len(b))+tag+b+struct.pack('>I',zlib.crc32(tag+b)&0xffffffff)
    scan=b''.join(b'\0'+rgb[i*width*3:(i+1)*width*3] for i in range(height))
    return b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',width,height,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(scan,9))+chunk(b'IEND',b'')

def glyph(bank,index):
    if bank.get('effectiveDayTiles') and index<len(bank['effectiveDayTiles']):
        t=bank['effectiveDayTiles'][index];return [tuple(t['palette'][v]) for v in t['indices']]
    bits=bank.get('glyphBitplanes')
    if bits is None or len(bits)<16*(index+1):return [(255,0,255)]*64
    src=bits[index*16:index*16+16]; colors=[255,170,85,0]
    return [(colors[((src[y*2]>>(7-x))&1)|(((src[y*2+1]>>(7-x))&1)<<1)],)*3 for y in range(8) for x in range(8)]

def block_image(bank,ids):
    pixels=[glyph(bank,x) for x in ids]; out=bytearray()
    for y in range(32):
        for x in range(32):out.extend(pixels[y//8*4+x//8][(y%8)*8+x%8])
    return png(out,32,32)

def write_csv(path,rows):
    if not rows:return
    with path.open('w',newline='',encoding='utf8') as fp:
        w=csv.DictWriter(fp,fieldnames=rows[0].keys());w.writeheader();w.writerows(rows)

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--pack',required=True,type=pathlib.Path);ap.add_argument('--guide',required=True,type=pathlib.Path)
    ap.add_argument('--effective',type=pathlib.Path);ap.add_argument('--output',required=True,type=pathlib.Path)
    args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
    pack=decode_pack(args.pack);raw_maps,raw_banks=raw_data(pack)
    if args.effective:
        e=json.loads(args.effective.read_text(encoding='utf8'));maps=e['maps'];banks=e['banks'];mode='effective-native-export'
        if e.get('packContent')!=pack['identity']['content_hash']:raise ValueError('effective source and raw archive content identity mismatch')
    else:maps,banks=raw_maps,raw_banks;mode='raw-hosted-baseline-not-effective'
    views={};rooms=C.defaultdict(list);guide_release=None
    for f in sorted((args.guide/'maps').glob('*.json')):
        v=json.loads(f.read_text(encoding='utf8'));guide_release=v['release'] if guide_release is None else guide_release
        if v['release']!=guide_release:raise ValueError('mixed Guide releases')
        views[v['id']]=[r['id'] for r in v['rooms']]
        for r in views[v['id']]:rooms[r].append(v['id'])
    if guide_release and guide_release['packSha256']!=hashlib.sha256(args.pack.read_bytes()).hexdigest():raise ValueError('Guide and archive checksum mismatch')
    donors=C.defaultdict(list)
    for bank in DONORS:
        b=raw_banks.get(bank,{}).get('glyphBitplanes')
        if b:
            for j in range(len(b)//16):donors[bytes(b[j*16:j*16+16])].append(f'{bank}:{j:02x}')
    meter={};glyphs={};coverage=[];bank_counts=C.Counter();errors=[];room_cells={}
    for room_id,view_ids in sorted(rooms.items()):
        m=maps.get(room_id)
        if not m:
            coverage.append({'room':room_id,'views':';'.join(view_ids),'environment':'unknown','bank':'','status':'missing from selected source','blocks':0,'collision_mismatch_quadrants':None});continue
        env=m['environment'];bank=m['bank'];w=m['width'];h=m['height'];b=m['blocks'];g=banks.get(bank)
        mismatch=None;actual_grid=args.guide/'grid'/f'{room_id}.json'
        if actual_grid.exists() and g:
            d=json.loads(actual_grid.read_text(encoding='utf8'));legend=d['legend'];ar=d['rows']
            if d['width']==w*2 and d['height']==h*2:
                mismatch=0
                for y in range(h):
                    for x in range(w):
                        c=g['collision'].get(f'{b[y*w+x]:02x}',[])
                        if len(c)!=4: mismatch+=4;continue
                        for dy in range(2):
                            for dx in range(2):
                                at=x*2+dx;role=legend.get(str(int(ar[y*2+dy][at*4:at*4+2],16)))
                                if role!=c[dy*2+dx]:mismatch+=1
        coverage.append({'room':room_id,'views':';'.join(view_ids),'environment':env,'bank':bank,'status':'effective-native' if args.effective else 'base archive; collision comparison only, IDs not established','blocks':len(b),'collision_mismatch_quadrants':mismatch})
        if env not in OUTDOOR:continue
        if g is None or g.get('layout') is None:errors.append(f'{room_id}: no outdoor layout {bank}');continue
        if len(b)!=w*h:errors.append(f'{room_id}: blocks {len(b)} vs {w*h}');continue
        bank_counts[bank]+=len(b);family=source_family(room_id,bank)
        layout=g['layout'];room_cells[room_id]={'views':view_ids,'bank':bank,'environment':env,'width':w,'height':h,'base_source_family':family,'counts':dict(C.Counter(f'{v:02x}' for v in b))}
        for i,block in enumerate(b):
            x=i%w;y=i//w;key=(bank,block);ids=layout[block*16:block*16+16];roles=g['collision'].get(f'{block:02x}',[])
            if len(ids)!=16 or len(roles)!=4:errors.append(f'{room_id}:{x},{y} {bank}:{block:02x} invalid layout/collision');continue
            repaint=g.get('repaint');declared=(repaint[1].get(str(block)) if isinstance(repaint,list) and len(repaint)==2 and isinstance(repaint[1],dict) else None)
            if key not in meter:meter[key]={'bank':bank,'metatile':f'{block:02x}','count':0,'collision':roles,'glyphs':list(ids),'repaint_donor_block':declared,'families':C.Counter(),'locations':C.defaultdict(list)}
            a=meter[key];a['count']+=1;a['families'][family]+=1;a['locations'][room_id].append([x,y])
            for j,gid in enumerate(ids):
                k=(bank,gid);bits=g.get('glyphBitplanes');sample=bytes(bits[gid*16:gid*16+16]) if bits is not None and len(bits)>=(gid+1)*16 else None
                role=roles[j//8*2+(j%4)//2];reg=g.get('animations');anim=reg.get(str(gid)) if reg is not None else None
                if k not in glyphs:
                    # Identical donor bits are a provenance lead, NOT evidence
                    # a final pixel was unrepainted (native compositor can alter).
                    glyphs[k]={'bank':bank,'glyph':f'{gid:02x}','count':0,'roles':C.Counter(),'metatiles':C.Counter(),'rooms':C.Counter(),'source_donor_bit_matches':donors.get(sample,[]) if sample else [],'palette_index':g['paletteMap'][gid] if gid<len(g['paletteMap']) else None,'native_animation':anim,'animation_status':'effective registration' if reg is not None else 'unknown in base archive','priorityFromRow':g['effectiveDayTiles'][gid]['priorityFromRow'] if gid<len(g.get('effectiveDayTiles',[])) else None}
                a=glyphs[k];a['count']+=1;a['roles'][role]+=1;a['metatiles'][f'{block:02x}']+=1;a['rooms'][room_id]+=1
    meters=sorted(meter.values(),key=lambda a:-a['count']);gs=sorted(glyphs.values(),key=lambda a:-a['count'])
    result={'schema':1,'mode':mode,'guideRelease':guide_release,'viewCount':len(views),'uniqueRooms':len(rooms),'views':views,'coverage':coverage,'outdoorRoomCount':len(room_cells),'outdoorBankCount':len(bank_counts),'blockPlacements':sum(bank_counts.values()),'glyphPlacements':sum(a['count'] for a in gs),'bankCounts':dict(bank_counts.most_common()),'outdoorRooms':room_cells,'metatiles':meters,'glyphs':gs,'errors':errors,'sourceCaution':'Bit-identical donor is not proof of unupgraded final pixels. Map-level compositor eligibility is not per-cell coverage. Raw mode is not effective IDs.'}
    (args.output/'ledger.json').write_text(json.dumps(result,separators=(',',':')),encoding='utf8')
    write_csv(args.output/'views-and-rooms.csv',coverage)
    write_csv(args.output/'outdoor-banks.csv',[{'bank':k,'metatile_placements':v,'used_metatiles':sum(a['bank']==k for a in meters),'used_glyphs':sum(a['bank']==k for a in gs)} for k,v in bank_counts.most_common()])
    write_csv(args.output/'outdoor-metatiles.csv',[{'bank':a['bank'],'metatile':a['metatile'],'count':a['count'],'collision':'|'.join(a['collision']),'glyphs':','.join(f'{x:02x}' for x in a['glyphs']),'repaint_donor_block':a['repaint_donor_block'],'rooms':len(a['locations']),'families':json.dumps(a['families'])} for a in meters])
    write_csv(args.output/'outdoor-glyphs.csv',[{'bank':a['bank'],'glyph':a['glyph'],'count':a['count'],'roles':json.dumps(a['roles']),'source_donor_bit_matches':'|'.join(a['source_donor_bit_matches']),'palette_index':a['palette_index'],'animation_status':a['animation_status'],'native_animation':json.dumps(a['native_animation']),'priorityFromRow':a['priorityFromRow'],'rooms':len(a['rooms'])} for a in gs])
    # Source contact sheet. Base archive has only indexed inks, deliberately
    # grayscale rather than inventing the live seasonal palette. Exact CPU
    # day art appears in color when the native exporter is supplied.
    shortlist=[a for a in meters if a['repaint_donor_block'] is None and any('no world_art_south/north' in k or 'mineral family only' in k for k in a['families'])][:48]
    h=60+((len(shortlist)+3)//4)*140;svg=[f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="1200" height="{h}"><rect width="100%" height="100%" fill="#101827"/><text x="20" y="24" fill="#eef2f5" font-size="18">Repeated outdoor source candidates — {mode}</text><text x="20" y="45" fill="#b3c0d0" font-size="12">Candidate list; not proof final compositor leaves these pixels unchanged</text>']
    for i,a in enumerate(shortlist):
        x=(i%4)*300+12;y=60+(i//4)*140;src=block_image(banks[a['bank']],a['glyphs']);u=base64.b64encode(src).decode()
        svg.append(f'<rect x="{x}" y="{y}" width="282" height="130" rx="5" fill="#1b293b"/><image x="{x+8}" y="{y+8}" width="96" height="96" style="image-rendering:pixelated" xlink:href="data:image/png;base64,{u}"/><text x="{x+112}" y="{y+22}" fill="#e6edf7" font-size="12">{html.escape(a["bank"][:27])}</text><text x="{x+112}" y="{y+42}" fill="#7ce2bd" font-size="16">0x{a["metatile"]} × {a["count"]}</text><text x="{x+112}" y="{y+62}" fill="#c5d0de" font-size="12">{html.escape("/".join(a["collision"])[:25])}</text><text x="{x+112}" y="{y+82}" fill="#c5d0de" font-size="12">{len(a["locations"])} rooms</text>')
    svg.append('</svg>');(args.output/'repeated-source-candidates.svg').write_text(''.join(svg),encoding='utf8')
    print(json.dumps({k:result[k] for k in ('mode','viewCount','uniqueRooms','outdoorRoomCount','outdoorBankCount','blockPlacements','glyphPlacements','errors')},indent=2))
if __name__=='__main__':main()
