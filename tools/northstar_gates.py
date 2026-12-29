"""Veneer displays, gauge needles and copper trim for the Minnesota crossing halls."""
from math import cos, pi, sin, tau
from mathutils import Vector

from northstar_art import bead
from northstar_housewares import X,Y,Z


def case(b,bed):
    """The exhibit is read from the north. Keep the south sight line low."""
    c=b.c
    for z,w,d,h,r,ink in (
        (.564,91.071,29.057,1.128,1.741,c.walnut[1]),
        (1.333,93.186,29.595,.815,1.827,c.gold[3]),
        (2.783,92.315,29.113,2.489,1.723,c.walnut[3]),
        (3.748,93.146,30.144,.456,1.779,c.walnut[2]),
        (4.154,94.415,31.204,.651,1.881,c.ash[4]),
        (4.488,93.684,30.697,.346,1.707,c.gold[4]),
        (4.648,92.886,29.829,.301,1.611,c.walnut[2]),
        (4.873,91.327,28.332,.241,1.451,bed)):
        b.eased((0,0,z),(w,d,h),r,ink)
    for sign in (-1,1):
        for j in range(6):
            x=15.042*(j-2.5)
            b.front((x,14.512*sign,2.623),(14.771,.425,1.898),.392,c.walnut[4])
            b.bore((x,14.629*sign,2.678),(x,14.847*sign,2.678),.242,c.gold[3],8)
        for side in (-1,1):
            x=sign*45.897
            y=side*14.056
            b.bore((x,y,4.505),(x,y,4.939),.743,c.gold[4],10)
            b.box(x,y,4.954,.741,.211,.076,c.gold[1],sign*side*.63)


def compass(b,x,y,z,r):
    c=b.c
    b.lathe((x,y,z),[(0,r,c.walnut[2]),(.18*r,r,c.gold[3]),(.225*r,.952*r,c.gold[5]),
            (.231*r,.867*r,c.walnut[2]),(.238*r,.841*r,c.ivory[5])],24)
    p=Vector((x,y,z+r*.327))
    for i in range(8):
        a=i*tau/8
        d=Vector((cos(a),sin(a),0))
        k=Vector((-sin(a),cos(a),0))
        tip=p+(d*(.802 if i%2==0 else .598)-Z*.071)*r
        for sign in (-1,1):
            left=p+((d+k*sign)*.166-Z*.066)*r
            if i==2:
                ink=c.red[2] if sign==1 else c.plum[4]
            else:
                ink=c.juniper[2] if sign==1 else c.teal[4]
            b.panel([p,tip,left] if sign==1 else [p,left,tip],ink)
    b.bore(p-Z*.254*r,p+Z*.064*r,r*.132,c.gold[4],11)


def miniature(b,p,scale,tint):
    c=b.c
    x,y,z=p
    b.bore((x,y,z),(x,y,z+scale*.494),.047*scale,c.walnut[3],7)
    for i,(h,w) in enumerate(((.159,.254),(.398,.217),(.618,.161))):
        if i==0:
            ink=c.juniper[2] if tint==0 else c.leaf[1]
        elif i==1:
            ink=c.juniper[3] if tint==0 else c.leaf[2]
        else:
            ink=c.juniper[4] if tint==0 else c.leaf[3]
        t=Vector((x,y,z+h*scale))
        b.lathe(t,[(0,w*scale,ink),(.063*scale,w*scale,ink),
                   (.417*scale,.009*scale,ink)],7,smooth=False)


def title(source,studio,c,station,p):
    """Use the actual 96px check-in sign in the Blender study. Runtime uses its atlas."""
    import json
    from northstar_art import ROOT, paint
    from northstar_fieldlab import inlay
    from northstar_housewares import Joinery
    bank=ROOT/"planning/minnesota/revisions/1227-landmarks"
    art=json.loads((bank/"room-art.json").read_text(encoding="utf8"))
    plan=next(v for v in json.loads((bank/"rooms.json").read_text(encoding="utf8")) if v["id"]==station)
    panels=[v.split("|") for v in plan["draw"][2:8]]
    colors=art["palettes"][panels[0][1]][0]
    inks=[paint(station+str(j),''.join(f'{v*255//31:02x}' for v in colors[j:j+3]))
          for j in range(0,12,3)]
    rows=[''.join(art["tiles"][name]["rows"][j] for name,_ in panels) for j in range(16)]
    b=Joinery("Name of checkpoint",c)
    inlay(b,rows,96,16,inks,-5.161,22.634)
    o=b.finish()
    o.location=p
    source.objects.unlink(o)
    studio.objects.link(o)
