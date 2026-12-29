"""Guard Obelurk's actual narrow mineral orthocone and flattened paired fins."""
import json
import math
import struct
import unittest
from pathlib import Path


def thickness(points):
    n=len(points);mean=[sum(v[k] for v in points)/n for k in range(3)]
    cov=[[sum((v[i]-mean[i])*(v[j]-mean[j]) for v in points)/n for j in range(3)] for i in range(3)]
    # Symmetric Jacobi diagonalization for 3x3 covariance.
    for _ in range(18):
        i,j=max(((0,1),(0,2),(1,2)),key=lambda ij:abs(cov[ij[0]][ij[1]]))
        if abs(cov[i][j])<1e-12:break
        a,b,c=cov[i][i],cov[i][j],cov[j][j]
        theta=.5*math.atan2(2*b,c-a);sn=math.sin(theta);cs=math.cos(theta)
        for k in range(3):
            if k in (i,j):continue
            u,v=cov[i][k],cov[j][k]
            cov[i][k]=cov[k][i]=cs*u-sn*v
            cov[j][k]=cov[k][j]=sn*u+cs*v
        cov[i][i]=cs*cs*a-2*sn*cs*b+sn*sn*c
        cov[j][j]=sn*sn*a+2*sn*cs*b+cs*cs*c
        cov[i][j]=cov[j][i]=0.
    eig=sorted(cov[k][k] for k in range(3))
    return math.sqrt(eig[0]/eig[-1])


class ObelurkOrthoconeFigure(unittest.TestCase):
    def test_obelurk_has_narrow_mineral_cone_and_flattened_grasping_fins(self):
        root=Path(__file__).resolve().parents[1]
        data=(root/'crates/crystal-voxel-view/models/northstar_figures/obelurk.glb').read_bytes()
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
        pos=accessor(attrs['POSITION']);joint=accessor(attrs['JOINTS_0']);weights=accessor(attrs['WEIGHTS_0']);tri=accessor(prim['indices'])
        self.assertLessEqual(len(pos),20000);self.assertLessEqual(len(tri),120000)
        self.assertTrue(all(abs(sum(w)-1)<1e-5 for w in weights))
        self.assertTrue(all(max(j)<35 for j in joint))
        self.assertTrue(all(0<=i[0]<len(pos) for i in tri))
        skin=g['skins'][0];self.assertEqual(len(skin['joints']),35)
        parts=[];off=0
        for part in skin['extras']['parts']:
            n=part['vertices'];parts.append(pos[off:off+n]);off+=n
        self.assertEqual(len(parts),22)
        self.assertEqual([(a['name'],len(a['channels'])) for a in g['animations']],
                         [('idle',35),('travel',33),('attack',35),('hit',35)])
        # Actual original chamber parts 9,10,11: narrow cone sections,
        # progressively thinner toward the pointed tip.
        widths=[max(v[0] for v in parts[i])-min(v[0] for v in parts[i]) for i in (9,10,11)]
        self.assertLess(widths[0],.48);self.assertLess(widths[1],.36);self.assertLess(widths[2],.25)
        self.assertTrue(widths[0]>widths[1]>widths[2])
        for i in (15,20):
            self.assertLess(thickness(parts[i]),.23)
        # Existing six curl limbs continue to contact the standing floor.
        for i in (12,13,14,17,18,19):
            self.assertLess(min(v[1] for v in parts[i]),.003)
            self.assertGreater(max(v[1] for v in parts[i]),.38)

if __name__=='__main__':unittest.main()
