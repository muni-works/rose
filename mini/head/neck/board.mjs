// The computer's bare board as a plate on the arms' four posts: force through each screw, how far the board bends, stretch at its surface. By calculation, nothing tested.
// node board.mjs: the model checks itself, then 40 N on each rest. Forces and arm motions of a full run: import run from here.
// Board 100.2 x 80.8 x 1.6. Glass-epoxy: 22 GPa along the edges, 7 in shear (guess, copper included). Its parts and connectors are left out.
const B0=[-19.3914,-2.6901,96.8556,3.0807,.545,-.1067],[sa,ca,sb,cb,sc,cc]=[B0[3],B0[4],B0[5]].flatMap(a=>[Math.sin(a),Math.cos(a)]),M=[[ca*cb,ca*sb*sc-sa*cc,ca*sb*cc+sa*sc],[sa*cb,sa*sb*sc+ca*cc,sa*sb*cc-ca*sc],[-sb,cb*sc,cb*cc]],P=(x,y,z=0)=>M.map((r,i)=>B0[i]+r[0]*(x-46)+r[1]*(y-22.5)+r[2]*(z-12))
const T=+(process.env.TH??1.6),E=+(process.env.EB??22000),G=+(process.env.GB??7000),NU=.15,EP=+(process.env.E??800),GP=EP/2.7
export const H=[[0,0],[0,58],[86,0],[86,58]] // order: L front, R front, L rear, R rear
const lines=(a,b,hs)=>{const s=new Set([a,b]);for(const h of hs)for(let d=-6;d<=6;d++)if(h+d>a+.5&&h+d<b-.5)s.add(h+d);let q=[...s].sort((x,y)=>x-y),o=[];q.forEach((v,i)=>{o.push(v);const n=q[i+1];if(n===undefined)return;const k=Math.ceil((n-v)/5);for(let j=1;j<k;j++)o.push(v+(n-v)*j/k)});return o}
const X=lines(-4.2,96,[0,86]),Y=lines(-18.8,62,[0,58]),nx=X.length,ny=Y.length,ID=(i,j)=>i*ny+j,ND=nx*ny*6
const mat=(r,c)=>Array.from({length:r},()=>new Float64Array(c)),solve=(A,B)=>{const n=A.length;A=A.map(r=>Float64Array.from(r));B=B.map(r=>Float64Array.from(r));for(let i=0;i<n;i++){let p=i;for(let k=i+1;k<n;k++)if(Math.abs(A[k][i])>Math.abs(A[p][i]))p=k;[A[i],A[p]]=[A[p],A[i]];[B[i],B[p]]=[B[p],B[i]];for(let k=i+1;k<n;k++){const f=A[k][i]/A[i][i];if(!f)continue;for(let j=i;j<n;j++)A[k][j]-=f*A[i][j];for(let j=0;j<B[0].length;j++)B[k][j]-=f*B[i][j]}}for(let i=n-1;i>=0;i--)for(let j=0;j<B[0].length;j++){let s=B[i][j];for(let k=i+1;k<n;k++)s-=A[i][k]*B[k][j];B[i][j]=s/A[i][i]}return B}
// bending: 12-term plate cell. dofs w, tx=dw/dy, ty=-dw/dx
const mono=(x,y)=>[1,x,y,x*x,x*y,y*y,x**3,x*x*y,x*y*y,y**3,x**3*y,x*y**3],mx=(x,y)=>[0,1,0,2*x,y,0,3*x*x,2*x*y,y*y,0,3*x*x*y,y**3],my=(x,y)=>[0,0,1,0,x,2*y,0,x*x,2*x*y,3*y*y,x**3,3*x*y*y]
const cur=(x,y)=>[[0,0,0,2,0,0,6*x,2*y,0,0,6*x*y,0],[0,0,0,0,0,2,0,0,2*x,6*y,0,6*x*y],[0,0,0,0,2,0,0,4*x,4*y,0,6*x*x,6*y*y]].map(r=>r.map(v=>-v))
const cells=new Map,g3=[[-Math.sqrt(.6),5/9],[0,8/9],[Math.sqrt(.6),5/9]],g2=1/Math.sqrt(3)
const cell=(a,b,t)=>{const key=[a,b,t].map(v=>v.toFixed(5)).join();if(cells.has(key))return cells.get(key);const co=[[0,0],[a,0],[a,b],[0,b]],C=[];for(const[x,y]of co)C.push(mono(x,y),my(x,y),mx(x,y).map(v=>-v));const Ci=solve(C,Array.from({length:12},(_,i)=>Array.from({length:12},(_,j)=>+(i===j)))),e1=E/(1-NU*NU),D=[[e1,NU*e1,0],[NU*e1,e1,0],[0,0,G]],K=mat(24,24)
 const Bb=(x,y)=>{const c=cur(x,y);return c.map(r=>Array.from({length:12},(_,j)=>r.reduce((s,v,k)=>s+v*Ci[k][j],0)))}
 const Bm=(x,y)=>{const u=x/a,v=y/b,dx=[-(1-v)/a,(1-v)/a,v/a,-v/a],dy=[-(1-u)/b,-u/b,u/b,(1-u)/b];return[dx.flatMap(d=>[d,0]),dy.flatMap(d=>[0,d]),dx.flatMap((d,i)=>[dy[i],d])]}
 const addK=(B,map,w,f)=>{const n=B[0].length;for(let i=0;i<n;i++)for(let j=0;j<n;j++){let s=0;for(let p=0;p<3;p++)for(let q=0;q<3;q++)s+=B[p][i]*D[p][q]*B[q][j];K[map[i]][map[j]]+=s*w*f}}
 const mb=[0,1,2,3].flatMap(n=>[6*n+2,6*n+3,6*n+4]),mm=[0,1,2,3].flatMap(n=>[6*n,6*n+1]);for(const[p,wp]of g3)for(const[q,wq]of g3)addK(Bb((p+1)*a/2,(q+1)*b/2),mb,wp*wq*a*b/4,t**3/12);for(const p of[-g2,g2])for(const q of[-g2,g2])addK(Bm((p+1)*a/2,(q+1)*b/2),mm,a*b/4,t);for(let n=0;n<4;n++)K[6*n+5][6*n+5]+=G*t*a*b*1e-3
 const o={K,Bb,Bm,mb,mm};cells.set(key,o);return o}
const stiff=(x,y)=>H.some(h=>Math.hypot(x-h[0],y-h[1])<2.1),els=[];for(let i=0;i<nx-1;i++)for(let j=0;j<ny-1;j++){const a=X[i+1]-X[i],b=Y[j+1]-Y[j],cx=X[i]+a/2,cy=Y[j]+b/2,st=stiff(cx,cy);els.push({n:[ID(i,j),ID(i+1,j),ID(i+1,j+1),ID(i,j+1)],c:cell(a,b,st?6:T),a,b,cx,cy,st})}
const hn=H.map(h=>ID(X.findIndex(v=>Math.abs(v-h[0])<1e-9),Y.findIndex(v=>Math.abs(v-h[1])<1e-9))),bdof=hn.flatMap(n=>[0,1,2,3,4,5].map(k=>6*n+k)),isB=new Set(bdof),BW=6*(ny+2)
// interior solved once with the holes held, 24 unit cases
const Kb=Array.from({length:ND},()=>new Float64Array(BW)),Kib=mat(ND,24),Kbb=mat(24,24),bi=new Map(bdof.map((d,i)=>[d,i]));for(const e of els){const d=e.n.flatMap(n=>[0,1,2,3,4,5].map(k=>6*n+k));for(let i=0;i<24;i++)for(let j=0;j<24;j++){const v=e.c.K[i][j],p=d[i],q=d[j],P=bi.get(p),Q=bi.get(q);if(P!==undefined&&Q!==undefined)Kbb[P][Q]+=v;else if(Q!==undefined)Kib[p][Q]+=v;else if(P===undefined&&q>=p)Kb[p][q-p]+=v}}
for(const d of bdof)Kb[d][0]=1
const U=Kib.map(r=>r.map(v=>-v));for(const d of bdof)U[d].fill(0);for(let i=0;i<ND;i++){const p=Kb[i][0];for(let k=1;k<BW&&i+k<ND;k++){const f=Kb[i][k]/p;if(!f)continue;const r=Kb[i+k],s=Kb[i];for(let j=k;j<BW;j++)r[j-k]-=f*s[j];for(let c=0;c<24;c++)U[i+k][c]-=f*U[i][c]}}
for(let i=ND-1;i>=0;i--)for(let c=0;c<24;c++){let s=U[i][c];for(let k=1;k<BW&&i+k<ND;k++)s-=Kb[i][k]*U[i+k][c];U[i][c]=s/Kb[i][0]}
bdof.forEach((d,i)=>U[d][i]=1);const S=mat(24,24);for(let i=0;i<24;i++)for(let j=0;j<24;j++){let s=Kbb[i][j];for(let k=0;k<ND;k++)if(Kib[k][i]&&!isB.has(k))s+=Kib[k][i]*U[k][j];S[i][j]=s}
const LD=[0,1,3,4,5]
// springs ks[n*5+q] between each post's top and the board, in the board's own frame: along, along, tilt, tilt, twist. Board's own share worked out and put away
const cond=ks=>{const Z=S.map(r=>Float64Array.from(r)),RL=[];for(let n=0;n<4;n++)for(let q=0;q<5;q++){const p=6*n+LD[q],k=ks[n*5+q],piv=Z[p][p]+k,row=Float64Array.from(Z[p]);for(let i=0;i<24;i++){if(i===p)continue;const f=Z[i][p]/piv;for(let j=0;j<24;j++)if(j!==p)Z[i][j]-=f*row[j]}for(let i=0;i<24;i++)if(i!==p){Z[i][p]=Z[p][i]=row[i]*k/piv}Z[p][p]=k-k*k/piv;RL.push([p,piv,row,k])}return{Z,RL}}
// to the head frame and down to the post's top, .8 below the board's middle
const TR=mat(24,24);for(let n=0;n<4;n++)for(let i=0;i<3;i++)for(let j=0;j<3;j++){TR[6*n+i][6*n+j]=M[j][i];TR[6*n+3+i][6*n+3+j]=M[j][i];/* u_mid = u_top + rot x d, d=.8 up */const d=.8,L=[[0,d,0],[-d,0,0],[0,0,0]];for(let k=0;k<3;k++)TR[6*n+i][6*n+3+j]+=L[i][k]*M[j][k]}
const mm3=(A,B)=>A.map(r=>Float64Array.from({length:B[0].length},(_,j)=>r.reduce((s,v,k)=>s+v*B[k][j],0))),tr=A=>Array.from({length:A[0].length},(_,j)=>Float64Array.from(A,r=>r[j]));const TRt=tr(TR)
const sub=(a,b)=>a.map((v,i)=>v-b[i]),len=a=>Math.hypot(...a),nor=a=>a.map(v=>v/len(a)),cr=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]],on=(a,b,t)=>a.map((v,i)=>v+t*(b[i]-v))
const beam=(p,q,r)=>{const l=len(sub(q,p)),x=nor(sub(q,p)),y=nor(cr(Math.abs(x[1])>.9?[1,0,0]:[0,1,0],x)),z=cr(x,y),A=Math.PI*r*r,I=Math.PI*r**4/4,k=mat(12,12),s=(a,b,v)=>{k[a][b]+=v;if(a!==b)k[b][a]+=v},ea=EP*A/l,g=GP*2*I/l,a=12*EP*I/l**3,b=6*EP*I/l**2,c=4*EP*I/l,d=c/2
 s(0,0,ea);s(6,6,ea);s(0,6,-ea);s(3,3,g);s(9,9,g);s(3,9,-g);s(1,1,a);s(7,7,a);s(1,7,-a);s(1,5,b);s(1,11,b);s(5,7,-b);s(7,11,-b);s(5,5,c);s(11,11,c);s(5,11,d);s(2,2,a);s(8,8,a);s(2,8,-a);s(2,4,-b);s(2,10,-b);s(4,8,b);s(8,10,b);s(4,4,c);s(10,10,c);s(4,10,d);const R=mat(12,12),t=[x,y,z];for(let n=0;n<4;n++)for(let i=0;i<3;i++)for(let j=0;j<3;j++)R[3*n+i][3*n+j]=t[i][j];return mm3(tr(R),mm3(k,R))}
// where the bar model starts on each arm. The rear ones are on the hub, the arm's own bar is in the model
export const BASE={LF:[7,34.5,76.3],LR:[-20,34.4,51],RF:[1,-34.7,75.4],RR:[-20,-33,51]}
export const RESTS={LF:[[26.64,39.17,108.89],[.1,.99,.03]],RF:[[28.65,-42.31,102.53],[.2,-.98,.05]],LR:[[-45.26,36.08,54.16],[-.42,.89,.15]],RR:[[-45.97,-34.72,54.28],[-.17,-.8,-.57]]}
// struts as drawn. out: stretch is read from this far off a hole's middle, the nearest part is 3.4 away
const V={vr:[16,-33,81],vl:[9,36,77.4],rk:4.1,rv:6,rb:6.1,rr:3.42,t:.15,out:3.4,...JSON.parse(process.env.V??'{}')};const N=[],el=[],nm={},nd=(k,p)=>{nm[k]=N.length;N.push(p);return N.length-1},ln=(a,b,r)=>el.push([nm[a],nm[b],r])
for(const[i,k]of['LF','RF','LR','RR'].entries())nd('t'+k,P(H[i][0],H[i][1],0))
for(const[k,h,v]of[['LF',[0,0],V.vl],['RF',[0,58],V.vr]]){const K=P(...h,-3.2);nd('k'+k,K);nd('m'+k,on(K,v,V.t));nd('v'+k,v);nd('b'+k,BASE[k]);nd('r'+k,RESTS[k][0]);ln('t'+k,'k'+k,3.75);ln('k'+k,'m'+k,V.rk);ln('m'+k,'v'+k,V.rv);ln('v'+k,'b'+k,V.rb);ln('m'+k,'r'+k,V.rr)}
for(const[k,h,v,r]of[['LR',[86,0],[-43,33.2,57],6],['RR',[86,58],[-43,-34.3,56.5],4.95]]){nd('k'+k,P(...h,-5.5));nd('e'+k,v);nd('b'+k,BASE[k]);nd('r'+k,RESTS[k][0]);ln('t'+k,'k'+k,4);ln('k'+k,'e'+k,3.8);ln('e'+k,'b'+k,r);ln('e'+k,'r'+k,3.4)}
const DF=6*N.length,KF=mat(DF,DF);for(const[i,j,r]of el){const k=beam(N[i],N[j],r),d=[i,j].flatMap(n=>[0,1,2,3,4,5].map(q=>6*n+q));for(let a=0;a<12;a++)for(let b=0;b<12;b++)KF[d[a]][d[b]]+=k[a][b]}
// force: newton at each rest, pushing inward. move: 6 numbers (shift, turn) of each base
export const run=(force,move={},ks=Array(20).fill(1e7))=>{const{Z,RL}=cond(ks),SH=mm3(TRt,mm3(Z,TR)),A=KF.map(r=>Float64Array.from(r));for(let a=0;a<24;a++)for(let b=0;b<24;b++)A[a][b]+=SH[a][b];const b=Array.from({length:DF},()=>[0]);for(const[k,f]of Object.entries(force))nor(RESTS[k][1]).forEach((v,i)=>b[6*nm['r'+k]+i][0]-=f*v)
 for(const k of Object.keys(BASE))for(let q=0;q<6;q++){const d=6*nm['b'+k]+q,u=move[k]?.[q]??0;for(let i=0;i<DF;i++){b[i][0]-=A[i][d]*u;A[i][d]=0}A[d].fill(0);A[d][d]=1;b[d][0]=u}
 const u=solve(A,b).map(r=>r[0]),top=u.slice(0,24),q=SH.map(r=>r.reduce((s,v,i)=>s+v*top[i],0)),up=M.map(r=>r[2]),ua=[],ub=(()=>{const u=TR.map(r=>r.reduce((s,v,i)=>s+v*top[i],0));ua.push(...u);for(const[p,piv,row,k]of RL.slice().reverse()){let s=k*u[p];for(let j=0;j<24;j++)if(j!==p)s-=row[j]*u[j];u[p]=s/piv}return u})(),full=U.map(r=>r.reduce((s,v,i)=>s+v*ub[i],0))
 const out={};['LF','RF','LR','RR'].forEach((k,n)=>{const f=q.slice(6*n,6*n+3),o=f.reduce((s,v,i)=>s+v*up[i],0);out[k]={side:Math.hypot(...f.map((v,i)=>v-o*up[i])),across:o,rot:Math.hypot(ub[6*n+3],ub[6*n+4]),strain:0}
  // bending: the board against its own tilt at the hole, 20 away
  let w=0;for(let i=0;i<nx;i++)for(let j=0;j<ny;j++){const dx=X[i]-H[n][0],dy=Y[j]-H[n][1],r=Math.hypot(dx,dy);if(r>17&&r<22){const flat=ub[6*n+2]+ub[6*n+3]*dy-ub[6*n+4]*dx;w=Math.max(w,Math.abs(full[6*ID(i,j)+2]-flat)*(20/r)**2)}}out[k].bend=w})
 let any=[0];for(const e of els){if(e.st)continue;const d=e.n.flatMap(n=>[0,1,2,3,4,5].map(k=>full[6*n+k])),kb=e.c.Bb(e.a/2,e.b/2).map(r=>r.reduce((s,v,i)=>s+v*d[e.c.mb[i]],0)),em=e.c.Bm(e.a/2,e.b/2).map(r=>r.reduce((s,v,i)=>s+v*d[e.c.mm[i]],0));for(const z of[T/2,-T/2]){const[x,y,g]=em.map((v,i)=>v+z*kb[i]),s=Math.max(Math.abs((x+y)/2+Math.hypot((x-y)/2,g/2)),Math.abs((x+y)/2-Math.hypot((x-y)/2,g/2)))*1e6;let best=null;H.forEach((h,n)=>{const r=Math.hypot(e.cx-h[0],e.cy-h[1]);if(r>V.out&&r<14)best=n});if(best!==null){const k=['LF','RF','LR','RR'][best];if(s>out[k].strain){out[k].strain=s;out[k].at=[e.cx-H[best][0],e.cy-H[best][1]]}}else if(s>any[0]&&!H.some(h=>Math.hypot(e.cx-h[0],e.cy-h[1])<=2.3))any=[s,e.cx,e.cy]}}
 return{out,any,u,nm,ua,ub}}
export{M,P}
export const line=(t,r)=>console.log(t.padEnd(12),['LF','RF','LR','RR'].map(k=>{const o=r.out[k];return`${k}: ${o.side.toFixed(0)} N side, ${o.across.toFixed(1)} across, bend ${o.bend.toFixed(2)}, ${o.strain.toFixed(0)} ppm`}).join(' | '),'| elsewhere',r.any[0].toFixed(0))
if(process.argv[1]?.endsWith('board.mjs')){let as=0;for(let i=0;i<24;i++)for(let j=0;j<24;j++)as=Math.max(as,Math.abs(S[i][j]-S[j][i]));let rb=0;for(let k=0;k<3;k++)for(let i=0;i<24;i++){let s=0;for(let n=0;n<4;n++)s+=S[i][6*n+k];rb=Math.max(rb,Math.abs(s))}
 let tilt=0;for(let i=0;i<24;i++){let s=0;H.forEach((h,n)=>{s+=S[i][6*n+2]*h[1]+S[i][6*n+3]});tilt=Math.max(tilt,Math.abs(s))}
 console.log(nx,'x',ny,'nodes, symmetric within',as.toExponential(1),', free shift gives',rb.toExponential(1),', free tilt gives',tilt.toExponential(1),'of',Math.max(...S.map((r,i)=>r[i])).toExponential(1))
 for(const[k,f]of[['LF',36],['RF',40],['LR',38],['RR',48]])line(k+' '+f+' N',run({[k]:f}));line('sideL',run({RF:30,RR:27}));line('fwd100',run({LR:33,RR:66}))
 for(const k of Object.keys(RESTS)){const r=run({[k]:40}),i=6*r.nm['r'+k],d=nor(RESTS[k][1]);console.log(k,'stiffness at the rest',(40/-d.reduce((s,v,q)=>s+v*r.u[i+q],0)).toFixed(0))}}

export const U1=(()=>{const base=5,ks=Array(20).fill(base),{Z,RL}=cond(ks),SH=mm3(TRt,mm3(Z,TR)),A=KF.map(r=>Float64Array.from(r));for(let a=0;a<24;a++)for(let b=0;b<24;b++)A[a][b]+=SH[a][b]
 for(const k of Object.keys(BASE))for(let q=0;q<6;q++){const d=6*nm['b'+k]+q;for(let i=0;i<DF;i++)A[i][d]=0;A[d].fill(0);A[d][d]=1}
 // force +1 on board, -1 on post at place i: same as a spring whose rest length is off by 1/base
 const C=mat(20,20),B=mat(DF,20),L=[];for(let c=0;c<20;c++){const p=6*(c/5|0)+LD[c%5];let ld=new Float64Array(24),v=Array(20).fill(0);v[c]=1/base;L.push(v)
  // go through the condensation again with the offsets as loads
  const Zz=S.map(r=>Float64Array.from(r)),g=new Float64Array(24),rec=[];for(let m=0;m<20;m++){const P=6*(m/5|0)+LD[m%5],k=base,piv=Zz[P][P]+k,row=Float64Array.from(Zz[P]),l=g[P]+k*v[m];for(let i=0;i<24;i++){if(i===P)continue;const f=Zz[i][P]/piv;for(let j=0;j<24;j++)if(j!==P)Zz[i][j]-=f*row[j];g[i]-=f*l}for(let i=0;i<24;i++)if(i!==P)Zz[i][P]=Zz[P][i]=row[i]*k/piv;Zz[P][P]=k-k*k/piv;g[P]=-k*v[m]+k*l/piv;rec.push([P,piv,row,k,l])}
  rec.g=g;L[c]=rec;for(let i=0;i<24;i++)for(let j=0;j<24;j++)B[j][c]+=TR[i][j]*g[i]}
 const X=solve(A,B);for(let c=0;c<20;c++){const ua=Array.from({length:24},(_,i)=>TR[i].reduce((s,v,j)=>s+v*X[j][c],0)),ub=[...ua];for(const[P,piv,row,k,l]of L[c].slice().reverse()){let s=l+k*ua[P];for(let j=0;j<24;j++)if(j!==P)s-=row[j]*ub[j];ub[P]=s/piv}for(let e=0;e<20;e++){const P=6*(e/5|0)+LD[e%5];C[e][c]=ub[P]-ua[P]}}
 return{C,base}})()
