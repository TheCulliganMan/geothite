"""Guard Furrowbank's real raised carapace and six original earth-rake blades."""
import json
import math
import statistics
import struct
import unittest
from pathlib import Path

class FurrowbankCarapaceFigure(unittest.TestCase):
    def test_furrowbank_keeps_layered_carapace_and_original_four_takes(self):
        root=Path(__file__).resolve().parents[1]
        data=(root/'crates/crystal-voxel-view/models/northstar_figures/furrowbank.glb').read_bytes()
        self.assertEqual(data[:4],b'glTF')
        size=struct.unpack_from('<I',data,12)[0]
        g=json.loads(data[20:20+size]);blob=data[28+size:]
        def accessor(i):
            a=g['accessors'][i];v=g['bufferViews'][a['bufferView']]
            dim={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4}[a['type']]
            ty={5126:'f',5123:'H',5125:'I',5121:'B'}[a['componentType']]
            fmt=struct.Struct('<'+ty*dim)
            off=v.get('byteOffset',0)+a.get('byteOffset',0)
            stride=v.get('byteStride',fmt.size)
            rows=[fmt.unpack_from(blob,off+j*stride) for j in range(a['count'])]
            if a.get('normalized'):
                scale={5123:65535,5121:255}[a['componentType']]
                rows=[tuple(v/scale for v in row) for row in rows]
            return rows
        primitive=g['meshes'][0]['primitives'][0];attrs=primitive['attributes']
        pos=accessor(attrs['POSITION']);joint=accessor(attrs['JOINTS_0']);weights=accessor(attrs['WEIGHTS_0']);tri=accessor(primitive['indices'])
        self.assertLessEqual(len(pos),20000);self.assertLessEqual(len(tri),120000)
        self.assertTrue(all(abs(sum(w)-1)<1e-5 for w in weights))
        self.assertTrue(all(max(j)<30 for j in joint))
        self.assertTrue(all(0<=i[0]<len(pos) for i in tri))
        skin=g['skins'][0];self.assertEqual(len(skin['joints']),30)
        parts=[];off=0
        for part in skin['extras']['parts']:
            n=part['vertices'];parts.append(pos[off:off+n]);off+=n
        self.assertEqual(len(parts),42)
        self.assertEqual([(a['name'],len(a['channels'])) for a in g['animations']],
                         [('idle',9),('travel',18),('attack',13),('hit',11)])
        # Original exporter order identifies actual Coffer geometry, not
        # material labels. Four transverse ridge crests interrupt the old
        # smooth ellipse and its painted stripes.
        shell=parts[21]
        lo=[min(v[i] for v in shell) for i in range(3)];hi=[max(v[i] for v in shell) for i in range(3)]
        center=[(a+b)/2 for a,b in zip(lo,hi)];half=[(b-a)/2 for a,b in zip(lo,hi)]
        radial=[]
        for v in shell:
            x,y,z=[(a-b)/h for a,b,h in zip(v,center,half)]
            theta=math.atan2(x,y)
            if y>.3 and abs(theta)<.8:
                s=-z+.13*(1-math.cos(theta))+.034*math.sin(3*theta)
                radial.append((s, math.hypot(x,y)))
        def ring(s):
            near=[r for t,r in radial if abs(t-s)<.055]
            self.assertGreater(len(near),10)
            return statistics.median(near)
        ridges=[ring(c)-.5*(ring(a)+ring(b)) for a,c,b in
                [(-.65,-.48,-.30),(-.30,-.13,.05),(.05,.225,.40),(.40,.55,.70)]]
        self.assertTrue(all(r>.08 for r in ridges),ridges)
        # Six similar long ivory spades are still real components with
        # roots reaching the original palms, and their sole contacts remain.
        for i in (8,9,10,18,19,20):
            v=parts[i];lo=[min(p[k] for p in v) for k in range(3)];hi=[max(p[k] for p in v) for k in range(3)]
            self.assertLess(lo[1],.006);self.assertGreater(hi[1],.27)
            self.assertGreater(hi[2]-lo[2],.29)
            self.assertLess(hi[0]-lo[0],.14)

if __name__=='__main__':unittest.main()
