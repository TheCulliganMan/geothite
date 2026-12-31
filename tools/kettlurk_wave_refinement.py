"""Additional authored wave-only geometry revision. No rig or palette change.

The Blender generator and the independent compact draft exporter share this
postprocess. Existing root rings, height, luminous eye centers, part names,
joints, winding and vertex/pigment order are deliberately fixed.
"""
from math import sin, pi
from kettlurk_breaker import clamp, normals, replace
from kettlurk_crest_whitewater import surging_body, plunging_crest, foam_ribbon
from kettlurk_horizontal_wave import horizontal_vertex

L = (0.524, 0., 0.852)
F = (-0.8521080249399257, 0., 0.5233659463826233)

def _write(p, positions):
    n, volume = normals(positions, p["indices"])
    assert volume > 0, p["name"]
    p["positions"] = positions
    p["normals"] = n

def narrow_luminous_slits(parts):
    # The former widening retained the eye's optical position but made a
    # bright oval at the native 3/4 camera. Narrow each focus ring
    # vertically and stretch its tapered tips along the unchanged gaze
    # direction about the immutable eye centroid. The lateral depth and
    # existing dark socket/brow stay intact; tip positions intentionally move.
    for i in (11, 14):
        p = parts[i]
        assert p["name"] == "tiny pointed spectral gaze" and p["joint"] == "focus_0"
        v = p["positions"]
        sides = 14
        count = (len(v) - 2) // sides
        center = [sum(q[k] for q in v)/len(v) for k in range(3)]
        def lengthen(q):
            # Stretch along the existing gaze axis about the original eye
            # centroid. The narrower slit becomes a tapered blade, not
            # a smaller, vanishing point; its center/facing remain exact.
            d = sum((q[k]-center[k])*F[k] for k in range(3))
            return [round(q[k]+.28*d*F[k],6) for k in range(3)]
        out = [lengthen(v[0])]
        for row in range(count):
            t = (row + 1) / (count + 1)
            ring = v[1+row*sides:1+(row+1)*sides]
            y = sum(q[1] for q in ring) / sides
            factor = 1. - .28 * sin(pi*t)**.65
            out.extend([lengthen([q[0], round(y + factor*(q[1]-y), 6), q[2]]) for q in ring])
        out.append(lengthen(v[-1]))
        _write(p, out)

def spread_crown_tips(parts):
    # Existing swept and forked blades, not a new pair of ears. Move only
    # the distal crown in the actual lateral plane, leaving high/low datum,
    # curved rake, every root bearing and crest hinge unchanged.
    for i, sides, sign, distance in [(16,18,-1,5.),(17,16,-1,4.),
                                     (28,18,1,5.),(29,16,1,4.)]:
        p = parts[i]
        assert p["name"] in ("swept horn", "forked crown crest")
        v = p["positions"]
        count = (len(v) - 2) // sides
        out = [v[0][:]]
        def transform(q,t):
            gate = sin(.5*pi*clamp((t-.28)/.72))**2
            delta = sign*distance*gate
            return [round(q[0]+L[0]*delta,6), q[1], round(q[2]+L[2]*delta,6)]
        for row in range(count):
            t = (row+1)/(count+1)
            ring = v[1+row*sides:1+(row+1)*sides]
            out.extend([transform(q,t) for q in ring])
        out.append(transform(v[-1],1.))
        _write(p, out)

def apply_wave_refinement(parts):
    narrow_luminous_slits(parts)
    spread_crown_tips(parts)
    return parts

def rebuild_refined_geometry_from_previous(parts):
    """Exact independent reconstruction of changed lofts from the shared
    analytic source stages, without requiring Blender to run. The base
    generator follows the same operations, but also writes editable art.
    This is used only on the previous final compact JSON, not a prior draft.
    All original metadata, pigment arrays and triangle streams are retained.
    """
    for i,parent in [(0,0),(3,1)]:
        replace(parts[i],20,lambda t,a,p=parent:surging_body(p,t,a))
    replace(parts[6],20,plunging_crest)
    for i,parent,lo,hi,a,r in [
        (1,0,.15,.91,1.25,5.16),(2,0,.24,.86,4.40,5.64),
        (4,1,.10,.91,1.88,5.28),(5,1,.19,.85,5.02,4.32),
        (45,1,.20,.80,4.10,.65),(46,0,.10,.44,4.13,.58),
    ]:
        replace(parts[i],10 if i<6 else 16,
            lambda t,b,p=parent,l=lo,h=hi,x=a,w=r:foam_ribbon(p,l,h,x,w,t,b))
    for i in (0,1,2,3,4,5,45,46):
        p=parts[i]
        _write(p,[horizontal_vertex(v) for v in p["positions"]])
    return apply_wave_refinement(parts)
