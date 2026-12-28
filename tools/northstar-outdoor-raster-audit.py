#!/usr/bin/env python3
"""Audit actual native outdoor terrain across day/night and green/snow.

Historical source input vs later effective runtime must not be conflated. This
report records exact pixels/collision from native Guide capture; raw input
metatile/glyph shape is a *candidate* attribution only if role and extent agree.
It never declares a compatible silhouette to be approved/new art. Identical
winter pixels are evidence for review, not automatically a defect (e.g. roofs).
"""
import argparse
from collections import Counter, defaultdict
from functools import lru_cache
from hashlib import sha256
import importlib.util
import json
from pathlib import Path
import csv
from PIL import Image

PHASES = ('day', 'night', 'snow-day', 'snow-night')

@lru_cache(maxsize=32768)
def observe(glyph, rgba):
    """Return index fidelity and exact visible color/alpha evidence."""
    pixels = [rgba[i:i+4] for i in range(0, len(rgba), 4)]
    opaque = sum(p[3] == 255 for p in pixels)
    transparent = sum(p[3] == 0 for p in pixels)
    # Amber-dominant pixels are an objective discovery filter, not art review.
    warm = sum(p[3] == 255 and p[0] > p[1]+12 and p[1] > p[2]+12 for p in pixels)
    if opaque != 64:
        return 'partial_or_transparent', warm, transparent
    if glyph is None:
        return 'unattributed_effective_source', warm, transparent
    groups = defaultdict(set)
    for ink, rgb in zip(glyph, pixels):
        groups[ink].add(rgb)
    compatible = all(len(s)==1 for s in groups.values()) and len(set.union(*groups.values()))==len(groups)
    return ('native_mask_compatible' if compatible else 'repaint_overlay_animation_or_source_drift'),warm,transparent


def index_pattern(gfx, palette, tile):
    if tile >= len(palette):
        return None
    flags=palette[tile]
    slot=tile if not flags & 8 else (tile & 127)+len(gfx)//32
    art=gfx[slot*16:slot*16+16]
    if len(art)!=16:
        return None
    return bytes(((art[2*y]>>x)&1) | (((art[2*y+1]>>x)&1)<<1) for y in range(8) for x in range(7,-1,-1))


def read_input(pack):
    spec=importlib.util.spec_from_file_location('native_pack',Path(__file__).with_name('check-park-scenery-source.py'))
    module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    return module.load(pack)


def run(args):
    manifest=json.loads(args.manifest.read_text(encoding='utf-8'));capture=manifest['capture']
    pack_hash=sha256(args.pack.read_bytes()).hexdigest()
    if pack_hash!=capture['packSha256']:
        raise ValueError('capture and original input pack hashes differ')
    if args.expected_source and capture['source']!=args.expected_source:
        raise ValueError('unexpected capture source')
    source=read_input(args.pack);maps=source['data']['maps'];tilesets=source['data']['tilesets'];files=source['runtime_files']
    output=args.out;output.mkdir(parents=True,exist_ok=True)
    report={'captureSource':capture['source'],'originalPackSha256':pack_hash,'captureContentSha256':capture['contentSha256'],
            'note':'Raw original input phase is a candidate attribution only, not proof of newer effective source overlay. Native Guide role and raster evidence are exact.',
            'views':[],'totals':Counter()}
    ledger=defaultdict(Counter);examples=defaultdict(list);patterns={}
    for view in manifest['maps']:
        if not all(p in view for p in PHASES):continue
        print(view['id'],flush=True)
        images=[]
        for phase in PHASES:
            rec=view[phase];path=args.manifest.parent/rec['file']
            if sha256(path.read_bytes()).hexdigest()!=rec['sha256']:raise ValueError(f'bad terrain hash {path}')
            im=Image.open(path).convert('RGBA')
            if im.size!=(view['width']*16,view['height']*16):raise ValueError(f'bad dimensions {path}')
            images.append(im)
        stats=Counter();sections=[];covered=set()
        for section in view['sections']:
            name=section['map'];grid=json.loads((args.grid/(name+'.json')).read_text(encoding='utf-8'))
            w,h=section['width'],section['height']; ox,oy=section['x']*16,section['y']*16
            if (grid['width'],grid['height'])!=(w,h):raise ValueError(f'grid extent {name}')
            release=grid['release']
            if release['source']!=capture['source'] or release['packSha256']!=pack_hash or release['contentSha256']!=capture['contentSha256']:
                raise ValueError(f'grid identity {name}')
            m=maps.get(name);native=bool(m and (m['attributes']['width']*2,m['attributes']['height']*2)==(w,h))
            bank=m['attributes']['tileset_name'] if m else 'unattributed'
            if native:
                ts=tilesets[bank];layout=files.get(f'data/tilesets/{bank}_metatiles.bin',[]);gfx=files.get(f'gfx/tilesets/{bank}.2bpp',[]);pal=ts['palette_map']
            section_stats=Counter()
            for v in range(h*2):
                row=grid['rows'][v//2]
                for u in range(w*2):
                    role=grid['legend'][str(int(row[(u//2)*4:(u//2)*4+2],16))]
                    old_role=None;g=None;block=None;pattern=None
                    if native:
                        block=m['blocks'][v//4*(w//2)+u//4]; idx=block*16+(v%4)*4+u%4
                        if idx<len(layout):g=layout[idx]
                        r=ts['collision'].get(f'{block:02x}')
                        if r and len(r)==4:old_role=r[(v%4//2)*2+u%4//2]
                        if old_role==role and g is not None:
                            k=(bank,g)
                            if k not in patterns:patterns[k]=index_pattern(gfx,pal,g)
                            pattern=patterns[k]
                    attribution='original_input_role_match' if pattern is not None else 'effective_source_unattributed'
                    key=(bank, f'{g:02x}' if pattern is not None else '?', role,attribution)
                    out=ledger[key];out['uses']+=1
                    section_stats['uses']+=1;section_stats[attribution]+=1
                    if key not in examples or len(examples[key])<3:examples[key].append(f'{name}:{u},{v}')
                    x,y=ox+u*8,oy+v*8;covered.add((x,y))
                    raw=[im.crop((x,y,x+8,y+8)).tobytes() for im in images]
                    for phase,raster in zip(PHASES,raw):
                        kind,warm,transparent=observe(pattern,raster)
                        for c in (out,section_stats):
                            c[phase+'_'+kind]+=1
                            c[phase+'_warm_pixels']+=warm
                            c[phase+'_transparent_pixels']+=transparent
                        if phase=='snow-day' and warm>=32:
                            out['snow_day_warm_majority']+=1;section_stats['snow_day_warm_majority']+=1
                    if raw[0]==raw[2]:out['day_identical_green_snow']+=1;section_stats['day_identical_green_snow']+=1
                    if raw[1]==raw[3]:out['night_identical_green_snow']+=1;section_stats['night_identical_green_snow']+=1
                    if raw[0]==raw[2] and raw[1]==raw[3]:
                        out['both_identical_green_snow']+=1;section_stats['both_identical_green_snow']+=1
                        if pattern is not None and all(observe(pattern,r)[0]=='native_mask_compatible' for r in raw):
                            out['static_native_mask_compatible']+=1;section_stats['static_native_mask_compatible']+=1
            stats.update(section_stats);sections.append({'map':name,'bankOriginalInput':bank,'roleAttribution':dict(section_stats)})
        # Explicit composited transparent geometry is outside native section
        # bounds, never a tile family or evidence for a missing native source.
        margins=(view['width']*2)*(view['height']*2)-len(covered)
        stats['intentional_outside_section_glyph_positions']=margins
        report['totals'].update(stats);report['views'].append({'view':view['id'],'permanentWinter':view.get('permanentWinter',False),'stats':dict(stats),'sections':sections})
    metrics=sorted(set().union(*(c.keys() for c in ledger.values())))
    with (output/'outdoor-glyph-raster-ledger.csv').open('w',newline='',encoding='utf-8') as f:
        writer=csv.writer(f);writer.writerow(['original_bank','original_glyph','actual_role','attribution','sample_positions',*metrics])
        for key,c in sorted(ledger.items(),key=lambda r:(-r[1]['uses'],r[0])):
            writer.writerow([*key,';'.join(examples[key]),*(c[m] for m in metrics)])
    report['distinctBankGlyphRoleRows']=len(ledger)
    report['totals']=dict(report['totals'])
    (output/'outdoor-raster-receipt.json').write_text(json.dumps(report,indent=2),encoding='utf-8')
    print(json.dumps({'views':len(report['views']),'ledgerRows':len(ledger),'totals':report['totals']},indent=2))

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--manifest',type=Path,required=True);p.add_argument('--grid',type=Path,required=True);p.add_argument('--pack',type=Path,required=True);p.add_argument('--out',type=Path,required=True);p.add_argument('--expected-source');run(p.parse_args())
