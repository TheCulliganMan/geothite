from math import sin,cos,pi,sqrt,exp
from kettlurk_breaker import cubic,clamp,taper,unit,cross,dot,soft,body,replace,normals

# A single overhanging, aerated forward crest, with a narrow high crown
# behind the break. The original feet/neck/arm roots remain exact.
# The spilling tip actually reaches below the spectral eye band. The native
# translucent fringe samples a real forward vertex there, not the rear shelf.
LIP=[(-42,89.5,20),(-39,100,21),(-31,107.2,17),(-20,109.1,10),(-5,106.4,1),(10,100,-8),(27,92.5,-16),(43,82,-18)]

def plunging_crest(t,a):
    c=cubic(LIP,t);r=taper(t);u,f=cos(a),sin(a)
    tangent=unit(tuple(x-y for x,y in zip(cubic(LIP,min(1,t+.003)),cubic(LIP,max(0,t-.003)))))
    side=unit(cross(tangent,(0.,0.,1.)))
    thick=unit(cross(side,tangent))
    # Thin translucent-looking crest web, its upper foam fingers ride
    # the moving slope instead of stretching across it as a draped band.
    w=(4.1+1.8*sin(pi*t))*r
    d=(4.2+4.2*sin(pi*t*.78))*r
    # Narrow only the actual lip thickness, leaving the crest centerline,
    # pale water edge and closed taper/attachment ends intact.
    # Preserve native crest roll weights, which are keyed to vertex Y:
    # thin the horizontal component of the local normal, not its height.
    thin=1.-.30*sin(pi*clamp((t-.15)/.72))**2
    scallop=1.+.09*sin(8*pi*t+2.8*u)+.05*sin(13*pi*t+1.5*f)
    turn=(1.4*sin(2*pi*t)+.6)*r*u*u
    return tuple(c[k]+side[k]*soft(u,.74)*w*scallop+thick[k]*(soft(f,.76)*d*(1. if k==1 else thin)+turn) for k in range(3))

def surging_body(which,t,a):
    p=body(which,t,a)
    other=body(which,t,a+pi)
    c=[(x+y)*.5 for x,y in zip(p,other)]
    # Broaden the base as a low outgoing surge and taper the central
    # weight. A wave grows from its wash instead of a solid bulb.
    gate=clamp((t-.26)/.11)*clamp((.98-t)/.10)
    gain=1.+gate*(-.08*exp(-((t-.46)/.15)**2)+.17*exp(-((t-.77)/.13)**2))
    return c[0]+(p[0]-c[0])*gain,p[1],c[2]+(p[2]-c[2])*gain

def foam_ribbon(parent,lo,hi,angle,radius,t,a):
    # Surface-bearing coordinates on the rooted primary loft. The
    # visible whitewater is a raised broad shallow ribbon, not a pipe.
    angle_ring=round(angle/(2*pi)*20)*2*pi/20
    lo_ring=round(lo*38)/38;hi_ring=round(hi*38)/38
    def surface(q,v):
        return surging_body(parent,lo_ring+(hi_ring-lo_ring)*clamp(q),v)
    p=surface(t,angle_ring)
    tangent=unit(tuple(x-y for x,y in zip(surface(min(1,t+.004),angle_ring),surface(max(0,t-.004),angle_ring))))
    across=unit(tuple(x-y for x,y in zip(surface(t,angle_ring+.004),surface(t,angle_ring-.004))))
    normal=unit(cross(tangent,across))
    # The section broadens across the attached water, keeping the normal
    # distance tiny. A broken feather edge like aerated waterfall foam.
    if t==0. or t==1.:return p
    r=sin(pi*t)**.58
    whitewidth=radius*r*(.78+.22*sin(6*pi*t+.5)**2)
    halfdepth=.56*r
    u=cos(a);v=sin(a)
    return tuple(p[k]+across[k]*whitewidth*soft(u,.73)+normal[k]*halfdepth*v for k in range(3))

def enrich_kettlurk(parts):
    replace(parts[0],20,lambda t,a:surging_body(0,t,a))
    replace(parts[3],20,lambda t,a:surging_body(1,t,a))
    replace(parts[6],20,plunging_crest)
    # Pale crest edge brightens the deep clear body in a single readable
    # water-breaker line. Cyan bevel and dark underside keep depth.
    p=parts[6];count=1+(len(p['positions'])-2)//20
    weights=[]
    for j in range(count+1):
        t=j/count
        for k in range(1 if j in (0,count) else 20):
            a=2*pi*k/20
            # irregular high whitecap, subtle dark inner lip, not a hard
            # white band/beard. All native inks preserved.
            u,f=cos(a),sin(a)
            white=.26+.60*(.5+.5*cos(a+.34*sin(7*pi*t)))+.09*sin(11*pi*t+3*u)**2+.05*exp(-((t-.32)/.15)**2)
            dark=.04+.12*max(0.,-u)*(1.-white)
            if white+dark>.99:dark=.99-white
            weights.append([round(white,6),round(.99-white-dark,6),round(dark,6)])
    p['pigments']=weights
    # Retain the two existing water courses and original supports. Real
    # whitewater ribbons reach down their curved surface into the wash.
    for i,parent,lo,hi,a,r in [
        (1,0,.15,.91,1.25,2.55),(2,0,.24,.86,4.40,2.2),
        (4,1,.10,.91,1.88,2.35),(5,1,.19,.85,5.02,1.95),
    ]:
        replace(parts[i],10,lambda t,b,p=parent,l=lo,h=hi,a=a,r=r:foam_ribbon(p,l,h,a,r,t,b))
    for i,parent,lo,hi,a,r in [(45,1,.20,.80,4.10,.65),(46,0,.10,.44,4.13,.58)]:
        replace(parts[i],16,lambda t,b,p=parent,l=lo,h=hi,a=a,r=r:foam_ribbon(p,l,h,a,r,t,b))
    # Keep each actual pointed gaze and brow joint unchanged at its source
    # root and tip. Widen the middle outward to emerge from surrounding
    # water instead of a narrow slit hidden behind the faceted mask.
    for i,sign in [(10,-1),(11,-1),(12,-1),(13,1),(14,1),(15,1)]:
        p=parts[i];v=p['positions'];sides=14;count=(len(v)-2)//sides
        outward=(sign*cos(1.02),0.,sign*sin(1.02))
        points=[v[0][:]]
        for row in range(count):
            t=(row+1)/(count+1);a=1+row*sides;ring=v[a:a+sides]
            c=[sum(q[k]for q in ring)/sides for k in range(3)]
            width=sin(pi*t)**.58
            for q in ring:
                d=dot([q[k]-c[k] for k in range(3)],outward)
                # Thicken only the actual outer optical surface, same
                # inner contact, same end caps and genuine rig ownership.
                push=(.9 if i in (10,13) else 4.4 if i in (11,14) else 2.7)*width
                push*=clamp(d/(.38 if i in (11,14) else .27))
                if i in (10,11,13,14) and outward[0]>0:push=min(push,max(0.,(-.08-q[0])/outward[0]))
                new=[q[k]+outward[k]*push for k in range(3)]
                spread=(.12 if i in (10,13) else .35 if i in (11,14) else .18)*clamp(d/.10)*width
                new[1]=max(87.05,min(94.98,new[1]+spread*(q[1]-c[1])))
                points.append([round(x,6) for x in new])
        points.append(v[-1][:]);p['positions']=points;p['normals'],volume=normals(points,p['indices']);assert volume>0
    return parts
