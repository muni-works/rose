import fs from'fs';import{createRequire}from'module';const sharp=createRequire('/home/cam/tsfix/')('sharp')
const W=[226,226,223].map(v=>v);
const BG=[250,250,250],RIM=[0];const N=v=>{const l=Math.hypot(...v)||1;return v.map(x=>x/l)}
const VW={lowfront:[[0,1,0],-20],lowangle:[N([-Math.sin(.61),Math.cos(.61),0]),-20],eye:[N([-Math.sin(.61),Math.cos(.61),0]),2],lowback:[N([.6,-.8,0]),-20],angle:[N([-Math.sin(.61),Math.cos(.61),0]),18],front:[[0,1,0],0],side:[[-1,0,0],0],top:[[0,1,0],90],back:[[0,-1,0],0],backangle:[N([.6,-.8,0]),18]}
const shot=(parts,view,w,h,s,cx,cz)=>{const[r,el]=VW[view],e=el*Math.PI/180,fh=N([r[1],-r[0],0]),f=[fh[0]*Math.cos(e),fh[1]*Math.cos(e),Math.sin(e)],u=[-fh[0]*Math.sin(e),-fh[1]*Math.sin(e),Math.cos(e)],Z=new Float32Array(w*h).fill(-1e9),I=Buffer.alloc(w*h*3,Buffer.from(BG))
 const L=N([.55*f[0]+.35*u[0]-.45*r[0],.55*f[1]+.35*u[1]-.45*r[1],.55*f[2]+.35*u[2]+.4])
 for(const[T,c,G,dx=0]of parts)T.forEach((t,ti)=>{const p=[0,3,6].map(i=>[w/2+s*((t[i]+dx)*r[0]+t[i+1]*r[1]+t[i+2]*r[2]-cx),h/2-s*((t[i]+dx)*u[0]+t[i+1]*u[1]+t[i+2]*u[2]-cz),(t[i]+dx)*f[0]+t[i+1]*f[1]+t[i+2]*f[2]])
  const det=(p[1][0]-p[0][0])*(p[2][1]-p[0][1])-(p[2][0]-p[0][0])*(p[1][1]-p[0][1]);if(Math.abs(det)<1e-9)return
  const sh=n=>{if(n[0]*f[0]+n[1]*f[1]+n[2]*f[2]<0)n=n.map(v=>-v);const fz=Math.max(0,n[0]*f[0]+n[1]*f[1]+n[2]*f[2]);return .42+.62*Math.max(0,n[0]*L[0]+n[1]*L[1]+n[2]*L[2])+RIM[0]*Math.pow(1-fz,2.5)}
  let K;if(G){const g=G[ti];K=[0,3,6].map(i=>sh(g.slice(i,i+3)))}else{const a=[t[3]-t[0],t[4]-t[1],t[5]-t[2]],b=[t[6]-t[0],t[7]-t[1],t[8]-t[2]],k=sh(N([a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]));K=[k,k,k]}
  const mn=j=>Math.min(p[0][j],p[1][j],p[2][j]),mx=j=>Math.max(p[0][j],p[1][j],p[2][j]),fn=typeof c==='function'
  for(let y=Math.max(0,Math.ceil(mn(1)));y<=Math.min(h-1,Math.floor(mx(1)));y++)for(let x=Math.max(0,Math.ceil(mn(0)));x<=Math.min(w-1,Math.floor(mx(0)));x++){const A=((x-p[0][0])*(p[2][1]-p[0][1])-(p[2][0]-p[0][0])*(y-p[0][1]))/det,B=((p[1][0]-p[0][0])*(y-p[0][1])-(x-p[0][0])*(p[1][1]-p[0][1]))/det;if(A<-1e-6||B<-1e-6||A+B>1+1e-6)continue
   const z=p[0][2]+A*(p[1][2]-p[0][2])+B*(p[2][2]-p[0][2]),q=y*w+x;if(z<=Z[q])continue;const C=1-A-B,col=fn?c(C*t[0]+A*t[3]+B*t[6],C*t[1]+A*t[4]+B*t[7],C*t[2]+A*t[5]+B*t[8]):c;if(!col)continue
   Z[q]=z;const k=C*K[0]+A*K[1]+B*K[2];for(let j=0;j<3;j++)I[3*q+j]=Math.min(255,col[j]*k)}})
 return I}
const mapT=(T,f)=>T.map(t=>[...f(...t.slice(0,3)),...f(...t.slice(3,6)),...f(...t.slice(6))]),mir=T=>mapT(T,(x,y,z)=>[x,-y,z]),up=(T,dz)=>mapT(T,(x,y,z)=>[x,y,z+dz]),at=up
const buf=fs.readFileSync(process.env.HEAD||'head2.bin'),F=new Float32Array(buf.buffer,buf.byteOffset,buf.length/4),HT_=[],HG=[],HC=[];for(let i=0;i<F.length;i+=19){HT_.push([...F.slice(i,i+9)]);HG.push([...F.slice(i+9,i+18)]);HC.push(F[i+18])}
const GR=[0,1,2,3,4,5].map(m=>{const I=HC.map((c,i)=>c===m?i:-1).filter(i=>i>=0);return{m,T:I.map(i=>HT_[i]),G:I.map(i=>HG[i])}}).filter(g=>g.T.length)
const COL={0:W,1:[24,26,32],2:[26,26,29]}
const loft=R=>{const T=[],n=96,q=(k,i)=>{const[z,a,b]=R[k],t=2*Math.PI*i/n,c=Math.cos(t),d=Math.sin(t),r=Math.min(a,b);return[a>=b?(a-r)*Math.sign(c)+r*c:r*c,b>a?(b-r)*Math.sign(d)*Math.min(1,Math.abs(d)*8)+r*d:r*d,z]};for(let k=0;k+1<R.length;k++)for(let i=0;i<n;i++)T.push([...q(k,i),...q(k,i+1),...q(k+1,i+1)],[...q(k,i),...q(k+1,i+1),...q(k+1,i)]);return T}
const LG=[226,226,223],GR2=[150,151,154]
const baseN=h=>{const R=[[-h,79,79],[-h+2,80,80],[-h+2.4,83.5,83.5],[-h+5,85,85],[-4,85,85]];for(let i=1;i<=8;i++){const t=i/8*Math.PI/2;R.push([-4+4*Math.sin(t),81+4*Math.cos(t),81+4*Math.cos(t)])}R.push([0,20,20]);return loft(R)}
const ring0=loft([[0,33,33],[3.4,33,33],[4,32.4,32.4],[4,20,20]])
const ld=n=>{const b=fs.readFileSync('/tmp/skul-loon/from-rose/'+n+'.stl'),k=b.readUInt32LE(80),T=[];for(let i=0;i<k;i++){const t=[];for(let j=0;j<9;j++)t.push(b.readFloatLE(84+50*i+12+4*j)+(j%3===2?4:0));T.push(t)}return T}
const SK=330,CH=ld('chest-skin'),AR=ld('left-arm-hanging'),AL=mir(AR)
const rot=(n,A)=>{const s=Math.sin(n*Math.PI/180),c=Math.cos(n*Math.PI/180);return{p:(x,y,z)=>[x*c+(z-A)*s,y,(z-A)*c-x*s+A],v:(x,y,z)=>[x*c+z*s,y,z*c-x*s]}}

const surf=(f,nu,nv)=>{const T=[],G=[],P=[],Q=[];for(let i=0;i<=nu;i++)for(let j=0;j<=nv;j++){const u=i/nu,v=j/nv,e=1e-3,p=f(u,v),a=f(Math.min(1,u+e),v),b=f(Math.max(0,u-e),v),c=f(u,v+e),d=f(u,v-e),x=a.map((q,k)=>q-b[k]),y=c.map((q,k)=>q-d[k]);P.push(p);Q.push(N([x[1]*y[2]-x[2]*y[1],x[2]*y[0]-x[0]*y[2],x[0]*y[1]-x[1]*y[0]]))}
 const id=(i,j)=>i*(nv+1)+j;for(let i=0;i<nu;i++)for(let j=0;j<nv;j++)for(const t of[[id(i,j),id(i,j+1),id(i+1,j+1)],[id(i,j),id(i+1,j+1),id(i+1,j)]]){T.push(t.flatMap(k=>P[k]));G.push(t.flatMap(k=>Q[k]))}return{T,G}}
const sm=(a,b,x)=>{const t=Math.max(0,Math.min(1,(x-a)/(b-a)));return t*t*(3-2*t)}
// barrel round the nod axis with rounded ends
const barrel=(A,L=41.5,W2=62)=>{const f=(u,v)=>{const a=(-W2+2*W2*v)*Math.PI/180;let y,r;if(u<.2){y=-L;r=.5+22*u/.2}else if(u>.8){y=L;r=.5+22*(1-u)/.2}else{const q=(u-.2)/.6;if(q<.2){const t=q/.2*Math.PI/2;y=-L+6*(1-Math.cos(t));r=22.5+6*Math.sin(t)}else if(q>.8){const t=(1-q)/.2*Math.PI/2;y=L-6*(1-Math.cos(t));r=22.5+6*Math.sin(t)}else{y=-L+6+(2*L-12)*(q-.2)/.6;r=28.5}}return[r*Math.sin(a),y,A-r*Math.cos(a)]};return surf(f,100,60)}
const col=(a,b,z0,z1)=>surf((u,v)=>{const z=z0+(z1-z0)*u,t=2*Math.PI*v;return[a(z)*Math.cos(t),b(z)*Math.sin(t),z]},70,96)
const top=(k,vis,sk,n)=>{const A=vis+17,R=rot(n,A),dz=vis-33,put=(m,c,nod)=>nod?[up(mapT(m.T,R.p),sk),c,mapT(m.G,R.v)]:[up(m.T,sk),c,m.G]
 const o=GR.map(q=>[up(mapT(mapT(q.T,(x,y,z)=>[x+5,y,z+dz]),R.p),sk),COL[q.m]??[90,90,95],mapT(q.G,R.v)]);o.push([at(ring0,sk),GR2])
 if(k===0){o.push(put(barrel(A),W,1));o.push(put(col(z=>10+15*(1-sm(3,24,z)),z=>10+15*(1-sm(3,24,z)),0,A-26),W,0))}
 if(k===1){o.push(put(barrel(A,41.5,88),W,0));o.push(put(col(z=>10+15*(1-sm(3,26,z)),z=>{const m=20,h=A-22;return z<m?25-5*sm(2,m,z):20+20.5*Math.pow((z-m)/(h-m),2.2)},0,A-22),W,0))}
 if(k===2){o.push(put(barrel(A,30),W,1));const f=(u,v)=>{const t=2*Math.PI*v,c=Math.cos(t),d=Math.sin(t),b=[25*c,25*d,3],q=R.p(31*c,42.5*d,vis+5),L=Math.hypot(...b.map((x,i)=>x-q[i])),L0=Math.hypot(6*c,17.5*d,vis+2),sl=Math.max(0,1-L/L0),g=sm(0,1,u),W_=sl*4*Math.sin(u*Math.PI)*Math.cos(u*5*Math.PI);return[b[0]+(q[0]-b[0])*(.35*u+.65*g*u)+W_*c,b[1]+(q[1]-b[1])*(.35*u+.65*g*u)+W_*d,b[2]+(q[2]-b[2])*u]};o.push([...put(surf(f,60,96),[206,206,203],0)])}
 return o}

// thin-base takes. z=0 is the desk. T = desk to head underside
const DK=[70,71,74]
const K=[0,1,2].map(()=>({T:79,R:102,e:22,sink:22}))
const ax=k=>K[k].T+17
const lim=d=>(d-19.1)/.51
// neck half widths front-back (a) and sideways (b) at height z
const smin=(a,b,w)=>{const h=Math.max(0,Math.min(1,.5+.5*(b-a)/w));return b+(a-b)*h-w*h*(1-h)}
const pch=(X,Y)=>{const n=X.length,D=[],M=[];for(let i=0;i<n-1;i++)D.push((Y[i+1]-Y[i])/(X[i+1]-X[i]));M[0]=D[0];M[n-1]=D[n-2];for(let i=1;i<n-1;i++)M[i]=D[i-1]*D[i]<=0?0:2*D[i-1]*D[i]/(D[i-1]+D[i]);return x=>{let i=0;while(i<n-2&&x>X[i+1])i++;const h=X[i+1]-X[i],t=Math.max(0,Math.min(1,(x-X[i])/h)),u=t*t,v=u*t;return(2*v-3*u+1)*Y[i]+(v-2*u+t)*h*M[i]+(3*u-2*v)*Y[i+1]+(v-u)*h*M[i+1]}}
// lymb mini's pedestal curve (lymb_mini.loon j1-base) scaled to a 53 body, foot a little wider for the motor's plug
const B0=pch([0,22,24.7,28,30.5,38.5,49,62,65,67,68.5,70,71.4,72.4,80],[37.5,37.5,36.9,35,32,27.6,26.5,26.5,26.1,25,23.2,20.4,16.6,13.5,8])
const B1=pch([0,22,24.5,27.5,33,40,48,56,61,64,66.3,68.2,69.8,71.2,72.4,80],[37.5,37.5,36.6,35.1,31.9,29.4,27.7,26.7,26.1,25.2,23.8,21.8,19.2,16.1,12.8,8])
const L20=d=>(d-18.1)/.364
const FA=[0,29,31],FB=[0,33,36]
const CH_=[0,0,0];const DM=process.env.DOME;const B2=pch([0,22,24.5,27.5,33,38,43,49,54,110],[37.5,37.5,36.6,34.9,31.2,28.8,27.4,26.6,26.5,26.5]);const seF=(x,y,z)=>{const q=Math.hypot(x,z);return Math.pow(Math.pow(q/41,2.5)+Math.pow(Math.abs(y)/31,2.5),.4)-1};const sdF=(x,y,z)=>{const e=.05,f=seF(x,y,z),g=Math.hypot(seF(x+e,y,z)-seF(x-e,y,z),seF(x,y+e,z)-seF(x,y-e,z),seF(x,y,z+e)-seF(x,y,z-e))/(2*e);return f/Math.max(g,1e-4)};const NR=(k,z,t)=>{const c=Math.cos(t),s=Math.sin(t);let lo=0,hi=60;for(let i=0;i<34;i++){const r=(lo+hi)/2;if(smin(r-B2(z),sdF(r*c,r*s,z-ax(k)),2)<0)lo=r;else hi=r}return lo};const neck=(k,z)=>{if(DM){const a=B2(z);return[a,a];const d=ax(k)-z,b=B1(z>58?58:z),f=d<39.5?Math.sqrt(1600-d*d):0,g=d<34?27+9*Math.pow(1-sm(17,34,d),1.3):0;return[-smin(-b,-f,5),-smin(-b,-g,5)]}if(1){const a=B1(z);return[a,a]}const d=ax(k)-z,f=Math.pow(Math.max(0,1-Math.max(0,z-22)/30),1.6),a=Math.max(8,smin(FA[k]+(37.5-FA[k])*f,L20(d)-1.2,7)),b=FB[k]+(37.5-FB[k])*f-2.5*(1-sm(23,33,d));return[a,b]}
const BLS=[24,24,24],EX=[3,3,3],rb=(y,k)=>28.5*Math.pow(Math.max(0,1-Math.pow(Math.abs(y)/BLS[k],EX[k])),1/EX[k])
const ball=k=>surf((u,v)=>{const t=-1+2*u,y=BLS[k]*Math.sign(t)*(1-Math.pow(1-Math.abs(t),2)),a=(-88+176*v)*Math.PI/180,q=Math.max(.3,rb(y,k));return[q*Math.sin(a),y,ax(k)-q*Math.cos(a)]},90,90)
const skin=k=>(x,y,z)=>{const e=Math.hypot(x,z-ax(k))-rb(y,k);return Math.abs(y)<BLS[k]+.5&&e<.75&&z>ax(k)-31?DK:W}
const LY=pch([0,5,15,31,51,75,79,83,86.5],[74,72.5,64,57,55.5,55.5,54,51,47])
const lymb=()=>[part(surf((u,v)=>{const z=86.5*u,t=2*Math.PI*v;return[LY(z)*Math.cos(t),LY(z)*Math.sin(t),z]},120,120),W),part(surf((u,v)=>{const z=80+45*u,t=2*Math.PI*v,q=46+3*u;return[q*Math.cos(t),q*Math.sin(t),z]},30,120),W),part(rev([[86.2,48.2],[86.9,46]]),DK)]
const BC={};const body=(k,z0,cap=1e9)=>{if(DM)return BC[z0]??=surf((u,v)=>{const z=z0+(ax(k)-2-z0)*u,t=2*Math.PI*v,r=NR(k,z,t);return[r*Math.cos(t),r*Math.sin(t),z]},200,160);const z1=ax(k)-(DM?15:23.4);return surf((u,v)=>{const z=z0+(z1-z0)*u,t=2*Math.PI*v,[a,b]=neck(k,z);return[Math.min(cap,a)*Math.cos(t),Math.min(cap,b)*Math.sin(t),z]},140,120)}
const rev=P=>surf((u,v)=>{const q=u*(P.length-1),i=Math.min(P.length-2,Math.floor(q)),f=q-i,t=2*Math.PI*v,r=P[i][1]+(P[i+1][1]-P[i][1])*f;return[r*Math.cos(t),r*Math.sin(t),P[i][0]+(P[i+1][0]-P[i][0])*f]},(P.length-1)*3,144)
// base outline from the bottom edge inwards: [z,r]
const base=k=>{const{R,e}=K[k],P=1?[[0,R-10],[1,R-9.5],[9,R-1.2],[10.5,R]]:[[0,R-7],[1,R-6.5],[4,R-.8],[5,R]]
 if(1){const Q=[[0,R-10]];for(let i=1;i<=14;i++){const t=i/14*Math.PI/2;Q.push([11.5*(1-Math.cos(t)),R-10+10*Math.sin(t)])}for(let i=0;i<=14;i++){const t=i/14*Math.PI/2;Q.push([12+10*Math.sin(t),R-10+10*Math.cos(t)])}Q.push([e,20]);return Q}
 const c=3;for(let i=0;i<=8;i++){const t=i/8*Math.PI/2;P.push([e-c+c*Math.sin(t),R-c+c*Math.cos(t)])}
 if(0)for(let i=1;i<=40;i++){const r=R-2.5-(R-2.5-38)*i/40,u=(r-26.5)/(R-26.5),v=Math.pow(1-Math.pow(u,.6),1/.6);P.push([e+(60-e)*v,r])}
 P.push([e,20]);if(0)for(let i=1;i<=40;i++){const r=R-2.5-(R-2.5-38)*i/40;const u=Math.min(1,(r-14)/76);P.push([e+52*Math.pow(1-Math.pow(u,.65),1/.65),r])}
 return P}
const part=(m,c)=>[m.T,c,m.G]
const liftP=(p,dz)=>[up(p[0],dz),p[1],p[2]]
// jaw line: straight from the chin (lowest, x 46) back up to the old floor under the ear (x -34)
const F0=x=>33+10*Math.pow(Math.max(0,Math.min(1,(x-26)/20)),1.15)
const chin=(c,x,y,z)=>{if(!c||z>63)return[x,y,z];const f=F0(x),u=Math.max(0,Math.min(1,(x+34)/80)),J=33-c*u*u*(1.5-.5*u),w=sm(20,40,x),q=sm(24,38,Math.abs(y)),T=J*(q+(1-q)*w)+f*(1-q)*(1-w),t=Math.max(0,(63-z)/(63-f)),g=t<1?t*t*(1.6-.6*t):1;return[x,y,z-(f-T)*g]}
const chinT=(c,T)=>c?mapT(T,(x,y,z)=>chin(c,x,y,z)):T
const chinN=(c,T,G)=>c?G.map((g,i)=>{const t=T[i],o=[];for(let q=0;q<9;q+=3){const x=t[q],y=t[q+1],z=t[q+2],e=.05,D=(p,m)=>(p[2]-m[2])/(2*e),a=D(chin(c,x+e,y,z),chin(c,x-e,y,z)),h=D(chin(c,x,y+e,z),chin(c,x,y-e,z)),b=D(chin(c,x,y,z+e),chin(c,x,y,z-e));o.push(...N([g[q]-a*g[q+2]/b,g[q+1]-h*g[q+2]/b,g[q+2]/b]))}return o}):G
const head=(k,n)=>{const groups=GR.map(g=>({m:g.m,T:chinT(CH_[k],g.T),G:chinN(CH_[k],g.T,g.G)}));const vis=K[k].T,A=ax(k),R=rot(n,A),dz=vis-33;return groups.map(q=>[mapT(mapT(q.T,(x,y,z)=>[x+5,y,z+dz]),R.p),COL[q.m]??[90,90,95],mapT(q.G,R.v)])}
const seam=(r,z)=>part(rev([[z-.35,r+.25],[z+.35,r+.25]]),DK)
const neckP=(k,rob)=>{const z0=rob?22:22.4;return[part(body(k,z0,1e9),DM?W:(x,y,z)=>skin(k)(x,y,z)),...(DM?[]:[part(ball(k),W)])]}
const desk=(k,n=0)=>[part(rev(base(k)),W),...neckP(k,0),seam(neck(k,22)[0]+.1,22.3),...head(k,n)]
const robot=(k,n=0)=>[[at(CH,SK),W],[at(AR,SK),W],[at(AL,SK),W],...[...neckP(k,1),...head(k,n)].map(p=>liftP(p,SK-K[k].sink)),liftP(part(rev([[-.3,neck(k,20.3)[0]+1.2],[.4,neck(k,20.3)[0]+1.2],[.4,neck(k,20.3)[0]-1]]),DK),SK),part(rev([[SK-.4,46],[SK-.1,45],[SK-.1,20]]),W)]
if(process.argv[2]==='check'){const P=new Map();for(const g of GR)for(const t of g.T)for(let i=0;i<9;i+=3)if(t[i+2]<70)P.set([t[i],t[i+1],t[i+2]].map(v=>v.toFixed(1)).join(),[t[i],t[i+1],t[i+2]])
 for(const k of[0,1,2])for(const n of[0,15,20,-13]){const s=Math.sin(n*Math.PI/180),c=Math.cos(n*Math.PI/180);let g=99,low=999,lx=0;for(const p of P.values()){const[X,y,Z]=chin(CH_[k],...p),x0=X+5,z0=Z-50,x=x0*c+z0*s,z=z0*c-x0*s,h=ax(k)+z;if(h<low){low=h;lx=x}if(x*x+z*z<29.5**2||z>-17)continue;const a=neck(k,Math.max(h,22.1))[0];g=Math.min(g,Math.hypot(x,y)-a)}console.log('chin',CH_[k],'nod',n,'to neck',g.toFixed(1),'lowest point over chest',(low-22).toFixed(1),'at x',lx.toFixed(0))}process.exit()}
if(process.argv[2]==='quick'){const S=(vw,B,cz)=>sharp(shot(desk(0),vw,640,560,B,0,cz),{raw:{width:640,height:560,channels:3}}).png().toBuffer();const I=[await S('front',2.5,112),await S('side',2.5,112),await S('angle',2.4,105)];await sharp({create:{width:1920,height:560,channels:3,background:'#fafafa'}}).composite(I.map((input,i)=>({input,left:640*i,top:0}))).png().toFile('/tmp/quick.png');process.exit()}
const w=440,h=440,V=[["lowfront",1.95,0,1],["lowangle",1.95,0,1],["lowback",1.95,0,1],["eye",1.85,100,0]],pre=process.argv[2],q=+process.argv[3]||1
for(const i of process.argv[4].split(',')){const[vw,B,cz,r]=V[i];await sharp(shot(r?robot(0):desk(0),vw,w*q,h*q,B*q,0,r?(SK+88)*(1-.06):cz),{raw:{width:w*q,height:h*q,channels:3}}).resize(w,h).png().toFile('lo'+pre+'_'+i+'.png')}
