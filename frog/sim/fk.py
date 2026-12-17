import json, math, sys
import numpy as np
HX,YAB,YC,L=0.2787,0.052,0.1378,0.2
LEGS=[(1,1),(1,-1),(-1,1),(-1,-1)]
def Rx(a): c,s=math.cos(a),math.sin(a); return np.array([[1,0,0],[0,c,-s],[0,s,c]])
def Ry(a): c,s=math.cos(a),math.sin(a); return np.array([[c,0,s],[0,1,0],[-s,0,c]])
def Rz(a): c,s=math.cos(a),math.sin(a); return np.array([[c,-s,0],[s,c,0],[0,0,1]])
def paws(f):
    y,p,r=f['ypr']; R=Rz(y)@Ry(p)@Rx(r); P=np.array(f['pos']); out=[]
    for i,(xs,ys) in enumerate(LEGS):
        ab,h,k=f['q'][3*i:3*i+3]
        Ra=Rx(ys*ab); hp=np.array([xs*HX,ys*YAB,0])
        th=np.array([0,ys*(YC-YAB),0])
        kn=th+Ry(-h)@np.array([0,0,-L]); ft=kn+Ry(-h)@Ry(-k)@np.array([0,0,-L])
        out.append(P+R@(hp+Ra@ft))
    return out
d=json.load(open('out/traj.json'))
for f in d['frames'][int(sys.argv[1]):int(sys.argv[2]):int(sys.argv[3])]:
    print(f['t'], f['label'], ' '.join('(%.3f %.3f)'%(p[0],p[2]) for p in paws(f)))
