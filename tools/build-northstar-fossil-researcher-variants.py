"""Hand-authored regional researcher identities on accepted Northstar pose grids.
Only two specific visual banks are authored. The canonical trainer class and
battle data remain unchanged; regenerate source JSON, not a compiled pack.
"""
from copy import deepcopy
from pathlib import Path
import json

ROOT=Path(__file__).resolve().parents[1]
DIR=ROOT/'planning/minnesota/npcs/route-variety-v1'
BANK=json.loads((DIR/'wardrobes.json').read_text(encoding='utf-8'))
DIGITS='0123456789abcdefghijklmnopqrstuvwxyz'

def bank(stem):
    return deepcopy(next(w for w in BANK if w['id']=='mn_var_'+stem))

def recolor(palette, changes):
    for i,color in changes.items(): palette[i]=color

def overlay(rows,x,y,pattern):
    for dy,line in enumerate(pattern):
        a=list(rows[y+dy]);a[x:x+len(line)]=line;rows[y+dy]=''.join(a)

def translate(rows, y0, mapping):
    for y in range(y0,len(rows)):rows[y]=''.join(mapping.get(c,c) for c in rows[y])

def rgb555(rgb):
    r,g,b=bytes.fromhex(rgb[1:]);return (r>>3)|((g>>3)<<5)|((b>>3)<<10)

def native_grid(rows, palette, native):
    # The opaque source silhouette is preserved exactly in the four-ink fallback.
    # Source-color distance uses the original dark outline swatch, but the
    # compiled GBC fourth ink is mandatory black RGB555 zero.
    colors=[tuple(bytes.fromhex(c[1:])) for c in palette]
    fallback=[tuple(bytes.fromhex(c[1:])) for c in native]
    def ink(ch):
        if ch=='.':return ch
        rgb=colors[DIGITS.index(ch)]
        return str(min(range(1,4),key=lambda i:sum((a-b)**2 for a,b in zip(rgb,fallback[i]))))
    return [''.join(ink(c) for c in row) for row in rows]

def finish(w,stem,source,native):
    w['id']=stem;w['title']='FOSSIL RESEARCHER';w['visual_only']='MN_VAR_FOSSIL_RESEARCHER';w['source']=source
    w['portrait']['id']=stem;w['field']['id']=stem
    w['native']={'schema_version':1,'id':stem,'palette_rgb555':[32767,rgb555(native[1]),rgb555(native[2]),0],
      'battle_rows':native_grid(w['portrait']['battle_rows'],w['portrait']['palette'],native),
      'overworld_frames':[{'pose':f['pose'],'rows':native_grid(f['rows'],w['field']['palette'],native)} for f in w['field']['overworld_frames']]}
    return w

# Silver-haired senior woman: accepted notebook/evidence pose, dark bronze
# complexion, warm silver bob, independent glasses, slate field skirt and
# actual rounded ammonite held out where the botanical sprig used to be.
a=bank('botanist')
recolor(a['portrait']['palette'],{2:'#875239',3:'#bc895d',4:'#f2c78f',5:'#3c3944',6:'#a5a3a6',7:'#354952',8:'#607d88',9:'#a6b5b5',10:'#394650',11:'#526371',12:'#343b45',14:'#c8a26a',18:'#f0d5a1',19:'#77727c',22:'#8da2ab',23:'#605766',24:'#a46d47',25:'#e4ad7d'})
recolor(a['field']['palette'],{2:'#875239',3:'#bc895d',4:'#f2c78f',5:'#3c3944',6:'#a5a3a6',7:'#354952',8:'#607d88',9:'#a6b5b5',10:'#394650',11:'#526371',12:'#343b45',14:'#c8a26a'})
r=a['portrait']['battle_rows']
# Remove only the original sprig; retain the actual lifted hand and sleeve.
for y in range(5,18):r[y]=r[y][:40]+'.'*16
# A fossil outline, highlighted ochre edge, spiral rib and stone back.
overlay(r,40,6,[
 '....11111.......',
 '..11eeee111.....',
 '.1eeiieeee11....',
 '1eei1111eee1....',
 '1ei11dd11ee11...',
 '1ei1e11d1eee1...',
 '1ei1e1d11eee1...',
 '1ee1ee11eee1....',
 '.1ee111eeee1....',
 '..11eeee111.....',
 '...111111.......',
 '....11..........',
 '....1...........',
])
# Reconnect the stone clasp to the pre-existing hand (authored arm).
overlay(r,38,15,['111111','133311','133311','1111'])
a=finish(a,'mn_var_fossil_researcher_silver','Northstar Botanist original pose; hand-authored silver bob/bronze complexion, stone clasp, ammonite spiral and slate field research wardrobe (2026-12-27)', ['#ffffff','#e0c292','#74818b','#201b2d'])

# Younger dark-haired man: accepted agile cooltrainer stance, with darker
# warm skin and a sandstone field satchel/utility vest. Replace red pokeball
# with the specimen itself: a slate fragment with articulated trilobite ribs.
b=bank('cooltrainer_m_cedar')
recolor(b['portrait']['palette'],{5:'#302733',6:'#5a3941',8:'#332c39',9:'#493743',10:'#5d4140',11:'#84604e',13:'#394d59',14:'#573432',16:'#6e8688',17:'#7e9594',18:'#c9d4c3',20:'#75452e',21:'#905535',23:'#a36441',24:'#bc855c',25:'#ba8256',26:'#ba8256',27:'#9b8c72',28:'#ba8256',29:'#e7af77',30:'#b3a184',31:'#e7af77',34:'#60717a'})
recolor(b['field']['palette'],{2:'#302733',3:'#332c39',4:'#493743',5:'#75452e',6:'#e7af77',7:'#394d59',8:'#6e8688',9:'#c9d4c3',10:'#4c453b',11:'#b3a184',12:'#dfc39a',13:'#f1ddb6',14:'#a88758'})
r=b['portrait']['battle_rows']
# Actual hand remains at y15. The specimen is a fully outlined uneven rock,
# with central segmented fossil—not a blue or recolored ball.
overlay(r,7,7,[
 '....1111....',
 '..11rrrc1...',
 '.1rr111rc1..',
 '1rc1w1w1c1..',
 '1r1w1w1rc1..',
 '1r11w1rrc1..',
 '.1rr1rrc11..',
 '..111111....',
])
# Stone sits in the closed fingers; restore the original hand boundary.
overlay(r,11,14,['1ww11','1wrrm','1p11s'])
# Trousers and boots are separated from the steel-blue vest, not one tracksuit.
translate(r,31,{'d':'4','g':'c','8':'7','9':'b','h':'c','i':'j'})
# Small tan survey satchel with dark seam below shoulder strap, inside the
# original torso silhouette. A separate field-bank hip pocket mirrors it.
overlay(r,30,23,['111','1r1','1r1','111'])
for f in b['field']['overworld_frames']:
    rr=f['rows']; pose=f['pose']
    # Existing leg/arm contact poses remain unchanged; belt pocket on side
    # visible according to facing. Do not alter the outline or overwrite skin.
    y=11 if 'down' in pose or 'up' in pose else 12
    x=10 if 'down' in pose else (4 if 'up' in pose else 9)
    if rr[y][x] not in '.1':rr[y]=rr[y][:x]+'b'+rr[y][x+1:]
b=finish(b,'mn_var_fossil_researcher_copper','Northstar Cooltrainer male original stance; hand-authored dark hair and deep warm complexion, uncut slate trilobite in hand, sandstone survey satchel, workwear trouser separation (2026-12-27)', ['#ffffff','#d5b58b','#64757a','#201b2d'])

(DIR/'researcher-variants.json').write_text(json.dumps([a,b],indent=2)+'\n',encoding='utf-8')