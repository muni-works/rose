import fs from'fs';import{createRequire}from'module';const sharp=createRequire('/home/cam/tsfix/')('sharp')


const{base,oldneck,chest,cyl,W,D}=await import('/tmp/rose-hull.8p74/whole/base.mjs')
const box=(x0,x1,y0,y1,z0,z1)=>{const p=(i,j,k)=>[i?x1:x0,j?y1:y0,k?z1:z0],q=(a,b,c,d)=>[[...a,...b,...c],[...a,...c,...d]];return[...q(p(0,0,0),p(1,0,0),p(1,1,0),p(0,1,0)),...q(p(0,0,1),p(1,0,1),p(1,1,1),p(0,1,1)),...q(p(0,0,0),p(1,0,0),p(1,0,1),p(0,0,1)),...q(p(0,1,0),p(1,1,0),p(1,1,1),p(0,1,1)),...q(p(0,0,0),p(0,1,0),p(0,1,1),p(0,0,1)),...q(p(1,0,0),p(1,1,0),p(1,1,1),p(1,0,1))]}
// marching tetrahedra with normals from the field
const mesh=(f,h,lo=[-92,-124,76],hi=[92,124,276])=>{const n=lo.map((v,i)=>Math.ceil((hi[i]-v)/h)),V=new Float32Array((n[0]+1)*(n[1]+1)*(n[2]+1)),id=(i,j,k)=>(i*(n[1]+1)+j)*(n[2]+1)+k,P=(i,j,k)=>[lo[0]+i*h,lo[1]+j*h,lo[2]+k*h]
 for(let i=0;i<=n[0];i++)for(let j=0;j<=n[1];j++)for(let k=0;k<=n[2];k++)V[id(i,j,k)]=f(...P(i,j,k))
 const T=[],G=[],O=[[0,0,0],[1,0,0],[1,1,0],[0,1,0],[0,0,1],[1,0,1],[1,1,1],[0,1,1]],TT=[[0,5,1,6],[0,1,2,6],[0,2,3,6],[0,3,7,6],[0,7,4,6],[0,4,5,6]]
 const gr=p=>{const e=.6,g=[0,1,2].map(a=>{const u=[...p],v=[...p];u[a]+=e;v[a]-=e;return f(...u)-f(...v)}),l=Math.hypot(...g)||1;return g.map(x=>x/l)}
 for(let i=0;i<n[0];i++)for(let j=0;j<n[1];j++)for(let k=0;k<n[2];k++){const v=O.map(o=>V[id(i+o[0],j+o[1],k+o[2])]);let s=0;for(const x of v)if(x<0)s++;if(!s||s===8)continue
  for(const t of TT){const I=t.filter(q=>v[q]<0),U=t.filter(q=>v[q]>=0);if(!I.length||!U.length)continue
   const e=(a,b)=>{const u=v[a]/(v[a]-v[b]),A=P(i+O[a][0],j+O[a][1],k+O[a][2]),B=P(i+O[b][0],j+O[b][1],k+O[b][2]);return A.map((c,m)=>c+u*(B[m]-c))}
   const tri=(a,b,c)=>{T.push([...a,...b,...c]);G.push([...gr(a),...gr(b),...gr(c)])}
   if(I.length===1)tri(...U.map(u=>e(I[0],u)));else if(U.length===1)tri(...I.map(q=>e(q,U[0])));else{const a=e(I[0],U[0]),b=e(I[0],U[1]),c=e(I[1],U[1]),d=e(I[1],U[0]);tri(a,b,c);tri(a,c,d)}}}
 return{T,G}}
const N=v=>{const l=Math.hypot(...v)||1;return v.map(x=>x/l)}
const VW={angle:[N([-Math.sin(.61),Math.cos(.61),0]),18],front:[[0,1,0],0],side:[[-1,0,0],0],top:[[0,1,0],90],back:[[0,-1,0],0],backangle:[N([.6,-.8,0]),18]}
// parts: [triangles, colour or f(x,y,z)->colour|null, normals?, shift in x?]
const shot=(parts,view,w,h,s,cx,cz)=>{const[r,el]=VW[view],e=el*Math.PI/180,fh=N([r[1],-r[0],0]),f=[fh[0]*Math.cos(e),fh[1]*Math.cos(e),Math.sin(e)],u=[-fh[0]*Math.sin(e),-fh[1]*Math.sin(e),Math.cos(e)],Z=new Float32Array(w*h).fill(-1e9),I=Buffer.alloc(w*h*3,250)
 const L=N([.55*f[0]+.35*u[0]-.45*r[0],.55*f[1]+.35*u[1]-.45*r[1],.55*f[2]+.35*u[2]+.4])
 for(const[T,c,G,dx=0]of parts)T.forEach((t,ti)=>{const p=[0,3,6].map(i=>[w/2+s*((t[i]+dx)*r[0]+t[i+1]*r[1]+t[i+2]*r[2]-cx),h/2-s*((t[i]+dx)*u[0]+t[i+1]*u[1]+t[i+2]*u[2]-cz),(t[i]+dx)*f[0]+t[i+1]*f[1]+t[i+2]*f[2]])
  const det=(p[1][0]-p[0][0])*(p[2][1]-p[0][1])-(p[2][0]-p[0][0])*(p[1][1]-p[0][1]);if(Math.abs(det)<1e-9)return
  const sh=n=>{if(n[0]*f[0]+n[1]*f[1]+n[2]*f[2]<0)n=n.map(v=>-v);return .42+.62*Math.max(0,n[0]*L[0]+n[1]*L[1]+n[2]*L[2])}
  let K;if(G){const g=G[ti];K=[0,3,6].map(i=>sh(g.slice(i,i+3)))}else{const a=[t[3]-t[0],t[4]-t[1],t[5]-t[2]],b=[t[6]-t[0],t[7]-t[1],t[8]-t[2]],k=sh(N([a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]));K=[k,k,k]}
  const mn=j=>Math.min(p[0][j],p[1][j],p[2][j]),mx=j=>Math.max(p[0][j],p[1][j],p[2][j]),fn=typeof c==='function'
  for(let y=Math.max(0,Math.ceil(mn(1)));y<=Math.min(h-1,Math.floor(mx(1)));y++)for(let x=Math.max(0,Math.ceil(mn(0)));x<=Math.min(w-1,Math.floor(mx(0)));x++){const A=((x-p[0][0])*(p[2][1]-p[0][1])-(p[2][0]-p[0][0])*(y-p[0][1]))/det,B=((p[1][0]-p[0][0])*(y-p[0][1])-(x-p[0][0])*(p[1][1]-p[0][1]))/det;if(A<-1e-6||B<-1e-6||A+B>1+1e-6)continue
   const z=p[0][2]+A*(p[1][2]-p[0][2])+B*(p[2][2]-p[0][2]),q=y*w+x;if(z<=Z[q])continue;const C=1-A-B,col=fn?c(C*t[0]+A*t[3]+B*t[6],C*t[1]+A*t[4]+B*t[7],C*t[2]+A*t[5]+B*t[8]):c;if(!col)continue
   Z[q]=z;const k=C*K[0]+A*K[1]+B*K[2];for(let j=0;j<3;j++)I[3*q+j]=Math.min(255,col[j]*k)}})
 return I}
import{head,outl}from'/tmp/rose-hull.8p74/whole/head.mjs'
const h=+(process.argv[2]??4),R='/tmp/rose-hull.8p74/mass/mini-cover-',C=Math.cos(Math.PI/18),Sn=Math.sin(Math.PI/18)
const load=n=>{const b=fs.readFileSync(R+n+'.stl'),k=b.readUInt32LE(80),T=[];for(let i=0;i<k;i++){const t=[];for(let j=0;j<9;j++)t.push(b.readFloatLE(84+50*i+12+4*j));T.push(t)}return T}
const mapT=(T,f)=>T.map(t=>[...f(...t.slice(0,3)),...f(...t.slice(3,6)),...f(...t.slice(6))]),mir=T=>mapT(T,(x,y,z)=>[x,-y,z])
const leg=['hip-l','thigh-u-l','thigh-l-l','shin-l','ankle-l','foot-l'].flatMap(load),pel=load('pelvis'),waist=load('waist')
const HZ=286,hm=mesh(head,2.5,[-84,-60,28],[56,60,160]),dark=(x,y,z)=>x>8&&outl(y,z-HZ)<0?[28,30,36]:W
const hd=[[mapT(hm.T,(x,y,z)=>[x,y,z+HZ]),dark,hm.G]],arm=base[4][0],can=base[12][0],ball=base[11][0]
const argv=[...process.argv],chestOf=async(tag,...a)=>{process.argv=['node','x',...a,'moved'];const m=await import('/tmp/rose-hull.8p74/fitpic/fit.ts?'+tag);return m.body}
const s01=(a,b,x)=>{const t=Math.max(0,Math.min(1,(x-a)/(b-a)));return t*t*(3-2*t)}
const mk=async(tag,args,out,hip)=>{const m=mesh(await chestOf(tag,...args),h),mv=T=>mapT(T,(x,y,z)=>[x,y+out,z]),sl=cyl(51,.5,34,96,(u,v,o)=>[u,99.5+out+o*C-v*Sn,206-o*Sn-v*C])
 const p=hip?mapT(pel,(x,y,z)=>{const k=s01(-78,5,z);return[x*(1+.38*k),y*(1+.06*k),z]}):pel,w=hip?mapT(waist,(x,y,z)=>[x*1.3,y*1.04,z]):waist
 const P=[[leg,W],[mir(leg),W],[p,W],[w,D],[ball,D],[cyl(41,262,293),W],[m.T,W,m.G],...hd];for(const f of[T=>T,mir])P.push([f(mv(arm)),W],[f(mv(can)),D],[f(sl),W]);return P}
// arm coordinates: a along the arm, b front-back, c outward from the shoulder knob's centre. Hanging straight.
const raw=(()=>{const b=fs.readFileSync('/tmp/rose-hull.8p74/cam3/arm0.stl'),k=b.readUInt32LE(80),T=[];for(let i=0;i<k;i++){const t=[];for(let j=0;j<9;j++)t.push(b.readFloatLE(84+50*i+12+4*j));if(Math.max(t[2],t[5],t[8])>42)T.push(t)}return T})()
const lerp=(p,a)=>{if(a<=p[0][0])return p[0][1];for(let i=1;i<p.length;i++)if(a<=p[i][0]){const t=s01(0,1,(a-p[i-1][0])/(p[i][0]-p[i-1][0]));return p[i-1][1]*(1-t)+p[i][1]*t}return p.at(-1)[1]}
// o: k knob across, kd knob deep, u upper arm, e elbow across, ew elbow deep, f forearm, near = knob centre from J1's face, len = share of the length
export const slim=(o,out,tilt=0)=>{const ub=o.ub??o.u,across=[[-60,o.k/104],[40,o.k/104],[62,o.u/88],[128,o.u/88],[150,o.e/80],[195,o.e/80],[225,o.f/56],[400,o.f/56]],deep=[[-60,o.kd/104],[40,o.kd/104],[62,ub/88],[128,ub/88],[150,o.ew/74],[195,o.ew/74],[225,o.f/56],[400,o.f/56]]
 return mapT(raw,(x,y,z)=>{let c=z-132,a=x;const sc=lerp(across,a),sb=lerp(deep,a);const K=o.k/104
  if(a<50&&c<-40){const t=Math.min(1,(-40-c)/50);c=-40*K-t*((o.near??90.5)-40*K)*1}else c*=sc
  if(a<50)a*=K;else a=50*K+(a-50)*((361*(o.len??1)-50*K)/311)
  if(!(a<50&&c<-40)){const w=tilt*Math.PI/180,q=c*Math.cos(w)+a*Math.sin(w);a=a*Math.cos(w)-c*Math.sin(w);c=q};const d=c+(o.near??90.5);return[-y*sb,99.5+out+d*C-a*Sn,206-d*Sn-a*C]})}
// Outline of an adult, scaled to the robot's height. Rough, from common body proportions (share of body height). [height, half width]
const FL=-572,HT=1012
const OUT=[[1,0],[.997,.014],[.985,.026],[.96,.039],[.93,.0435],[.9,.039],[.88,.029],[.866,.03],[.85,.031],[.836,.037],[.826,.058],[.815,.092],[.8,.12],[.783,.134],[.755,.142],[.72,.1435],[.68,.142],[.63,.1405],[.6,.143],[.55,.149],[.5,.1505],[.485,.151],[.455,.153],[.42,.15],[.39,.142],[.377,.135],[.39,.126],[.42,.122],[.455,.123],[.49,.13],[.55,.119],[.61,.111],[.66,.106],[.71,.1005],[.745,.0965],[.72,.0935],[.68,.089],[.64,.0825],[.605,.08],[.56,.0865],[.52,.096],[.48,.099],[.42,.0945],[.36,.083],[.31,.07],[.285,.0645],[.25,.063],[.21,.065],[.15,.054],[.08,.0405],[.04,.041],[.015,.051],[0,.052],[0,.018],[.04,.018],[.08,.0195],[.15,.016],[.21,.011],[.28,.0145],[.35,.009],[.42,.004],[.467,0]]
const SIDE=[[1,-.005],[.992,.02],[.97,.04],[.945,.05],[.928,.053],[.918,.061],[.908,.053],[.893,.05],[.877,.044],[.868,.026],[.85,.021],[.832,.026],[.8,.05],[.75,.069],[.72,.071],[.68,.064],[.62,.057],[.57,.06],[.52,.055],[.47,.053],[.4,.05],[.33,.041],[.285,.037],[.24,.027],[.18,.02],[.1,.014],[.05,.022],[.03,.05],[.015,.09],[.004,.104],[0,.1],[0,-.042],[.02,-.046],[.05,-.036],[.1,-.03],[.16,-.043],[.21,-.05],[.26,-.04],[.29,-.031],[.35,-.043],[.42,-.055],[.48,-.074],[.52,-.074],[.57,-.055],[.62,-.047],[.67,-.056],[.73,-.072],[.78,-.069],[.82,-.05],[.85,-.034],[.875,-.036],[.9,-.05],[.93,-.058],[.96,-.053],[.985,-.034]]
const S=.92,SS=2,H=1030,VF=540,VA=260,cz=-40,TOP=225
const smooth=(P,closed)=>{const n=P.length,g=i=>closed?P[(i+n)%n]:P[Math.max(0,Math.min(n-1,i))];let d=`M${P[0].map(v=>v.toFixed(1))}`;for(let i=0;i<(closed?n:n-1);i++){const[a,b,c,e]=[g(i-1),g(i),g(i+1),g(i+2)];d+=`C${[b[0]+(c[0]-a[0])/6,b[1]+(c[1]-a[1])/6,c[0]-(e[0]-b[0])/6,c[1]-(e[1]-b[1])/6,c[0],c[1]].map(v=>v.toFixed(1))}`}return d}
const yz=z=>TOP+H/2-S*(FL+z*HT2-cz)
let HT2=HT;const front=x0=>{const c=x0+VF/2,p=s=>smooth(OUT.map(([z,w])=>[c+s*w*HT2*S,yz(z)]));const L=OUT.map(([z,w])=>[c+w*HT2*S,yz(z)]),R=[...OUT].reverse().map(([z,w])=>[c-w*HT2*S,yz(z)]);return smooth([...L,...R])+'Z'}
const side=x0=>{const c=x0+VA/2+12*S;return smooth(SIDE.map(([z,x])=>[c-x*HT2*S,yz(z)]),true)+'Z'}
const turn=(p,out)=>{const T=[],n=96,Q=(k,i)=>{const[o,R]=p[k],t=2*Math.PI*i/n,u=R*Math.cos(t),v=R*Math.sin(t);return[u,99.5+out+(o+.5)*C-v*Sn,206-(o+.5)*Sn-v*C]};for(let k=0;k+1<p.length;k++)for(let i=0;i<n;i++)T.push([...Q(k,i),...Q(k,i+1),...Q(k+1,i+1)],[...Q(k,i),...Q(k+1,i+1),...Q(k+1,i)]);return T}
const bodyA=await mk('n',['barrier','24','8','11'],11,1),aspec={k:86,kd:100,u:64,ub:78,e:64,ew:73,f:53}
process.argv=['node','x','barrier','24','8','-21','moved'];const hi=await import('/tmp/rose-hull.8p74/fitpic/fit_tall.ts'),mh=mesh(hi.body,h,[-92,-124,76],[92,124,332]),bodyH=bodyA.map(p=>[...p]);bodyH[6]=[mh.T,W,mh.G]
const ix=bodyA.map((p,i)=>i).slice(-6)
const up=(T,dz)=>mapT(T,(x,y,z)=>[x,y,z+dz])
const robot=(r)=>{const{near,out=11,dz=0}=r;const P=(dz?bodyH:bodyA).map(p=>[...p]),A=up(slim({...(r.arm??aspec),near},out,r.tilt??5),dz),e=near-(r.arm?.k??86)/2-8,sl=up(turn([[0,51],[Math.max(8,e-13),51],[e-6,49.5],[e-2,47],[e+3,43],[e+4,3]],out),dz);P[ix[0]][0]=A;P[ix[3]][0]=mir(A);P[ix[2]][0]=sl;P[ix[5]][0]=mir(sl);if(dz){P[ix[1]][0]=[];P[ix[4]][0]=[];}return P.map(([T,c,G],i)=>{if(!r.legs)return[T,c,G];const g=(x,y,z)=>[x,y,z>-126?z-r.legs:z<-500?z:-126-r.legs+(z+126)*(374-r.legs)/374];return[mapT(T,g),typeof c==='function'?((x,y,z)=>c(x,y,z+r.legs)):c,G]})}
const wide=P=>{let u=0;for(const[T]of P)for(const t of T)for(const k of[1,4,7])u=Math.max(u,t[k]);return 2*u}
const buf=fs.readFileSync('head.bin'),F=new Float32Array(buf.buffer,buf.byteOffset,buf.length/4),HT_=[],HG=[],HC=[];for(let i=0;i<F.length;i+=19){HT_.push([...F.slice(i,i+9)]);HG.push([...F.slice(i+9,i+18)]);HC.push(F[i+18])}
const groups=[0,1,2,3,4,5].map(m=>{const I=HC.map((c,i)=>c===m?i:-1).filter(i=>i>=0);return{m,T:I.map(i=>HT_[i]),G:I.map(i=>HG[i])}}).filter(g=>g.T.length)
const COL={0:W,1:[24,26,32],2:[26,26,29]}

let top=0;for(const t of mh.T)for(const k of[0,3,6])if(Math.hypot(t[k],t[k+1])<34)top=Math.max(top,t[k+2]);let low=999;for(const t of mh.T){const z=Math.max(t[2],t[5],t[8]),r=Math.hypot(t[0],t[1]);if(r>30&&r<34&&z>280)low=Math.min(low,z)}
console.log('chest top round the neck: highest',top.toFixed(1),'lowest',low.toFixed(1))
// lofted neck, heights from the chuk's top face. rows: [z, half depth, half width]
const ss=t=>{t=Math.max(0,Math.min(1,t));return t*t*(3-2*t)}
const loft=R=>{const T=[],n=96,q=(k,i)=>{const[z,a,b]=R[k],t=2*Math.PI*i/n,c=Math.cos(t),d=Math.sin(t),r=Math.min(a,b);return[a>=b?(a-r)*Math.sign(c)+r*c:r*c,b>a?(b-r)*Math.sign(d)*Math.min(1,Math.abs(d)*8)+r*d:r*d,z]};for(let k=0;k+1<R.length;k++)for(let i=0;i<n;i++)T.push([...q(k,i),...q(k,i+1),...q(k+1,i+1)],[...q(k,i),...q(k+1,i+1),...q(k+1,i)]);return T}
const neck=(up,hy)=>{const R=[[0,26,26],[23+up,26,26]];for(let i=1;i<=18;i++){const t=i/18;R.push([23+up+18*t,26-13*ss(t),26-(26-hy)*ss(t)])}R.push([56+up,13,hy]);return loft(R)}
const ringT=loft([[-4,33,33],[-.6,33,33],[0,32.4,32.4],[0,20,20]])
const baseT=(()=>{const R=[[-37,79,79],[-35,80,80],[-34.6,83.5,83.5],[-32,85,85],[-8,85,85]];for(let i=1;i<=8;i++){const t=i/8*Math.PI/2;R.push([-8+4*Math.sin(t),81+4*Math.cos(t),81+4*Math.cos(t)])}R.push([-4,20,20]);return loft(R)})()
const LG=[226,226,223],GR2=[150,151,154]
const headAt=(dz)=>groups.map(g=>[mapT(g.T,(x,y,z)=>[x+5,y,z+dz]),COL[g.m]??[90,90,95],g.G])
const at=(T,z)=>up(T,z)
// v: extra neck height, half width of the post
const V=[{n:'Short neck, 47 mm',d:'post wide and flat',e:0,hy:26},{n:'Taller neck, 65 mm',d:'post narrow',e:18,hy:15.5}]
const Z0=top+4,neckhead=(v,z)=>[[at(neck(v.e,v.hy),z),W],[at(ringT,z),GR2],...headAt(z+11+v.e)]
const rob=v=>[[at(loft([[-14,34,34],[-4,34,34],[-4,20,20]]),Z0),W],...robot({near:63,out:-21,dz:55,tilt:12}).filter((p,i)=>![4,5,7].includes(i)),...neckhead(v,Z0)].filter(p=>p[0].length)
const desk=v=>[[at(baseT,0),W],...neckhead(v,0)]
// smallest gap between head and body over nod and turn, for several visible necks. Skin at Z0-4.
const PB=robot({near:63,out:-21,dz:55,tilt:12}).filter((p,i)=>![4,5,7].includes(i)&&p[0].length).map(p=>p[0]);const skin=Z0-4,B=130,st=2,NN=2*B/st+1,HM=new Float32Array(NN*NN).fill(-1e3);let mx=0
for(const T of PB)for(const t of T){const m=Math.max(Math.hypot(t[0]-t[3],t[1]-t[4]),Math.hypot(t[0]-t[6],t[1]-t[7]),Math.hypot(t[3]-t[6],t[4]-t[7])),n=Math.min(60,Math.ceil(m/1.5)+1);for(let i=0;i<=n;i++)for(let j=0;i+j<=n;j++){const a=i/n,b=j/n,c=1-a-b,x=a*t[0]+b*t[3]+c*t[6],y=a*t[1]+b*t[4]+c*t[7],z=a*t[2]+b*t[5]+c*t[8],u=Math.round((x+B)/st),v=Math.round((y+B)/st);if(u<0||v<0||u>=NN||v>=NN)continue;if(z>HM[u*NN+v])HM[u*NN+v]=z}}
for(const y of[0,30,50,60,70,80,90,100,110,120])console.log('body height over the skin line at x 0, y',y,(HM[(B/st)*NN+Math.round((y+B)/st)]-skin).toFixed(0))
const SK0=skin;const pts=[];{const seen=new Set();for(const g of groups)for(const t of g.T)for(const k of[0,3,6]){if(t[k+2]>120)continue;const q=[t[k],t[k+1],t[k+2]].map(v=>Math.round(v/3)).join();if(!seen.has(q)){seen.add(q);pts.push([t[k],t[k+1],t[k+2]])}}}
console.log('head points',pts.length)
// 47 mm visible, nod axis 17 over the underside: smallest gap to the body at every nod and turn, outside r 38 round the neck. -25.5 and 35.5: 3 degrees past the stops.
{const az=50,V=47;console.log('turn    ',[0,15,30,45,60,75,90].join('   '));for(const nod of[-25.5,-22.5,-15,-7.5,0,7.5,15,20,25,32.5,35.5]){let o=`nod ${nod}:`;for(const tu of[0,15,30,45,60,75,90]){let b=99;const c=Math.cos(nod*Math.PI/180),s=Math.sin(nod*Math.PI/180),C2=Math.cos(tu*Math.PI/180),S2=Math.sin(tu*Math.PI/180);for(const p of pts){const u=p[0]+5,w=p[2]-az,x=u*c+w*s,z=w*c-u*s+SK0+V+17,X=x*C2-p[1]*S2,Y=x*S2+p[1]*C2;if(Math.hypot(X,Y)<38)continue;const i=Math.round((X+B)/st),j=Math.round((Y+B)/st);for(let a=-20;a<=20;a+=2)for(let e=-20;e<=20;e+=2){const q=i+a,r=j+e;if(q<0||r<0||q>=NN||r>=NN)continue;const h=HM[q*NN+r];if(h<-900)continue;const d=h>z?(a||e?Math.hypot(a,e)*st:z-h):Math.hypot(a*st,e*st,z-h);if(d<b)b=d}}o+=' '+b.toFixed(0)}console.log(o)}}
