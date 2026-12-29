"""Map cases, specimen benches and field equipment for Minnesota survey offices."""
from math import cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_art import bead, ray
from northstar_housewares import X,Y,Z


def bench(b,w,d,h,*,ink=None,top=None,wood=None,drawers=2,count=None):
    c=b.c
    ink=ink or c.teal
    top=top or c.ivory
    wood=wood or c.ash
    b.eased((0,0,.796),(w-3.45,d-3.91,1.53),1.332,c.iron[2])
    b.eased((0,0,1.135),(w-2.961,d-3.487,.42),1.263,ink[4])
    b.eased((0,0,(h-.28)/2),(w-2.11,d-4.55,h-2.978),1.282,ink[1])
    b.eased((0,0,1.732),(w-1.838,d-3.47,.85),1.056,ink[3])
    b.eased((0,0,h-1.276),(w-1.36,d-2.268,.618),1.241,c.gold[3])
    b.eased((0,0,h-.547),(w-.497,d-.578,1.094),1.17,top[5])
    b.eased((0,0,h-.853),(w-.44,d-.51,.237),1.189,top[3])
    for side in (-1,1):
        x=side*(w/2-1.743)
        b.eased((x,0,(h+.174)/2),(1.558,d-3.196,h-3.336),.688,ink[3])
        b.eased((x,-d/2+2.43,(h+.174)/2),(.924,1.684,h-3.418),.394,ink[5])
        for z in (2.343,h-1.998):
            b.bore((x,1.7-d/2,z),(x,1.334-d/2,z),.235,c.gold[4],8)
    cols=count or int(w/16)
    span=(w-5.525)/cols
    dy=(h-3.867)/max(1,drawers)
    if drawers<=0:
        return
    for col in range(cols):
        x=(col+.5-cols*.5)*span
        for row in range(drawers):
            z=2.193+(row+.5)*dy
            b.drawer(x,1.989-d/2,z,span-.33,dy-.24,wood,1 if span<17 else 2)
            if dy>4:
                for s in (-1,1):
                    x0=x+s*(span*.5-1.527)
                    b.front((x0,1.48-d/2,z-.064),(.658,.18,dy-2.137),.28,wood[4],n=2)


def frame(b,w,d,bottom,top,face,trim=None,split=False):
    c=b.c
    trim=trim or c.walnut
    y=d*.5-face
    z=.5*(bottom+top)
    height=top-bottom
    b.front((0,y+1.585,z),(w-.951,2.553,height+2.418),1.032,trim[2])
    b.front((0,y+.576,z),(w-2.35,.91,height+.831),.644,c.iron[1])
    for s in (-1,1):
        h=z+s*(height*.5+.705)
        b.front((0,y+.218,h),(w-.711,2.636,1.373),.423,trim[4])
        b.front((0,y-1.163,h+.146*s),(w-.855,.375,.429),.148,c.gold[4])
        x=(w/2-1.075)*s
        b.front((x,y+.29,z),(1.345,2.336,height+.481),.37,trim[3])
        b.box(x,y-.929,z,.347,.304,height+.436,c.gold[3])
        for v in (-1,1):
            b.bore((x,y-.941,z+v*height*.5),(x,y-1.332,z+v*height*.5),.443,c.gold[4],10)
    if split:
        b.front((0,y-.429,z),(.975,.981,height+.449),.278,trim[4])
        b.box(0,y-.944,z,.271,.166,height+.317,c.gold[4])


def pen(b,p,d,ink):
    q=Vector(p)
    axis=Vector(d)
    b.bore(q+axis*.079,q+axis*.88,.288,ink[3],8)
    b.bore(q+axis*.88,q+axis*.937,.313,b.c.gold[5],8)
    b.bore(q+axis*.937,q+axis,.286,ink[4],8)
    b.bore(q+axis*.081,q,.297,b.c.oak[6],8,.034)


def journal(b,x,y,z,r,angle=0,cover=None):
    c=b.c
    pos,turn=b.origin,b.rotation
    b.origin=pos+turn@Vector((x,y,z))
    b.rotation=turn@Matrix.Rotation(angle,3,'Z')@Matrix.Scale(r,3)
    cover=cover or c.walnut
    b.eased((0,0,.21),(14.045,12.062,.421),.479,cover[3])
    for s in (-1,1):
        q=Matrix.Rotation(-s*.086,3,'Y')
        b.eased((s*3.301,0,.764),(6.316,11.341,.776),.263,c.paper[3],turn=q)
        b.eased((s*3.301,0,1.172),(6.356,11.356,.145),.237,c.paper[6],turn=q)
        for i in range(6):
            width=[4.69,4.72,3.39,4.09,4.88,2.85][i]
            b.eased((s*3.315,3.91-i*1.516,1.267),(width,.242,.067),.103,
                    c.teal[2] if i else c.plum[3],n=2,turn=q)
    b.box(.36,-3.43,1.166,.505,6.963,.158,c.plum[4])
    b.origin,b.rotation=pos,turn


def inlay(b,rows,w,height,inks,y,z):
    for j,line in enumerate(rows):
        pos=0
        while pos<len(line):
            end=pos+1
            while end<len(line) and line[end]==line[pos]:
                end+=1
            x=w*(pos/len(line)-.5)
            t=w*(end/len(line)-.5)
            bottom=z+height*(1-(j+1)/len(rows))
            above=z+height*(1-j/len(rows))
            b.panel([(x,y,bottom),(t,y,bottom),(t,y,above),(x,y,above)],inks[int(line[pos])])
            pos=end


def study(source,studio,c,kind,x,y,z):
    # Stand in for the live atlas panel in an offline room study only.
    import json
    from northstar_art import ROOT
    from northstar_housewares import Joinery
    root=ROOT/"planning"/"minnesota"/"revisions"
    b=Joinery("Reference "+kind,c)
    paper=[c.paper[6],c.sky[5],c.teal[4],c.iron[1]]
    if kind in ("WallChart","Drafting"):
        bank="field-rooms.json" if kind=="WallChart" else "brainerd-station.json"
        tiles=json.loads((root/"rooms-v01"/bank).read_text(encoding="utf8"))["tiles"]
        a,bk=("rangerTableA","rangerTableB") if kind=="WallChart" else ("rangerChartL","rangerChartR")
        rows=[u+v for u,v in zip(tiles[a]["rows"],tiles[bk]["rows"])]
        if kind=="WallChart":
            inlay(b,rows,27.8,15.85,paper,11.86,11.2)
        else:
            b.rotation=Matrix.Rotation(-1.30036,3,"X")
            b.origin=Vector((0,-11.78,10.5))
            inlay(b,rows,27.8,23.617,paper,0,0)
    else:
        lab=json.loads((root/"echoes-v01"/"landmarks.json").read_text(encoding="utf8"))["motifs"]
        a=lab["receiver"]["pixels"]
        bk=lab["reading"]["pixels"]
        rows=[u+v for u,v in zip(a,bk)]
        if kind=="Readings":
            inlay(b,rows,28.4,8.7,paper,3.95,8)
        else:
            if kind=="ReceiverBay":
                rows=[u+v for u,v in zip(rows,lab["fieldwork"]["pixels"])]
            else:
                dial=json.loads((root/"winona-v01"/"field-station.json").read_text(encoding="utf8"))["motifs"]["level-dial"]
                rows=[u+v+w for u,v,w in zip(lab["morning-lake"]["pixels"],bk,dial["pixels"])]
            inlay(b,rows,60.4,14.2,paper,11.85,18.3)
    o=b.finish()
    o.location=(x,y,z)
    source.objects.unlink(o)
    studio.objects.link(o)
