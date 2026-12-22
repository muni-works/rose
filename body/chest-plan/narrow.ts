// Mini, narrow shoulder: smallest air between the arm and the body, simple shapes. mm, deg. x forward, y left, z up.
// Body: chest and hips as rounded boxes, thigh as a capsule. Arm: upper and forearm as capsules with lymb's outer sizes (arm E).
const D=Math.PI/180,C=Math.cos(10*D),S=Math.sin(10*D)
const box=(p,c,h,r)=>{const q=p.map((v,i)=>Math.abs(v-c[i])-(h[i]-r));return Math.hypot(...q.map(v=>Math.max(v,0)))+Math.min(Math.max(...q),0)-r}
const seg=(p,a,b)=>{const d=b.map((v,i)=>v-a[i]),l=d.reduce((s,v)=>s+v*v,0),t=Math.max(0,Math.min(1,p.reduce((s,v,i)=>s+(v-a[i])*d[i],0)/l));return Math.hypot(...p.map((v,i)=>v-a[i]-t*d[i]))}
const BODY={chest:p=>box(p,[0,0,155],[67,94,75],22),hips:p=>box(p,[0,0,-5],[58,98,70],30),thigh:p=>seg(p,[0,79,-120],[0,79,-316])-42}
const rot=(v,u,a)=>{const c=Math.cos(a),s=Math.sin(a),k=v[0]*u[0]+v[1]*u[1]+v[2]*u[2],x=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];return v.map((w,i)=>w*c+x[i]*s+u[i]*k*(1-c))}
// j1: + forward/up. out: J2, degrees outward from 10 deg inward lean. j3: forearm roll, j4: elbow
export const arm=(o,j1,out,j3=0,j4=0)=>{const u=[0,C,-S],P=[0,o.face+o.near*C,261-o.near*S];let d=[0,-S,-C],e=[1,0,0]
 d=rot(d,e,out*D);let f=e,n=rot([0,C,-S],e,out*D);f=rot(f,d,j3*D);n=rot(n,d,j3*D);let g=rot(d,n,-j4*D)
 const R=v=>rot(v,u,-j1*D);d=R(d);g=R(g);const E=P.map((v,i)=>v+175*d[i]),H=E.map((v,i)=>v+(o.hand?293:186)*g[i]);return{P,E,H,d}}
const gap=(o,q)=>{let m={g:1e9};const pt=(a,b,r,nm,t0)=>{for(let t=t0;t<=1.0001;t+=.05){const p=a.map((v,i)=>v+t*(b[i]-v));for(const k in BODY){const g=BODY[k](p)-r;if(g<m.g)m={g,arm:nm,body:k}}}};pt(q.P,q.E,32,'upper arm',.3);pt(q.E,q.H,27,'forearm',0);return m}
const O={'today, new chest':{face:110.5,near:91.5},'my pick':{face:78.5,near:89},'narrow':{face:78.5,near:63}}
for(const near of[63,71,79,89]){const o={face:78.5,near,hand:1},g=gap(o,arm(o,0,10)),w=2*(78.5+near*C+43)
 const up=gap({...o},arm(o,0,13));let ax=78.5+near*C;const flank=ax-32-94
 const reach=min=>{let f=1e9;for(let j1=0;j1<=90;j1+=5)for(let out=min+10;out<=40;out+=3)for(let j3=-120;j3<=150;j3+=10)for(let j4=30;j4<=130;j4+=10){const q=arm(o,j1,out,j3,j4);if(q.H[2]<60||q.H[2]>260||q.H[0]<80||q.H[1]>f)continue;if(gap(o,q).g>=8)f=q.H[1]}return -f}
 let lean=null;for(let a=0;a<12;a+=.5)if(gap(o,arm(o,0,10+a)).g>=8){lean=a;break}
 console.log(`J2 axis ${near}: ${w.toFixed(0)} mm wide | limp arm straight down: ${g.g.toFixed(0)} mm to ${g.body} | lean for 8 mm: ${lean} deg | upper arm to chest side ${flank.toFixed(0)} mm | hand past middle: stop at -4: ${reach(-4).toFixed(0)}, stop at that lean: ${reach(lean).toFixed(0)}`)}
