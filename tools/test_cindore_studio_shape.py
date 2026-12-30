"""Source regression for Cindore's actual exported studio GLB, no Blender/GPU."""
import json
import struct
import unittest
from pathlib import Path


class CindoreSlagFigure(unittest.TestCase):
    def test_cindore_retains_tapered_angular_slag_and_original_performance(self):
        root = Path(__file__).resolve().parents[1]
        data = (root/'crates/crystal-voxel-view/models/northstar_figures/cindore.glb').read_bytes()
        self.assertEqual(data[:4], b'glTF')
        size = struct.unpack_from('<I', data, 12)[0]
        gltf = json.loads(data[20:20+size]); blob = data[28+size:]

        def accessor(i):
            a = gltf['accessors'][i]; view = gltf['bufferViews'][a['bufferView']]
            dim = {'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4}[a['type']]
            fmt = struct.Struct('<'+{5126:'f',5123:'H',5125:'I',5121:'B'}[a['componentType']]*dim)
            offset = view.get('byteOffset',0)+a.get('byteOffset',0)
            stride = view.get('byteStride',fmt.size)
            values = [fmt.unpack_from(blob,offset+j*stride) for j in range(a['count'])]
            if a.get('normalized'):
                scale = {5123:65535,5121:255}[a['componentType']]
                values = [tuple(v/scale for v in row) for row in values]
            return values

        primitive = gltf['meshes'][0]['primitives'][0]; attrs = primitive['attributes']
        pos = accessor(attrs['POSITION']); color = accessor(attrs['COLOR_0'])
        w = accessor(attrs['WEIGHTS_0']); j = accessor(attrs['JOINTS_0'])
        ids = accessor(primitive['indices'])
        self.assertLessEqual(len(pos),20_000); self.assertLessEqual(len(ids),120_000)
        self.assertTrue(all(abs(sum(v)-1)<1e-5 for v in w))
        self.assertTrue(all(max(v)<15 for v in j)); self.assertTrue(all(0<=v[0]<len(pos) for v in ids))
        skin = gltf['skins'][0]; self.assertEqual(len(skin['joints']),15)
        self.assertEqual(len(skin['extras']['parts']),28)
        self.assertEqual([(a['name'],len(a['channels'])) for a in gltf['animations']],
                         [('idle',12),('travel',13),('attack',16),('hit',15)])
        low = min(v[1] for v in pos); height = max(v[1] for v in pos)-low
        unit = [(x/height,(y-low)/height,z/height) for x,y,z in pos]
        def width(a,b):
            xs = [x for x,y,z in unit if a<=y<=b]
            return max(xs)-min(xs)
        # Original packed sprite: compact braced base, rapidly converging
        # angular slag stack. The first sculpt retained a wide middle band
        # of 1.344 and .594 at the upper band; the second correction must
        # improve both while protecting the true low foot-bearing stance.
        self.assertLess(width(.75,.88),.45)
        self.assertTrue(1.03<width(.35,.55)<1.18)
        self.assertTrue(.75<width(0.,.05)<.81)
        self.assertTrue(.77<width(.05,.15)<.83)
        self.assertGreater(width(.35,.55),width(.55,.70))
        self.assertGreater(width(.55,.70),width(.75,.88))
        parts=[];off=0
        for part in skin['extras']['parts']:
            n=part['vertices'];parts.append(unit[off:off+n]);off+=n
        def part_width(i):
            v=parts[i];return max(p[0] for p in v)-min(p[0] for p in v)
        # Real original black-glass and two white-hot lenses, not camera
        # zoom or painted eye masks. Source face keeps the same controls.
        self.assertLess(part_width(1),.42)
        self.assertTrue(.10<part_width(2)<.14)
        self.assertTrue(.10<part_width(5)<.14)
        # Broad charcoal/gray cleavage facets must not regress to the old
        # uniform dark blob. Measure cool rock pigment, not the orange flare.
        grey = sorted(sum(c[:3])/3 for c in color if max(c[:3])-min(c[:3])<.08 and .01<max(c[:3])<.4)
        self.assertGreater(grey[int(.9*len(grey))]-grey[int(.1*len(grey))],.10)

if __name__ == '__main__':
    unittest.main()
