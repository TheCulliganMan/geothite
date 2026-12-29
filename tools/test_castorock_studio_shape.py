"""Source regression for Castorock's real four raised fossil armor courses."""
import json
import math
import statistics
import struct
import unittest
from pathlib import Path


class CastorockFossilFigure(unittest.TestCase):
    def test_castorock_keeps_raised_stone_ribs_and_original_four_takes(self):
        root=Path(__file__).resolve().parents[1]
        data=(root/'crates/crystal-voxel-view/models/northstar_figures/castorock.glb').read_bytes()
        self.assertEqual(data[:4],b'glTF')
        size=struct.unpack_from('<I',data,12)[0]
        gltf=json.loads(data[20:20+size]);blob=data[28+size:]

        def accessor(i):
            a=gltf['accessors'][i];v=gltf['bufferViews'][a['bufferView']]
            dim={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4}[a['type']]
            ty={5126:'f',5123:'H',5125:'I',5121:'B'}[a['componentType']]
            fmt=struct.Struct('<'+ty*dim)
            offset=v.get('byteOffset',0)+a.get('byteOffset',0)
            stride=v.get('byteStride',fmt.size)
            values=[fmt.unpack_from(blob,offset+j*stride)for j in range(a['count'])]
            if a.get('normalized'):
                scale={5123:65535,5121:255}[a['componentType']]
                values=[tuple(v/scale for v in row)for row in values]
            return values

        primitive=gltf['meshes'][0]['primitives'][0];attrs=primitive['attributes']
        p=accessor(attrs['POSITION']);color=accessor(attrs['COLOR_0'])
        w=accessor(attrs['WEIGHTS_0']);j=accessor(attrs['JOINTS_0']);tri=accessor(primitive['indices'])
        self.assertLessEqual(len(p),20_000);self.assertLessEqual(len(tri),120_000)
        self.assertTrue(all(abs(sum(v)-1)<1e-5 for v in w))
        self.assertTrue(all(max(v)<70 for v in j));self.assertTrue(all(0<=v[0]<len(p)for v in tri))
        skin=gltf['skins'][0];self.assertEqual(len(skin['joints']),70)
        parts=skin['extras']['parts'];self.assertEqual(len(parts),71)
        self.assertEqual([(a['name'],len(a['channels']))for a in gltf['animations']],
                         [('idle',18),('travel',64),('attack',68),('hit',68)])
        # Exporter preserves the authored collection order: Core, then the
        # four independently sculpted actual Rib surfaces. Check geometry,
        # not names painted into a material or a color-only approximation.
        offset=parts[0]['vertices']
        for rib in parts[1:5]:
            n=rib['vertices'];section=p[offset:offset+n];colors=color[offset:offset+n];offset+=n
            low=[min(v[k]for v in section)for k in range(3)]
            high=[max(v[k]for v in section)for k in range(3)]
            center=[(a+b)/2 for a,b in zip(low,high)];half=[(b-a)/2 for a,b in zip(low,high)]
            arch=[];margin=[]
            for v in section:
                q=[(a-b)/c for a,b,c in zip(v,center,half)]
                radius=math.hypot(q[0],q[1]);longitudinal=abs(q[2])
                if radius>.78 and longitudinal<.25:arch.append(radius)
                if radius>.78 and longitudinal>.75:margin.append(radius)
            # Each real arch's center is proud of its beveled course edge.
            # Two of the previously smooth striped ribs failed this guard.
            self.assertGreater(statistics.median(arch)-statistics.median(margin),.035)
            levels=sorted(sum(c[:3])/3 for c in colors)
            self.assertGreater(levels[int(.9*n)]-levels[int(.1*n)],.30)

if __name__=='__main__':
    unittest.main()
