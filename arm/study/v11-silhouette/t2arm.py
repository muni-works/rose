import numpy as np
from PIL import Image
from scipy import ndimage
P='/private/tmp/claude-501/-Users-cam-Developer-rose--claude-worktrees-rose-nerv-nogn-f80291/27166112-5d84-46cf-bb44-ac9dcf4b9480/images/3.png'
im=np.asarray(Image.open(P).convert('RGB')).astype(int)
bg=(im.min(2)>238)&(np.ptp(im,2)<10)
lab,_=ndimage.label(bg); edge=set(lab[0])|set(lab[-1])|set(lab[:,0])|set(lab[:,-1])
m=~np.isin(lab,[l for l in edge if l]); m=ndimage.binary_opening(m,iterations=2)
H,W=m.shape; print(H,W)
# print row runs for rows 200..720 every 10
def runs(r):
    d=np.diff(np.r_[0,r.astype(int),0]); return list(zip(np.where(d==1)[0],np.where(d==-1)[0]))
for y in range(200,720,10): print(y, runs(m[y]))
np.save('/private/tmp/claude-501/s/418375791096/scratchpad/sil/t2mask.npy',m)
