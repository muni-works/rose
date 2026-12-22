# DC solve of high-current nets on true copper. dcr.py export.json [NET,..]
import json,sys,numpy as np
from PIL import Image,ImageDraw
from scipy.sparse import coo_matrix
from scipy.sparse.linalg import spsolve
from scipy.sparse.csgraph import connected_components
from concurrent.futures import ProcessPoolExecutor
D=json.load(open(sys.argv[1])); LN=['F.Cu','In1.Cu','In2.Cu','In3.Cu','In4.Cu','In5.Cu','In6.Cu','B.Cu']; G=float(sys.argv[3])
RS=[.00050]+[.00113]*6+[.00050]
P=[]
for n,j in((1,'J11'),(2,'J12'),(3,'J13'),(4,'J14'),(5,'J15')):
    P+=[(f'P{n}_SH',f'RS1{n}',f'Q1{n}',10),(f'P{n}_SRC',f'Q1{n}',f'Q2{n}',10),(f'P{n}_OUT',f'Q2{n}',j,10)]
P+=[('VIN_RAW','J1','F1',30),('VIN_F','F1','Q1',30),('VIN','Q1','RS1',30),('VIN_S','RS1','Q2',30)]
P+=[('VBUS48',q,f'RS1{n}',10) for q in('Q2','Q3') for n in range(1,6)]+[('VIN_S','RS1','Q3',30),('GND','J11','J1',10),('GND','J13','J1',10),('GND','J15','J1',10)]
def ras(polys,x0,y0,w,h):
    im=Image.new('1',(w,h)); d=ImageDraw.Draw(im); S=lambda q:[((a-x0)/G,(b-y0)/G) for a,b in q]
    for o,hs in polys:
        if len(o)<3: continue
        if hs:
            m=Image.new('1',(w,h)); e=ImageDraw.Draw(m); e.polygon(S(o),fill=1)
            for q in hs: e.polygon(S(q),fill=0)
            im.paste(1,(0,0),m)
        else: d.polygon(S(o),fill=1)
    return np.array(im)
def solve(a):
    net,s,t,I=a; it=[i for i in D['items'] if i['net']==net]
    if not it: return a,'no net'
    pts=[q for i in it for o,_ in i['polys'] for q in o]; x0=min(p[0] for p in pts)-.1; y0=min(p[1] for p in pts)-.1
    w=int((max(p[0] for p in pts)-x0)/G)+4; h=int((max(p[1] for p in pts)-y0)/G)+4
    L=sorted({LN.index(i['layer']) for i in it}); C={l:ras([p for i in it if i['layer']==LN[l] for p in i['polys']],x0,y0,w,h) for l in L}
    # thin tracks: polygon fill is slightly wide on a 0.05 grid; fine for a bottleneck screen
    idx={}; n=0
    for l in L: m=np.full((h,w),-1); k=int(C[l].sum()); m[C[l]]=np.arange(n,n+k); idx[l]=m; n+=k
    r,c,g=[],[],[]
    for l in L:
        m=idx[l]
        for A,B in((m[:,:-1],m[:,1:]),(m[:-1],m[1:])):
            k=(A>=0)&(B>=0); r.append(A[k]); c.append(B[k]); g.append(np.full(k.sum(),1/RS[l]))
    for hx,hy,rad,nn in D['holes']:
        if nn!=net: continue
        x,y=round((hx-x0)/G),round((hy-y0)/G); gb=np.pi*2*rad*.020/1.72e-5
        on=[l for l in L if 0<=y<h and 0<=x<w and idx[l][y,x]>=0]
        for u,v in zip(on,on[1:]): r.append([idx[u][y,x]]); c.append([idx[v][y,x]]); g.append([gb/(.2286*(v-u))])
    r,c,g=map(np.concatenate,(r,c,g)); r=r.astype(int); c=c.astype(int)
    def term(ref): 
        v=[]
        for i in it:
            if i['k']=='pad' and i['ref']==ref: v.append(idx[LN.index(i['layer'])][ras(i['polys'],x0,y0,w,h)&C[LN.index(i['layer'])]])
        return np.unique(np.concatenate(v)) if v else np.array([],int)
    A,B=term(s),term(t)
    if not len(A) or not len(B): return a,'no pad'
    M=coo_matrix((np.r_[g,g],(np.r_[r,c],np.r_[c,r])),(n,n)).tocsr(); _,cc=connected_components(M)
    if not set(cc[A])&set(cc[B]): return a,'OPEN'
    key=np.arange(n)
    for q in ('Q1','Q2','Q3'):
        X=term(q) if net=='VIN_S' else []
        if len(X): key[X]=X[0]
    key[A]=key[A[0]]; key[B]=key[B[0]]; keep=np.isin(cc,list(set(cc[A])&set(cc[B]))); keep[A]=keep[B]=True
    k=keep[r]&keep[c]; r,c,g=key[r[k]],key[c[k]],g[k]; u,inv=np.unique(np.r_[r,c,A[0],B[0]],return_inverse=True); m=len(u); q=len(r); r,c=inv[:q],inv[q:2*q]; a0,b0=inv[-2],inv[-1]
    W=coo_matrix((np.r_[g,g],(np.r_[r,c],np.r_[c,r])),(m,m)).tocsr(); W.setdiag(0); Lp=(-W).tolil(); Lp=(-W+coo_matrix((np.asarray(W.sum(1)).ravel(),(range(m),range(m))),(m,m))).tocsr()
    f=np.setdiff1d(np.arange(m),[b0]); rhs=np.zeros(m); rhs[a0]=I; V=np.zeros(m); V[f]=spsolve(Lp[f][:,f].tocsc(),rhs[f])
    cur=np.abs(V[r]-V[c])*g; pl=g>800; cur=np.where((g>800)&(g<2100),cur,0)/G; j=int(cur.argmax()); node=u[r[j]]
    for l in L:
        z=np.argwhere(idx[l]==node)
        if len(z): loc='%s@%.1f,%.1f'%(LN[l],x0+z[0][1]*G,y0+z[0][0]*G)
    p99=np.sort(cur)[-40:].min()
    return a,'R=%.2f mR  P=%.2f W  peak %.0f A/mm at %s'%(V[a0]/I*1e3,V[a0]*I,p99,loc)
if __name__=='__main__':
    for p in P:
        if p[0] in sys.argv[2].split(','):
            a,r=solve(p); print('%-8s %-5s->%-5s %2dA  %s'%(*a,r),flush=True)
