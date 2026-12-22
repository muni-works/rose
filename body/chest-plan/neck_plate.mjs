// Neck plate for neck 2a, lip ring's load in a hard fall. Plate bending only, nominal, screw holes not in it. DO NOT MAKE.
// node neck_plate.mjs test                 square plate against the book value
// node neck_plate.mjs 0,45,90 2 10         directions (0 = front), mesh 1 or 2, thickness in mm
// node neck_plate.mjs 0,45,90 2 10 feet     posts with a foot under the plate, held only at two screws per foot, prints each foot's force
// Kirchhoff plate, ACM rectangles. Neck plate 116 x 114 x t, hole r40, corners cut 6, held at four posts, lip ring's load on r R.
const E=69000,nu=.33
const terms=[[0,0],[1,0],[0,1],[2,0],[1,1],[0,2],[3,0],[2,1],[1,2],[0,3],[3,1],[1,3]]
const p=(x,y,dx,dy)=>terms.map(([a,b])=>{let c=1;for(let i=0;i<dx;i++)c*=a-i;for(let i=0;i<dy;i++)c*=b-i;return c===0?0:c*x**(a-dx)*y**(b-dy)})
const inv=A=>{const n=A.length,M=A.map((r,i)=>[...r,...r.map((_,j)=>i===j?1:0)]);for(let i=0;i<n;i++){let k=i;for(let j=i;j<n;j++)if(Math.abs(M[j][i])>Math.abs(M[k][i]))k=j;[M[i],M[k]]=[M[k],M[i]];const d=M[i][i];for(let j=0;j<2*n;j++)M[i][j]/=d;for(let r=0;r<n;r++)if(r!==i&&M[r][i]){const f=M[r][i];for(let j=0;j<2*n;j++)M[r][j]-=f*M[i][j]}}return M.map(r=>r.slice(n))}
export function solve({LX,LY,nx,ny,t,inside,fix,loads}){const hx=LX/nx,hy=LY/ny,D=E*t**3/12/(1-nu*nu),Dm=[[D,nu*D,0],[nu*D,D,0],[0,0,D*(1-nu)/2]]
 const c=[[-hx/2,-hy/2],[hx/2,-hy/2],[hx/2,hy/2],[-hx/2,hy/2]],Ci=inv(c.flatMap(([x,y])=>[p(x,y,0,0),p(x,y,0,1),p(x,y,1,0)])) // w, wy, wx
 const Bat=(x,y)=>{const k=[p(x,y,2,0),p(x,y,0,2),p(x,y,1,1).map(v=>2*v)];return k.map(r=>Ci[0].map((_,j)=>r.reduce((s,v,i)=>s+v*Ci[i][j],0)))}
 const K=Array.from({length:12},()=>new Float64Array(12)),g=[[-.7745966692,5/9],[0,8/9],[.7745966692,5/9]];for(const[a,wa]of g)for(const[b,wb]of g){const B=Bat(a*hx/2,b*hy/2);for(let i=0;i<12;i++)for(let j=0;j<12;j++){let s=0;for(let u=0;u<3;u++)for(let v=0;v<3;v++)s+=B[u][i]*Dm[u][v]*B[v][j];K[i][j]+=s*wa*wb*hx*hy/4}}
 const id=(i,j)=>i*(ny+1)+j,N=(nx+1)*(ny+1)*3,bw=3*(ny+3),A=new Float64Array(N*(bw+1)),F=new Float64Array(N),el=[],used=new Uint8Array(N/3)
 for(let i=0;i<nx;i++)for(let j=0;j<ny;j++){const x=-LX/2+(i+.5)*hx,y=-LY/2+(j+.5)*hy;if(!inside(x,y))continue;const n=[id(i,j),id(i+1,j),id(i+1,j+1),id(i,j+1)],e=n.flatMap(q=>[3*q,3*q+1,3*q+2]);el.push([x,y,e]);n.forEach(q=>used[q]=1);for(let a=0;a<12;a++)for(let b=0;b<12;b++)if(e[a]>=e[b])A[e[a]*(bw+1)+e[a]-e[b]]+=K[a][b]}
 const xy=q=>[-LX/2+Math.floor(q/(ny+1))*hx,-LY/2+(q%(ny+1))*hy]
 for(let q=0;q<N/3;q++){if(!used[q])for(let k=0;k<3;k++)A[(3*q+k)*(bw+1)]+=1;else if(fix(...xy(q)))A[3*q*(bw+1)]+=1e10}
 for(const[x,y,f]of loads){let b=[1e9];for(let q=0;q<N/3;q++)if(used[q]){const[a,c]=xy(q),d=(a-x)**2+(c-y)**2;if(d<b[0])b=[d,q]}F[3*b[1]]+=f}
 for(let i=0;i<N;i++){const lo=Math.max(0,i-bw);for(let j=lo;j<=i;j++){let s=A[i*(bw+1)+i-j];const l2=Math.max(lo,j-bw);for(let k=l2;k<j;k++)s-=A[i*(bw+1)+i-k]*A[j*(bw+1)+j-k];A[i*(bw+1)+i-j]=i===j?Math.sqrt(s):s/A[j*(bw+1)]}}
 for(let i=0;i<N;i++){let s=F[i];for(let k=Math.max(0,i-bw);k<i;k++)s-=A[i*(bw+1)+i-k]*F[k];F[i]=s/A[i*(bw+1)]}for(let i=N-1;i>=0;i--){let s=F[i];for(let k=i+1;k<=Math.min(N-1,i+bw);k++)s-=A[k*(bw+1)+k-i]*F[k];F[i]=s/A[i*(bw+1)]}
 const B0=Bat(0,0);let best=[];for(const[x,y,e]of el){const k=B0.map(r=>r.reduce((s,v,i)=>s+v*F[e[i]],0)),M=Dm.map(r=>r.reduce((s,v,i)=>s+v*k[i],0)).map(v=>6*v/t/t),vm=Math.sqrt(M[0]**2-M[0]*M[1]+M[1]**2+3*M[2]**2);best.push([vm,x,y])}
 const R=[];for(let q=0;q<N/3;q++)if(used[q]&&fix(...xy(q)))R.push([...xy(q),-1e10*F[3*q]]);let wm=0;for(let q=0;q<N/3;q++)if(used[q])wm=Math.max(wm,Math.abs(F[3*q]));return{R,best:best.sort((a,b)=>b[0]-a[0]),w:wm,D}}
const mode=process.argv[2]
if(mode==='test'){const r=solve({LX:100,LY:100,nx:40,ny:40,t:5,inside:()=>true,fix:(x,y)=>Math.abs(Math.abs(x)-50)<.01||Math.abs(Math.abs(y)-50)<.01,loads:[[0,0,1000]]});console.log('square, centre load: w',r.w.toFixed(4),'book',(.0116*1000*1e4/r.D).toFixed(4))}
else{const s=+(process.argv[3]??1),t=+(process.argv[4]??10);const feet=process.argv[5]==='feet',C=[[1,1],[1,-1],[-1,1],[-1,-1]],scr=C.flatMap(([a,b])=>[[a*41.5,b*49],[a*50.5,b*49]]);const posts=[[49,57],[49,-57],[-49,57],[-49,-57]]
 for(const dir of mode.split(',').map(Number)){const L=[],m=13,f1=1680,f2=880;for(let k=0;k<m;k++){const a=(dir-45+90*k/(m-1))*Math.PI/180;L.push([46*Math.cos(a),46*Math.sin(a),f1/m]);L.push([-46*Math.cos(a),-46*Math.sin(a),-f2/m])}
 const r=solve({LX:116,LY:114,nx:40*s,ny:38*s,t,inside:(x,y)=>Math.hypot(x,y)>40&&Math.abs(x)+Math.abs(y)<109,fix:(x,y)=>feet?scr.some(([a,b])=>Math.hypot(x-a,y-b)<=3.3):posts.some(([a,b])=>Math.abs(x-a)<=6&&Math.abs(y-b)<=3.1),loads:L})
 const far=r.best.filter(([,x,y])=>!(feet?Math.abs(x)>34&&Math.abs(y)>39:posts.some(([a,b])=>Math.abs(x-a)<10&&Math.abs(y-b)<8)))
 console.log(`dir ${dir} mesh ${s} t ${t}: most ${far[0].map(v=>v.toFixed(0)).join(' @ ')}, at posts ${r.best[0].map(v=>v.toFixed(0)).join(' @ ')}, w ${r.w.toFixed(2)} mm`+(feet?', on the plate by foot FL FR BL BR '+C.map(([a,b])=>r.R.filter(([x,y])=>a*x>0&&b*y>0).reduce((q,v)=>q+v[2],0).toFixed(0)).join(' ')+' N':''))}}
