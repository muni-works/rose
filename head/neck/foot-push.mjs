// Neck shell pressed from the side on a 10 x 10 spot. Round body, load split into waves round the circle, 8-node ring elements. Calculated, nothing tested.
// Left out: the wire slots (second run: waist only 1.2 thick, as if slotted all round), screw holes, print layers. Shell held at 45 up, where it meets the middle part.
const E=1870,NU=.4,Z=[0,2.5,5.5,11,16,21,27,32],B=[37.5,36.6,34.9,31.2,28.8,27.4,26.6,26.5]
const D=[],M=[];for(let i=0;i<7;i++)D.push((B[i+1]-B[i])/(Z[i+1]-Z[i]));M[0]=D[0];M[7]=0;for(let i=1;i<7;i++)M[i]=2*D[i-1]*D[i]/(D[i-1]+D[i])
const out=z=>{if(z>=32)return 26.5;let i=0;while(z>Z[i+1])i++;const h=Z[i+1]-Z[i],t=(z-Z[i])/h,u=t*t,v=u*t;return(2*v-3*u+1)*B[i]+(v-2*u+t)*h*M[i]+(3*u-2*v)*B[i+1]+(v-u)*h*M[i+1]}
const TOP=5.3,LEDGE=31.3
const inner=(z,above,w,wall)=>{const ro=out(z);if(!above)return out(5.07)-wall;return Math.max(Math.min(LEDGE,ro-Math.min(w,1.6+(w-1.6)*Math.max(0,Math.min(1,(z-12)/12)))),23.8)}
const run=(name,w,wall,zc,F=100,NT=3)=>{
 const zs=[];for(let i=0;i<=8;i++)zs.push(TOP*i/8);for(let i=1;i<=8;i++)zs.push(TOP+4.7*i/8);for(let i=1;i<=22;i++)zs.push(10+35*i/22)
 const nz=zs.length-1,id=new Map(),X=[],nd=(i,j,u)=>{const k=i+','+j+(u?'u':'');return k} // nodes on a doubled grid
 const R=(iz,s,el)=>{const z=iz%2?(zs[(iz-1)/2]+zs[(iz+1)/2])/2:zs[iz/2],above=el>=8;const a=inner(z,above,w,wall),b=out(z);return[a+(b-a)*s,z]}
 // the ledge is a step inside: below it NT elements through the wall; above, the same NT for the common part plus LE for the ledge
 const els=[],node=(r,z)=>{const k=r.toFixed(5)+','+z.toFixed(5);if(!id.has(k)){id.set(k,X.length);X.push([r,z])}return id.get(k)}
 const add=(e,f0,f1)=>{const z0=zs[e],z1=zs[e+1],zm=(z0+z1)/2,p=(f,z)=>node(f(z),z);const fm=z=>(f0(z)+f1(z))/2;els.push([p(f0,z0),p(f1,z0),p(f1,z1),p(f0,z1),p(fm,z0),p(f1,zm),p(fm,z1),p(f0,zm)])}
 const cut=out(5.07)-wall,LE=3
 for(let e=0;e<nz;e++){const up=e>=8,mid=z=>{const a=inner(z,up,w,wall),b=out(z),t=Math.max(0,1-Math.max(0,z-TOP)/4.7);const c0=up?(cut-LEDGE)/(out(TOP)-LEDGE):0,c=up?c0*t+.5*(1-t):0;return a+(b-a)*c}
  for(let j=0;j<NT;j++)add(e,z=>mid(z)+(out(z)-mid(z))*j/NT,z=>mid(z)+(out(z)-mid(z))*(j+1)/NT)
  if(up)for(let j=0;j<LE;j++)add(e,z=>{const a=inner(z,1,w,wall);return a+(mid(z)-a)*j/LE},z=>{const a=inner(z,1,w,wall);return a+(mid(z)-a)*(j+1)/LE})}
 const n=X.length,ord=[...X.keys()].sort((a,b)=>X[a][1]-X[b][1]||X[a][0]-X[b][0]),pos=[];ord.forEach((v,i)=>pos[v]=i)
 let bw=0;for(const e of els){const q=e.map(v=>pos[v]);bw=Math.max(bw,Math.max(...q)-Math.min(...q))}bw=3*bw+3
 const sh=(a,b)=>{const s=[-1,1,1,-1],t=[-1,-1,1,1],N=[],Na=[],Nb=[];for(let i=0;i<4;i++){const S=1+s[i]*a,T=1+t[i]*b,Q=s[i]*a+t[i]*b-1;N[i]=S*T*Q/4;Na[i]=s[i]*T*(Q+S)/4;Nb[i]=t[i]*S*(Q+T)/4}
  N[4]=(1-a*a)*(1-b)/2;Na[4]=-a*(1-b);Nb[4]=-(1-a*a)/2;N[5]=(1+a)*(1-b*b)/2;Na[5]=(1-b*b)/2;Nb[5]=-b*(1+a);N[6]=(1-a*a)*(1+b)/2;Na[6]=-a*(1+b);Nb[6]=(1-a*a)/2;N[7]=(1-a)*(1-b*b)/2;Na[7]=-(1-b*b)/2;Nb[7]=-b*(1-a);return[N,Na,Nb]}
 const G=E/2/(1+NU),lam=E*NU/(1+NU)/(1-2*NU)
 const Bm=(e,a,b,m)=>{const[N,Na,Nb]=sh(a,b);let r=0,ra=0,rb=0,za=0,zb=0;e.forEach((v,i)=>{r+=N[i]*X[v][0];ra+=Na[i]*X[v][0];rb+=Nb[i]*X[v][0];za+=Na[i]*X[v][1];zb+=Nb[i]*X[v][1]});const J=ra*zb-rb*za,Q=[[],[],[],[],[],[]] // rr zz tt rz (cos), rt zt (sin); u cos, w cos, v sin
  for(let i=0;i<8;i++){const Nr=(Na[i]*zb-Nb[i]*za)/J,Nz=(Nb[i]*ra-Na[i]*rb)/J,n0=N[i]/r;Q[0].push(Nr,0,0);Q[1].push(0,Nz,0);Q[2].push(n0,0,m*n0);Q[3].push(Nz,Nr,0);Q[4].push(-m*n0,0,Nr-n0);Q[5].push(0,-m*n0,Nz)}return[Q,Math.abs(J)*r,r]}
 const g=[-Math.sqrt(1/3),Math.sqrt(1/3)],sum=new Map(),H=60,rc=out(zc),th0=5/rc
 const top=new Set(X.map((p,i)=>p[1]>44.99?i:-1)),U=new Float64Array(3*n) // displacement at angle 0
 const S0=els.map(()=>[-1,1].flatMap(()=>0)),pts=[];for(const[ei,e]of els.entries())for(const a of g)for(const b of g)pts.push({e,a,b,s:[0,0,0,0,0,0].map(()=>[])})
 for(let m=0;m<=H;m++){const N=3*n,K=new Float64Array(N*(bw+1)),f=new Float64Array(N)
  for(const e of els){for(const a of g)for(const b of g){const[Q,W]=Bm(e,a,b,m),c=[];const DB=[0,1,2,3,4,5].map(i=>Q[0].map((_,k)=>i<3?lam*(Q[0][k]+Q[1][k]+Q[2][k])+2*G*Q[i][k]:G*Q[i][k]))
    for(let i=0;i<24;i++){const I=3*pos[e[i/3|0]]+i%3;for(let j=0;j<24;j++){const J=3*pos[e[j/3|0]]+j%3;if(J>I)continue;let v=0;for(let k=0;k<6;k++)v+=Q[k][i]*DB[k][j];K[I*(bw+1)+I-J]+=v*W}}}
   // load on the outside face, straight inward
   const r1=X[e[1]],r2=X[e[2]],o1=Math.abs(r1[0]-out(r1[1]))<1e-6&&Math.abs(r2[0]-out(r2[1]))<1e-6;if(o1)for(const b of[-.7745967,0,.7745967]){const wt=b?5/9:8/9,[Ns]=sh(1,b);let z=0,r=0;e.forEach((v,i)=>{z+=Ns[i]*X[v][1];r+=Ns[i]*X[v][0]});if(Math.abs(z-zc)>5||z<Math.max(0,zc-5))continue;const dz=(r2[1]-r1[1])/2,cm=m?2*Math.sin(m*th0)/(m*Math.PI):th0/Math.PI
     e.forEach((v,i)=>{f[3*pos[v]]-=Ns[i]*wt*dz*r*cm*1})}}
  for(const v of top)if(v>=0)for(let k=0;k<3;k++){const I=3*pos[v]+k;K[I*(bw+1)]+=1e12}
  if(m===0)for(let i=0;i<n;i++)K[(3*i+2)*(bw+1)]+=1e3
  for(let i=0;i<N;i++){for(let j=Math.max(0,i-bw);j<=i;j++){let v=K[i*(bw+1)+i-j];for(let k=Math.max(0,i-bw,j-bw);k<j;k++)v-=K[i*(bw+1)+i-k]*K[j*(bw+1)+j-k];if(i===j)K[i*(bw+1)]=Math.sqrt(v);else K[i*(bw+1)+i-j]=v/K[j*(bw+1)]}}
  for(let i=0;i<N;i++){let v=f[i];for(let k=Math.max(0,i-bw);k<i;k++)v-=K[i*(bw+1)+i-k]*f[k];f[i]=v/K[i*(bw+1)]}
  for(let i=N-1;i>=0;i--){let v=f[i];for(let k=i+1;k<=Math.min(N-1,i+bw);k++)v-=K[k*(bw+1)+k-i]*f[k];f[i]=v/K[i*(bw+1)]}
  for(let i=0;i<N;i++)U[i]+=i%3<2?f[i]:0
  for(const p of pts){const[Q]=Bm(p.e,p.a,p.b,m),ep=Q.map(q=>q.reduce((s,v,i)=>s+v*f[3*pos[p.e[i/3|0]]+i%3],0));ep.forEach((v,k)=>p.s[k].push(v))}}
 // total force of the unit load, by the same points
 let P=0;for(const e of els){const r1=X[e[1]],r2=X[e[2]];if(Math.abs(r1[0]-out(r1[1]))>1e-6||Math.abs(r2[0]-out(r2[1]))>1e-6)continue;for(const b of[-.7745967,0,.7745967]){const wt=b?5/9:8/9,[Ns]=sh(1,b);let z=0,r=0;e.forEach((v,i)=>{z+=Ns[i]*X[v][1];r+=Ns[i]*X[v][0]});if(Math.abs(z-zc)>5)continue;P+=wt*(r2[1]-r1[1])/2*r*2*Math.sin(th0)}}
 const q=F/P;let best=[0],bi=[0];for(const p of pts)for(let a=0;a<=180;a+=4){const t=a*Math.PI/180,ep=p.s.map((c,k)=>c.reduce((s,v,m)=>s+v*(k<4?Math.cos(m*t):Math.sin(m*t)),0)*q),T=lam*(ep[0]+ep[1]+ep[2]),s=ep.map((v,k)=>k<3?T+2*G*v:G*v),vm=Math.sqrt(.5*((s[0]-s[1])**2+(s[1]-s[2])**2+(s[2]-s[0])**2)+3*(s[3]**2+s[4]**2+s[5]**2));if(vm>best[0]){const N=sh(p.a,p.b)[0];best=[vm,a,p.e.reduce((c,v,i)=>c+N[i]*X[v][0],0),p.e.reduce((c,v,i)=>c+N[i]*X[v][1],0)]}}
 let d=0,dc=0;for(let i=0;i<n;i++){d=Math.max(d,-U[3*pos[i]]*q);if(X[i][1]<=5.31&&X[i][0]<=cut+.01)dc=Math.max(dc,-U[3*pos[i]]*q)}
 const lim=48/best[0]*F;console.log(`${name}, spot at ${zc} up: ${best[0].toFixed(0)} MPa at ${best[3].toFixed(1)} up, r ${best[2].toFixed(1)}, ${best[1]} degrees round; moves in ${d.toFixed(2)}, beside the coil ${dc.toFixed(2)}; 48 MPa at ${lim.toFixed(0)} N, that is ${(lim*d*lim/F/2/1000).toFixed(2)} J`)}
const a=process.argv.slice(2);run(a[0],+a[1],+a[2],+a[3],100,+(a[4]??3))
