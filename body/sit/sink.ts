// Head-off damped sink of rose mini: all joints only damp. MuJoCo 4.2.0 (official WASM). Units m, kg, s. Lengths from body/loon/mini, masses budget at 24.5 kg.
import load from '@mujoco/mujoco'
export const mj=await load();const D=Math.PI/180
const HR=[.048,-.03],HP=[.079,-.126],YAW=-.196,KN=-.316,AN=-.534,FL=-.572
// k = winding heat per (N.m)^2 at the output, from body/power
const K={RS06:.377,RS02:.721,RS00:1.335},R=.82
// BODY=narrow: box check of body/chest-plan/NARROW.md, shoulders 65 mm higher 383 mm across, neck 110 mm higher; above the lock 1.9 kg for safety (skul: head 1.5 at most, 1.16 expected; gryp: motor and lock 0.4). m and kg; the 0.35 kg more in the chest are a guess. The chest's weight rises 22 mm (hand estimate: battery, nerv and blowers stay down), its outer box by more
export const SHAPE=process.env.BODY==='narrow'?{chestZ:.22,chestH:.135,chestM:5.18,chestMZ:+(process.env.CHESTMZ??.207),headZ:+(process.env.HEADZ??.426),headM:+(process.env.HEADM??1.9),armY:.148,armZ:.259,knobY:.11,knobZ:.271}:{chestZ:.185,chestH:.10,chestM:4.83,chestMZ:.185,headZ:.39,headM:1.5,armY:.125,armZ:.206,knobY:.12,knobZ:.206}
const Q=SHAPE,rnd=x=>+x.toFixed(4);export const FIXED_ARM=s=>`<geom type="capsule" fromto="0 ${s*Q.armY} ${rnd(Q.armZ-.016)} 0 ${s*Q.armY} ${rnd(Q.armZ-.296)}" size=".03" mass="3.1" contype="0" conaffinity="0"/>`
const block=process.env.STEP?.split(',').map(Number)
// STEP="x,y,half length,half width,height" in m: a low block on the floor, for a threshold or a rug edge under one foot
export const STEP=block?`<geom name="step" type="box" pos="${block[0]} ${block[1]} ${block[4]/2}" size="${block[2]} ${block[3]} ${block[4]/2}" contype="2" conaffinity="1" friction=".8 .01 .001"/>`:''
export const STEP_HEIGHT=block?.[4]??0
export const DEF={roll:12,pitch:8,yaw:5,knee:8,ank:5,waist:5,limp:'',mu:.8,arms:true,scale:1}
export function xml(o){const c={...DEF,...o},leg=(s,n)=>{const L=c.limp===n?0:1
 const g=(t)=>`<geom contype="1" conaffinity="2" friction="${c.mu} .01 .001" rgba=".5 .5 .5 1" ${t}/>`
 return `<body name="${n}arm" pos="0 ${s*HR[0]} ${HR[1]}"><joint name="${n}roll" axis="1 0 0" range="${s>0?'-24 48':'-48 24'}"/>
 <inertial pos="0 ${s*.03} -.08" mass=".87" diaginertia=".001 .001 .001"/>
 <body name="${n}th" pos="0 ${s*(HP[0]-HR[0])} ${HP[1]-HR[1]}"><joint name="${n}pitch" axis="0 1 0" range="-110 50"/><inertial pos="0 0 -.07" mass="1.0" diaginertia=".002 .002 .001"/>
 ${g(`name="${n}thg" type="capsule" fromto="0 0 -.01 0 0 -.15" size=".042"`)}
 <body name="${n}lo" pos="0 0 ${YAW-HP[1]}"><joint name="${n}yaw" axis="0 0 1" range="-45 45"/><inertial pos="0 0 -.1" mass="1.0" diaginertia=".002 .002 .001"/>
 <body name="${n}sh" pos="0 0 ${KN-YAW}"><joint name="${n}knee" axis="0 1 0" range="0 128"/><inertial pos="0 0 -.11" mass="1.06" diaginertia=".005 .005 .001"/>
 ${g(`name="${n}knee" type="sphere" size=".045"`)} ${g(`name="${n}shg" type="capsule" fromto="0 0 -.06 0 0 -.17" size=".036"`)}
 <body name="${n}ft" pos="0 0 ${AN-KN}"><joint name="${n}apitch" axis="0 1 0" range="-35 35"/><joint name="${n}aroll" axis="1 0 0" range="-20 20"/><inertial pos=".03 0 -.025" mass=".35" diaginertia=".0004 .0008 .0008"/>
 ${g(`name="${n}foot" type="box" pos=".033 0 -.028" size=".073 .034 .010"`)}</body></body></body></body></body>`}
 const v=(n,j,d,p,l)=>`<general name="${n}" joint="${j}" gaintype="fixed" biastype="affine" gainprm="1" biasprm="0 0 ${-(c.limp===l||c.limp===n?1e-4:d*c.scale)}" forcerange="${-p} ${p}"/>`
 const legA=n=>[v(n+'roll',n+'roll',c.roll,36,n),v(n+'pitch',n+'pitch',c.pitch,36,n),v(n+'yaw',n+'yaw',c.yaw,36,n),v(n+'knee',n+'knee',c.knee,36,n),v(n+'apitch',n+'apitch',2*c.ank*R*R,28*R,n),v(n+'aroll',n+'aroll',2*c.ank*R*R,28*R,n)].join('')
 const cg=t=>`<geom contype="1" conaffinity="2" friction="${c.mu} .01 .001" ${t}/>`
 return `<mujoco><option timestep="${c.dt??.001}" integrator="implicitfast" gravity="0 0 -9.81"/><compiler angle="degree" autolimits="true"/>
 <default><joint damping=".05" armature=".01" solreflimit=".004 1"/><geom solref=".004 1" condim="4"/></default>
 <worldbody><geom name="floor" type="plane" size="5 5 .1" contype="2" conaffinity="1" friction="${c.mu} .01 .001"/>${STEP}
 <body name="pelvis" pos="0 0 .572"><freejoint name="root"/><inertial pos="-.005 0 -.005" mass="2.65" diaginertia=".012 .004 .012"/>
 ${cg('name="pelvis" type="box" pos="0 0 -.005" size=".044 .09 .068"')}
 <body name="torso" pos="0 0 0"><joint name="waist" axis="0 0 1" range="-90 90"/>
 <geom name="chestm" type="box" pos="0 0 ${Q.chestZ}" size=".055 .095 ${Q.chestH}" mass="0" contype="1" conaffinity="2"/>
 <geom name="chestw" type="box" pos="0 0 ${Q.chestMZ}" size=".055 .095 .10" mass="${Q.chestM}" contype="0" conaffinity="0"/>
 <geom name="head" type="ellipsoid" pos=".004 0 ${Q.headZ}" size=".085 .075 .097" mass="${Q.headM}" contype="1" conaffinity="2"/>
 ${[1,-1].map(s=>`${FIXED_ARM(s)}<geom type="sphere" pos="0 ${s*Q.knobY} ${Q.knobZ}" size=".04" mass=".38" contype="0" conaffinity="0"/>`).join('')}
 </body>${leg(1,'l')}${leg(-1,'r')}</body></worldbody>
 <actuator>${legA('l')}${legA('r')}${v('waist','waist',c.waist,17,'waist')}</actuator></mujoco>`}
// planar leg: ankle at (dx,dz) from the hip pitch axis -> pitch, knee, ankle (foot flat, trunk upright)
const ik=(dx,dz)=>{const a=.19,b=.218,r=Math.min(Math.hypot(dx,dz),.4079),k=Math.PI-Math.acos((a*a+b*b-r*r)/(2*a*b)),q=Math.atan2(-dx,-dz)-Math.asin(b*Math.sin(k)/r);return[q,k,-(q+k)]}
export function run(o){const c={...DEF,...o},m=mj.MjModel.from_xml_string(xml(o)),d=new mj.MjData(m)
 const nm=(t,n)=>mj.mj_name2id(m,t.value??t,n),J=n=>m.jnt_qposadr[nm(mj.mjtObj.mjOBJ_JOINT,n)],V=n=>m.jnt_dofadr[nm(mj.mjtObj.mjOBJ_JOINT,n)],G=n=>nm(mj.mjtObj.mjOBJ_GEOM,n),B=n=>nm(mj.mjtObj.mjOBJ_BODY,n)
 const names=['waist',...['l','r'].flatMap(s=>['roll','pitch','yaw','knee','apitch','aroll'].map(j=>s+j))]
 const kn=(c.k0??25)*D,H=Math.sqrt(.19**2+.218**2+2*.19*.218*Math.cos(kn))
 const pose=(dx,dy)=>{mj.mj_resetData(m,d);const q=d.qpos;const rho=dy
  for(const[s,n]of[[1,'l'],[-1,'r']]){const st=n==='l',fx=dx+(st?(c.sx??0):-(c.sx??0)+(c.lift?(c.fwd??0):0)),lift=!st?(c.lift??0):0,[a,k,an]=ik(fx,-H+lift+(c.sx?H-Math.sqrt(H*H-c.sx**2):0))
   q[J(n+'roll')]=rho;q[J(n+'pitch')]=a;q[J(n+'knee')]=k;q[J(n+'apitch')]=an;q[J(n+'aroll')]=-rho;q[J(n+'yaw')]=(c.yaw0??0)*D}
  q[J('waist')]=(c.waist0??0)*D;q[2]=.572;mj.mj_forward(m,d);const z=d.xpos[3*B('lft')+2];q[2]+=.0385-z;mj.mj_forward(m,d);const P=d.subtree_com,l=[d.xpos[3*B('lft')],d.xpos[3*B('lft')+1]],r=[d.xpos[3*B('rft')],d.xpos[3*B('rft')+1]]
  const cx=c.lift?l[0]:(l[0]+r[0])/2;return[P[3]-cx,P[4]-l[1]]}
 // put the weight c.cx metres in front of the ankles (0.033 is mid foot), and c.cy to the side of the left foot when on one leg
 let lo=-.2,hi=.2;const cy=()=>{if(!c.lift)return 0;let a=-.35,b=.35;for(let i=0;i<30;i++){const t=(a+b)/2;pose((lo+hi)/2,t)[1]<-(c.cy??0)?a=t:b=t}return(a+b)/2};let ry=0
 for(let r=0;r<3;r++){ry=cy();lo=-.2;hi=.2;for(let i=0;i<30;i++){const t=(lo+hi)/2;pose(t,ry)[0]>(c.cx??.03)?lo=t:hi=t}}
 const chk=pose((lo+hi)/2,ry);if(c.debug)console.log('com',chk.map(v=>v.toFixed(3)),'roll',ry/D,'mass',m.body_subtreemass[0].toFixed(2),'q',[...d.qpos].map(v=>v.toFixed(2)).join(' '))
 const v=d.qvel;v[0]=c.vx??0;v[1]=c.vy??0;v[5]=c.wz??0
 const dt=c.dt??.001,watch=['lknee','rknee','pelvis','chestm','head'],gi=watch.map(G),floor=G('floor'),hit={};let prev=null,prev2=null,first=null,pk=0,pm=0,draw=0,wm=0,wn='',E=0,drop=0,fold=null,lean45=null,sat=0,stop=1e9
 const vd=names.map(V),ai=names.map(n=>nm(mj.mjtObj.mjOBJ_ACTUATOR,n)),two=names.map(n=>/apitch|aroll/.test(n)),kk=names.map((n,i)=>two[i]?2*K.RS00/(4*R*R):n==='waist'?K.RS02:K.RS06),pkT=names.map((n,i)=>two[i]?28*R:n==='waist'?17:36),ql=J('lknee'),qr=J('rknee'),bp=B('pelvis')
 const X=d.xmat,gx=d.geom_xpos,qp=d.qpos,qv=d.qvel,af=d.actuator_force;const tilt=()=>{const i=9*bp,x=X[i+2],y=X[i+5],z=X[i+8];return{lean:Math.acos(Math.max(-1,Math.min(1,z)))/D,ang:Math.atan2(y,x)/D}}
 const en=()=>{mj.mj_energyPos?.(m,d);mj.mj_energyVel?.(m,d);return[d.energy[0],d.energy[1]]};const e0=en();let t=0
 // stored sit: after c.sit.delay of damping, joints follow a table from where they are to a crouch; nothing but joint angles is used
 const sit=c.sit,q0=[],tgt=new Float64Array(names.length);const limp=n=>c.limp===n||(c.limp&&c.limp!=='waist'&&n[0]===c.limp)
 const kp=n=>limp(n)?0:(/apitch|aroll/.test(n)?(sit.akp??200)*1.34:/waist/.test(n)?sit.kp*.3:sit.kp),kd=n=>limp(n)?1e-4:sit.kd*(/apitch|aroll/.test(n)?1.34:1)
 let hold=null,maxlean=0,mode=0,holdT=null
 for(let s=0;s*dt<(c.T??4)&&t<stop;s++){t=s*dt
  if(sit&&t>=sit.delay){if(!mode){mode=1;names.forEach((n,i)=>{q0[i]=qp[J(n)];m.actuator_biasprm[mj.mjNBIAS*ai[i]+1]=-kp(n);m.actuator_biasprm[mj.mjNBIAS*ai[i]+2]=-kd(n)})}
   const u=Math.min(1,(t-sit.delay)/sit.time),w=u*u*(3-2*u),b=Math.min(1,(t-sit.delay)/(sit.blend??.3)),bl=b*b*(3-2*b),P=table(25+(sit.knee-25)*w,sit),P0=table(25,sit);names.forEach((n,i)=>{const g=n==='waist'?0:n.endsWith('knee')?P.k:n.endsWith('apitch')?P.a:n.endsWith('pitch')?P.h:0;const g0=n==='waist'?0:n.endsWith('knee')?P0.k:n.endsWith('apitch')?P0.a:n.endsWith('pitch')?P0.h:0;tgt[i]=sit.keep?g+(q0[i]-g0)*(1-(1-sit.keep)*w):q0[i]+(g-q0[i])*bl;d.ctrl[ai[i]]=mode<2?kp(n)*tgt[i]:0})
   if(sit.off&&t>sit.delay+sit.time+sit.off&&mode===1){mode=2;names.forEach((n,i)=>{d.ctrl[ai[i]]=0;m.actuator_biasprm[mj.mjNBIAS*ai[i]+1]=0;m.actuator_biasprm[mj.mjNBIAS*ai[i]+2]=limp(n)?0:-(sit.offkd??3)});sit.at={...tilt(),pz:d.xpos[3*bp+2]}}}
  if(mode<2){const L=tilt().lean;if(L>maxlean)maxlean=L}
  mj.mj_step(m,d);const z=gi.map(g=>gx[3*g+2])
  let P=0,Pm=0;for(let i=0;i<names.length;i++){const w=qv[vd[i]],q=af[ai[i]],me=-q*w,h=kk[i]*q*q;Pm+=me;P+=me-h;if(Math.abs(w)>wm){wm=Math.abs(w);wn=names[i]}if(Math.abs(q)>.99*pkT[i])sat+=dt}
  if(P>pk)pk=P;if(-P>draw)draw=-P;if(sit&&mode<2&&t>sit.delay+sit.time+(sit.off??1)-.1)hold=-P;if(Pm>pm)pm=Pm;E+=Pm*dt
  const T=tilt();if(lean45===null&&T.lean>45)lean45={t,k:Math.min(qp[ql],qp[qr])/D,...T}
  if(fold===null&&Math.max(qp[ql],qp[qr])/D>100)fold={t,...T,pz:d.xpos[3*bp+2]}
  const nc=d.ncon;if(nc){const con=d.contact;for(let i=0;i<nc;i++){const k=con.get(i),a=k.geom1,b=k.geom2;k.delete();const g=a===floor?b:a,w=gi.indexOf(g);if(w>=0&&!hit[watch[w]]){hit[watch[w]]={t,v:prev2?(prev2[w]-prev[w])/dt:0,...T};first??={n:watch[w],t,...T,kl:qp[ql]/D,kr:qp[qr]/D};if(watch[w]==='head')stop=t+.3}}con.delete()}
  prev2=prev;prev=z}
 const e=tilt(),e1=en(),r={first,hit,pk,pm,draw,wm,wn,E,fold,lean45,end:{t,...e,pz:d.xpos[3*bp+2]},sat,hold,maxlean,at:sit?.at,bal:[e0[0]-e1[0],e0[1]-e1[1]]};d.delete();m.delete();return r}
export const dir=t=>!t?'-':t.lean<15?'level':Math.abs(t.ang)<45?'forward':Math.abs(t.ang)>135?'back':t.ang>0?'left':'right'
// crouch table: foot flat, weight c.x in front of the ankle; shin leans up to 32 deg, trunk leans as needed
const memo=new Map();export function table(phi,sit){const key=Math.round(phi*2)/2+'|'+(sit.x??.035);if(memo.has(key))return memo.get(key);phi=Math.round(phi*2)/2*D;const be=Math.min(32*D,phi*.5),X=sit.x??.035
 const f=th=>{const kx=.218*Math.sin(be),hx=kx-.19*Math.sin(phi-be),leg=2*(.35*.03+1.06*(kx*.5)+1.0*(hx+(kx-hx)*.53)+1.0*(hx+(kx-hx)*.37)),z=z=>hx+Math.sin(th)*(z+.126);return(leg+2*.87*z(-.11)+2.65*z(-.005)+Q.chestM*z(Q.chestMZ)+Q.headM*z(Q.headZ)+6.2*z(Q.armZ-.156)+.76*z(Q.knobZ))/(18.17+Q.headM+Q.chestM)-X}
 let a=-.5,b=1.5;for(let i=0;i<40;i++){const t=(a+b)/2;f(t)<0?a=t:b=t}const o={k:phi,a:-be,h:be-phi-a,th:a/D};memo.set(key,o);return o}
export const STARTS={'standing, weight 10 mm ahead of ankle':{cx:.01},'standing, 30 mm':{cx:.03},'standing, 50 mm':{cx:.05},'half step, both feet down, walking 0.2 m/s':{sx:.075,vx:.2},'half step, other foot 40 mm up, 0.2 m/s':{lift:.04,fwd:.05,cy:.03,vx:.2},'one leg, balanced':{lift:.04},'turn: hips 15, waist 20 deg, 0.5 rad/s':{yaw0:15,waist0:20,wz:.5}}
