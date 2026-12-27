"""Original seamless Brule River basalt PBR maps. No source photography."""
from pathlib import Path
import numpy as np
from PIL import Image
N=512
rng=np.random.default_rng(621)
def noise(h,w):
    # Periodic smooth value field, bicubic upsample and tiled wrap.
    src=rng.random((h,w))
    tile=np.tile(src,(3,3))
    out=np.asarray(Image.fromarray(tile.astype('float32')).resize((N*3,N*3),Image.Resampling.BICUBIC))
    return out[N:2*N,N:2*N]
coarse=noise(4,5)
beds=noise(18,5)
mid=noise(17,22)
grit=noise(87,88)
fine=noise(240,220)
# Inconsistent eroded layers, mineral grain, no paving outlines or
# repetitive separated flagstones. All fields periodize at the seam.
r=0.25*coarse+0.28*beds+0.19*mid+0.18*grit+0.10*fine
base=0.74+0.43*(r-0.5)+0.09*np.sin(beds*14)*coarse
rust=np.clip((beds-0.64)*1.7,0,0.25)*np.clip((mid-.40)*3,0,1)
rgb=np.stack([base+rust*.18,base-rust*.05,base-rust*.19],axis=-1)
height=0.35*beds+0.19*mid+.25*grit+.21*fine
dx=(np.roll(height,-1,1)-np.roll(height,1,1))*1.8
dy=(np.roll(height,-1,0)-np.roll(height,1,0))*1.8
normal=np.stack([-dx,-dy,np.ones_like(dx)],axis=-1)
normal/=np.linalg.norm(normal,axis=-1,keepdims=True)
rough=np.stack([np.ones_like(r)*.96,np.clip(.82+.24*r,0,1),np.zeros_like(r)],axis=-1)
out=Path('assets/terrain/battle')
for name,data in [('albedo',rgb),('normal',normal*.5+.5),('roughness',rough)]:
    Image.fromarray(np.uint8(np.clip(data,0,1)*255)).save(out/f'brule-basalt-{name}.png',optimize=True)
