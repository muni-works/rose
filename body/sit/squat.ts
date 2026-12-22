// Stored squat with everything varied together. Arms move outward with the legs.
import{mj,xml,table}from'./sink.ts'
const D=Math.PI/180,O=mj.mjtObj,NB=mj.mjNBIAS,id=(m,t,n)=>mj.mj_name2id(m,t.value??t,n)
const sm1=t=>{const u=Math.max(0,Math.min(1,t));return u*u*(3-2*u)};export const CAP={h:36,k:36,a:23}
export function build(c){let x=xml({dt:.002});const L=c.L
 x=x.replaceAll('range="-110 50"',`range="${-L.hip} 50"`).replaceAll('range="0 128"',`range="0 ${L.knee}"`).replaceAll('range="-35 35"',`range="${-L.ankle} 45"`)
 for(const n of['l','r'])x=x.replace(`<body name="${n}lo"`,`<geom name="${n}seat" type="sphere" size=".045" contype="1" conaffinity="2" friction=".8 .01 .001"/><body name="${n}lo"`)
 for(const s of[1,-1]){const n=s>0?'l':'r';x=x.replace(`<geom type="capsule" fromto="0 ${s*.125} .19 0 ${s*.125} -.09" size=".03" mass="3.1" contype="0" conaffinity="0"/>`,`<body name="${n}ar" pos="0 ${s*.125} .206"><joint name="${n}j1" axis="0 -1 0" range="-100 210"/><joint name="${n}j2" axis="${s} 0 0" range="-30 170"/><geom type="capsule" fromto="0 0 -.015 0 0 -.295" size=".03" mass="3.1" contype="0" conaffinity="0"/><geom name="${n}hand" type="sphere" pos="0 0 -.40" size=".03" mass="0.001" contype="1" conaffinity="2"/></body>`)}
 x=x.replace(/<\/actuator>/,['l','r'].flatMap(n=>['j1','j2'].map(j=>`<general name="${n+j}" joint="${n+j}" gaintype="fixed" biastype="affine" gainprm="1" biasprm="0 0 0" forcerange="${j==='j1'?'-17 17':'-9 9'}"/>`)).join('')+'</actuator>')
 const m=mj.MjModel.from_xml_string(x);return{m,mass:[...m.body_mass],ipos:[...m.body_ipos],inr:[...m.body_inertia],rng:[...m.jnt_range]}}
export function run(B,c,v){const m=B.m,L=c.L,R1=v.k??1
 for(let i=0;i<B.mass.length;i++){m.body_mass[i]=B.mass[i]*v.mass;for(let j=0;j<3;j++){m.body_inertia[3*i+j]=B.inr[3*i+j]*v.mass;m.body_ipos[3*i+j]=B.ipos[3*i+j]}}
 const tb=id(m,O.mjOBJ_BODY,'torso');for(let j=0;j<3;j++)m.body_ipos[3*tb+j]+=v.com[j]
 for(let i=0;i<m.ngeom;i++)m.geom_friction[3*i]=v.mu
 for(let i=6;i<m.nv;i++)m.dof_frictionloss[i]=v.fr
 if(v.frr!==undefined)for(const n of['l','r'])for(const j of v.frj)m.dof_frictionloss[m.jnt_dofadr[id(m,O.mjOBJ_JOINT,n+j)]]=v.frr
 let ns=0;for(const n of['l','r'])for(const[j,w,e]of[['pitch',0,-L.hip],['knee',1,L.knee],['apitch',0,-L.ankle]])m.jnt_range[2*id(m,O.mjOBJ_JOINT,n+j)+w]=(e+v.st[ns++])*D
 const sl=v.slope*D;m.opt.gravity[0]=9.81*Math.sin(sl)*Math.cos(v.dir);m.opt.gravity[1]=9.81*Math.sin(sl)*Math.sin(v.dir);m.opt.gravity[2]=-9.81*Math.cos(sl)
 const d=new mj.MjData(m);mj.mj_setConst(m,d);mj.mj_resetData(m,d)
 const J=n=>m.jnt_qposadr[id(m,O.mjOBJ_JOINT,n)],V=n=>m.jnt_dofadr[id(m,O.mjOBJ_JOINT,n)],A=n=>id(m,O.mjOBJ_ACTUATOR,n),G=n=>id(m,O.mjOBJ_GEOM,n),q=d.qpos
 let s0=table(25,{x:v.cx});const names=['waist',...['l','r'].flatMap(s=>['roll','pitch','yaw','knee','apitch','aroll','j1','j2'].map(j=>s+j))],N=names.length,kd=names.map(n=>/j1|j2/.test(n)?n.slice(1):n==='waist'?'w':/roll|yaw/.test(n)?'z':n.endsWith('apitch')?'a':n.endsWith('knee')?'k':'h'),isA=names.map(n=>/apitch|aroll/.test(n)),KP=names.map((n,i)=>(isA[i]?268:n==='waist'?90:/j1|j2/.test(n)?60:300)*v.kp),KD=names.map((n,i)=>isA[i]?6.7:n==='waist'?5:/j1|j2/.test(n)?3:5)
 for(const[i,s]of['l','r'].entries()){q[J(s+'pitch')]=s0.h;q[J(s+'knee')]=s0.k;q[J(s+'apitch')]=s0.a;q[J(s+'yaw')]=v.yaw*D;q[J(s+'j1')]=v.arm[i][0]*D;q[J(s+'j2')]=v.arm[i][1]*D}
 const ft=id(m,O.mjOBJ_BODY,'lft');let xx=v.cx;for(let it=0;it<5;it++){s0=table(25,{x:xx});for(const s of['l','r']){q[J(s+'pitch')]=s0.h;q[J(s+'knee')]=s0.k;q[J(s+'apitch')]=s0.a}const th=-(s0.h+s0.k+s0.a);q[3]=Math.cos(th/2);q[5]=Math.sin(th/2);q[2]=.6;mj.mj_forward(m,d);const pb=3*id(m,O.mjOBJ_BODY,'pelvis');const real=d.subtree_com[pb]-d.xpos[3*ft]+m.opt.gravity[0]/9.81*(d.subtree_com[pb+2]-d.xpos[3*ft+2]);xx+=v.cx-real}/* the standing robot has balanced itself */q[2]+=.0385-d.xpos[3*ft+2];d.qvel[0]=v.vx;d.qvel[1]=v.vy
 const qi=names.map(J),vi=names.map(V),ai=names.map(A),z0=qi.map(i=>q[i]),limp=names.map(n=>(v.limp.includes('L')&&/^lj/.test(n))||(v.limp.includes('R')&&/^rj/.test(n))||(v.limp.includes('W')&&n==='waist')),capn={a:c.capA??23,k:36,h:36}
 for(let i=0;i<N;i++){const k=ai[i],a=NB*k,c0=capn[kd[i]];if(c0){m.actuator_forcerange[2*k]=-c0;m.actuator_forcerange[2*k+1]=c0}m.actuator_biasprm[a+1]=limp[i]?0:-KP[i];m.actuator_biasprm[a+2]=limp[i]?-.05:-KD[i]}
 const dl=v.delay,tbs=table(25,{x:c.x0??.03}),rows=[[0,tbs.h/D,tbs.k/D,tbs.a/D],[dl,tbs.h/D,tbs.k/D,tbs.a/D],...c.k.map(r=>[r[0]+dl,...r.slice(1)])],end=rows.at(-1)[0],off=v.cut??end+.4,T=off+(v.rest??1.6),at=(t,j)=>{let i=0;while(i<rows.length-2&&t>rows[i+1][0])i++;const a=rows[i],b=rows[i+1],u=Math.max(0,Math.min(1,(t-a[0])/Math.max(1e-6,b[0]-a[0])));return a[j]+(b[j]-a[j])*u*u*(3-2*u)}
 const X=d.xmat,bp=9*id(m,O.mjOBJ_BODY,'pelvis'),fl=G('floor'),wh={[G('head')]:'head',[G('chestm')]:'chest',[G('lseat')]:'seat',[G('rseat')]:'seat',[G('lknee')]:'knee',[G('rknee')]:'knee',[G('pelvis')]:'pelvis',[G('lhand')]:'hand',[G('rhand')]:'hand'},hit={},tq={h:0,k:0,a:0},dt=.002;const tb0=table(25,{x:c.x0??.03}),off0=[s0.h-tb0.h,0,s0.a-tb0.a],L0=Math.atan2(X[bp+2],X[bp+8]),ref0=-(tb0.h+tb0.k+tb0.a);let cut=false,hz=9,Tf=0
 for(let s=0,t=0;t<T;s++,t=s*dt){if(!cut&&t>=off){cut=true;for(let i=0;i<N;i++){const a=NB*ai[i];m.actuator_biasprm[a+1]=0;m.actuator_biasprm[a+2]=-.05;d.ctrl[ai[i]]=0}}
  const w0=(c.keep??1)*(1-sm1((t-dl-(c.t1??1.5))/(c.tb??.4)));let fba=0,fbh=0;if(!cut&&(c.gp||c.gh)){const L=Math.atan2(X[bp+2],X[bp+8])+v.imu*D,ref=-(at(t,1)+at(t,2)+at(t,3))*D+(L0-ref0)*w0,rate=d.qvel[4];const e=L-ref;fba=(c.gp??0)*e+(c.gd??0)*rate;fbh=(c.gh??0)*e}
  if(!cut)for(let i=0;i<N;i++){if(limp[i]){d.ctrl[ai[i]]=0;continue}const k=kd[i],g=k==='h'?at(t,1)*D+off0[0]*w0-fbh:k==='k'?at(t,2)*D+off0[1]*w0:k==='a'?at(t,3)*D+off0[2]*w0+fba:k==='j1'?(v.j1stay?z0[i]:z0[i]*(1-sm1(t-dl))+(c.j1??0)*D*sm1(t-dl)):k==='j2'?z0[i]+(45*D-z0[i])*sm1((t-dl)/.6):z0[i]*Math.max(0,1-t/.5)+(/yaw/.test(names[i])?(names[i][0]==='l'?1:-1)*(c.splay??0)*D*sm1((t-dl-.3)/((c.t1??1.5)-.3)):/roll/.test(names[i])&&names[i][1]==='r'?(names[i][0]==='l'?1:-1)*(c.hr??0)*D*sm1((t-dl-.3)/((c.t1??1.5)-.3)):0);d.ctrl[ai[i]]=KP[i]*g}
  mj.mj_step(m,d);if(s%5===0){const L=Math.atan2(X[bp+2],X[bp+8])/D;if(!Tf&&(L>45||L<-20))Tf=t}if(!cut)for(let i=0;i<N;i++){const k=kd[i];if(k in tq){const f=Math.abs(d.actuator_force[ai[i]]);if(f>tq[k])tq[k]=f}}
  for(const g of[G('lhand'),G('rhand')])if(s%10===0)hz=Math.min(hz,d.geom_xpos[3*g+2]-.03)
  if(s%5===0){const nc=d.ncon;if(nc){const con=d.contact;for(let i=0;i<nc;i++){const e=con.get(i),g=e.geom1===fl?e.geom2:e.geom1;e.delete();if(wh[g])hit[wh[g]]??=t}con.delete()}if(hit.head||hit.chest||hit.pelvis||X[bp+8]<.35)break}}
 const lean=Math.atan2(X[bp+2],X[bp+8])/D,ok=!hit.head&&!hit.chest&&!hit.pelvis&&X[bp+8]>=.35;const r={ok,lean,tf:Tf,dir:ok?'.':Math.abs(X[bp+5])>Math.abs(X[bp+2])*1.3?'S':lean>0?'F':'B',hit,tq,hz};d.delete();return r}
export function sampler(seed,tol,o={}){let s=seed*7919+3;for(let i=0;i<5;i++)s=(s*48271)%2147483647;const U=(a,b)=>{s=(s*48271)%2147483647;return a+(b-a)*s/2147483647}
 return()=>({mass:U(.92,1.08),com:[U(-.02,.02),U(-.01,.01),U(-.03,.03)],mu:U(.4,1),fr:U(0,1),slope:U(0,3),dir:U(-Math.PI,Math.PI),st:Array.from({length:6},()=>U(-tol,tol)),kp:U(.85,1.15),cx:U(.015,.05),vx:U(-.1,.1),vy:U(-.1,.1),yaw:U(-10,10),delay:U(.05,.12),arm:[[U(0,60),U(-20,20)],[U(0,60),U(-20,20)]].map(a=>[a[0],a[1]]),imu:U(-1,1),limp:'',...o})}
const X0=.036
export const foot=(B,t=0,h=0)=>{for(const n of['lfoot','rfoot']){const g=mj.mj_name2id(B.m,O.mjOBJ_GEOM.value??O.mjOBJ_GEOM,n);B.m.geom_pos[3*g]=(.066+t-h)/2;B.m.geom_size[3*g]=(.146+t+h)/2;B.m.geom_rbound[g]=.2}return B}
export const mk=(p)=>{const L={ankle:p.a,knee:p.k,hip:p.h},k=[],n=p.n??6;for(let i=1;i<=n;i++){const phi=25+i/(n+1)*85,q=table(phi,{x:p.x??X0});k.push([p.T*i/(n+1),q.h/D,phi,q.a/D])}k.push([p.T+(p.t2??0),-(p.h-(p.m??1)),p.k-(p.m??1),-(p.a-(p.m??1))]);return{L,k,capA:p.capA??19.5,keep:p.keep,t1:p.t1,tb:p.tb,gp:p.gp,gd:p.gd,gh:p.gh,splay:p.splay,hr:p.hr,x0:p.x}}
// the chosen squat; p overrides, v fixes values that are otherwise varied
export const BEST={a:45,k:124,h:99,x:.03,keep:1,gp:.5,gd:.1,T:2.8,t1:2.4,toe:15,heel:10}
// node squat.ts <seed> <runs> '{"fr":2}' '{"toe":0,"heel":0}'
if(process.argv[1]?.endsWith('squat.ts')){const p={...BEST,...JSON.parse(process.argv[5]??'{}')},c=mk(p),B=foot(build(c),p.toe/1e3,p.heel/1e3),sm=sampler(+(process.argv[2]??1),p.tol??2,JSON.parse(process.argv[4]??'{}')),n=+(process.argv[3]??20),q={sits:0,F:0,B:0,S:0,hip:0,knee:0,ankle:0}
 for(let i=0;i<n;i++){const r=run(B,c,sm());q.hip=Math.max(q.hip,r.tq.h);q.knee=Math.max(q.knee,r.tq.k);q.ankle=Math.max(q.ankle,r.tq.a);if(r.ok)q.sits++;else q[r.dir]++}
 console.log(`${q.sits} of ${n} end sitting; fell forward ${q.F}, back ${q.B}, sideways ${q.S}; peak N.m hip ${q.hip.toFixed(0)}, knee ${q.knee.toFixed(0)}, ankle ${q.ankle.toFixed(1)}`)}
