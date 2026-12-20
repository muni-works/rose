import numpy as np, json, trimesh, glob
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage
from scipy.ndimage import gaussian_filter1d as g1
O='/private/tmp/claude-501/s/418375791096/scratchpad/'
s=2945/922
def J2z(p):
    f=glob.glob(O+'sil2/%s-skin-90/sil2-%s-puck-J2-*.stl'%(p,p))[0]; return float(trimesh.load(f).bounds.mean(0)[2])
def mask(p,kind):
    a=np.asarray(Image.open(O+'sil2/%s-%s-90/front.png'%(p,kind)))[:,:,3]>20
    zc=J2z(p); zcut=zc-52.0
    zrow=lambda z:int((462-z)*s)
    cut=zrow(zcut); a=a[:zrow(56)].copy(); a[cut:]=False
    xs=slice(int((762-85)*s),int((762+85)*s))
    for r in range(cut,a.shape[0]):
        z=462-r/s; a[r,xs]=a[int((462-(2*zc-z))*s),xs]
    a=a[:,::-1].T  # rows: x from -160 (row 0), cols: z from high? -> make cols = z - zc
    # after flip+T: row = (x+160)*s ; col = (462-z)*s
    return a, int((462-zc)*s)
def edges(a,c):
    n=a.shape[0]; L=np.full(n,np.nan); R=np.full(n,np.nan)
    for r in range(n):
        ix=np.where(a[r])[0]
        if len(ix): L[r]=(c-ix.min())/s; R[r]=(ix.max()-c)/s
    return L,R
res={}
for p,Lmm,jx in (('lymb',500,{'J4':300,'J6':500}),('max',500,{'J4':293,'J6':500}),('mini',361,{'J4':175})):
    sk,c=mask(p,'skin'); ba,_=mask(p,'bare')
    sL,sR=edges(sk,c); bL,bR=edges(ba,c)
    x=np.arange(sk.shape[0])/s-160
    arm=(~np.isnan(sL))
    M=3.0
    def tgt(b,cur):
        e=np.where(np.isnan(b),0,b+M)
        # the J2 drum: keep the current skin circle (the pitch seam is set by it)
        drum=(x>-80)&(x<75); e=np.where(drum,np.nan_to_num(cur),e)
        t=e.copy()
        for _ in range(60): t=np.maximum(g1(t,sigma=18*s),e)
        t=np.maximum(g1(t,sigma=6*s),e)
        t[~arm]=0; return t
    tL,tR=tgt(bL,sL),tgt(bR,sR)
    res[p]=dict(x=x.tolist(),sL=np.nan_to_num(sL).tolist(),sR=np.nan_to_num(sR).tolist(),bL=np.nan_to_num(bL).tolist(),bR=np.nan_to_num(bR).tolist(),tL=tL.tolist(),tR=tR.tolist(),L=Lmm,J=jx)
    A=lambda a,b:np.nansum(np.nan_to_num(a)+np.nan_to_num(b))/s
    print(p,'silhouette area cm2: skin %.0f  target %.0f  floor %.0f'%(A(sL,sR)/100,A(tL,tR)/100,A(bL,bR)/100))
    for f in (0.0,0.15,0.3,0.4,0.5,0.6,0.7,0.8,0.9,1.0):
        i=int((f*Lmm+160)*s); print('  %.2f  skin %5.1f  target %5.1f  floor %5.1f mm'%(f,sL[i]+sR[i],tL[i]+tR[i],np.nan_to_num(bL[i]+bR[i])))
json.dump(res,open(O+'sil/target.json','w'))
