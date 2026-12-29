"""Tumbled river stone courses shared by indoor fireplaces."""

def flag(b,x0,x1,y,z0,z1,tone,rock,r):
    w=(x1-x0)*.481
    h=(z1-z0)*.486
    x=x0+.5*(x1-x0)
    z=z0+.5*(z1-z0)
    rx=min(w,h)
    ink=rock[tone]
    front=y+r.uniform(-.183,.21)
    points=[(-w+rx*r.uniform(.21,.4),-h),(w-rx*.424,-h+.037),
            (w,-h+rx*r.uniform(.16,.46)),(w-.041,h-rx*r.uniform(.16,.42)),
            (w-rx*.434,h),(-w+rx*r.uniform(.21,.67),h-.066),
            (-w,h-rx*r.uniform(.22,.51)),(-w+.018,-h+rx*r.uniform(.29,.58))]
    for j,(t,cut) in enumerate([(front+1.88,.921),(front+.35,1.),(front,.834)]):
        loop=b.verts((x+dx*cut,t+(r.uniform(-.083,.117) if j==2 else 0),z+dz*cut) for dx,dz in points)
        if not j:
            b.face(loop[::-1],rock[2])
        else:
            b.connect(last,loop,rock[tone-1] if j==1 else rock[tone])
        last=loop
    b.face(last,ink)
