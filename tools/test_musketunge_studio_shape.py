"""Regression for Musketunge's actual muscular pike and packed olive/silver palette."""
import json
import struct
import unittest
from pathlib import Path


class MusketungeArmoredPike(unittest.TestCase):
    def test_musketunge_has_deep_trunk_and_original_fin_motion_structure(self):
        root=Path(__file__).resolve().parents[1]
        data=(root/'crates/crystal-voxel-view/models/northstar_figures/musketunge.glb').read_bytes()
        self.assertEqual(data[:4],b'glTF')
        size=struct.unpack_from('<I',data,12)[0];g=json.loads(data[20:20+size]);blob=data[28+size:]
        def accessor(i):
            a=g['accessors'][i];v=g['bufferViews'][a['bufferView']]
            dim={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4}[a['type']]
            ty={5126:'f',5123:'H',5125:'I',5121:'B'}[a['componentType']]
            fmt=struct.Struct('<'+ty*dim);off=v.get('byteOffset',0)+a.get('byteOffset',0);stride=v.get('byteStride',fmt.size)
            rows=[fmt.unpack_from(blob,off+j*stride) for j in range(a['count'])]
            if a.get('normalized'):
                scale={5123:65535,5121:255}[a['componentType']]
                rows=[tuple(v/scale for v in row) for row in rows]
            return rows
        prim=g['meshes'][0]['primitives'][0];attrs=prim['attributes']
        pos=accessor(attrs['POSITION']);colors=accessor(attrs['COLOR_0'])
        joint=accessor(attrs['JOINTS_0']);weights=accessor(attrs['WEIGHTS_0']);tri=accessor(prim['indices'])
        self.assertLessEqual(len(pos),20000);self.assertLessEqual(len(tri),120000)
        self.assertTrue(all(abs(sum(w)-1)<1e-5 for w in weights))
        self.assertTrue(all(max(j)<145 for j in joint));self.assertTrue(all(0<=i[0]<len(pos) for i in tri))
        skin=g['skins'][0];self.assertEqual(len(skin['joints']),145)
        parts=[];off=0
        for part in skin['extras']['parts']:
            n=part['vertices'];parts.append(pos[off:off+n]);off+=n
        self.assertEqual(len(parts),36)
        self.assertEqual([(a['name'],len(a['channels'])) for a in g['animations']],
                         [('idle',143),('travel',144),('attack',146),('hit',144)])
        trunk=parts[0];skin_colors=colors[:len(trunk)]
        def span(v,k):return max(p[k] for p in v)-min(p[k] for p in v)
        # Broad muscular trunk and lowered, still genuine dorsal fin.
        self.assertGreater(span(trunk,0),.57);self.assertGreater(span(trunk,1),.73)
        self.assertLess(span(parts[32],1),.37)
        self.assertGreater(span(parts[32],1),.30)
        # The original actual packed main silver/olive pigments (not bright
        # cyan/purple placeholders), while the dark artificial source colors
        # for the still-real pressure chamber geometry are subdued.
        olive=sum(g>r>b for r,g,b,*_ in skin_colors)/len(skin_colors)
        saturated_blue=sum(b>1.60*r and b>1.30*g for r,g,b,*_ in skin_colors)/len(skin_colors)
        self.assertGreater(olive,.25);self.assertLess(saturated_blue,.01)

if __name__=='__main__':unittest.main()
