// measure-loft.mjs <drawing's exported document.vcad> <part.stl> [step=1] : exported STL against the drawing, without the exporter's own kernel.
// The shared part measuring tool, extended by lofts between parallel outlines with the same number of corners.
// The drawing's tree is evaluated as exact point membership. Three checks:
//  edges   : every triangle edge has exactly one partner the other way round
//  surface : points on every triangle (<=step apart); distance to the drawing's surface
//  volume  : lines along x, y and z; every stretch between crossings must agree with the drawing
import {readFileSync} from "node:fs";
import {Worker,isMainThread,parentPort,workerData} from "node:worker_threads";
import {fileURLToPath} from "node:url";
const [docf,stlf,st]=process.argv.slice(2),PARTS=+(process.env.PARTS||8),PART=isMainThread?-1:workerData,STEP=+(st||0.25),doc=JSON.parse(readFileSync(docf)),N=doc.nodes;
const rad=Math.PI/180;
const cs=o=>{const a=[o.x,o.y,o.z].map(v=>v*rad);return a.map(v=>[Math.cos(v),Math.sin(v)])};
// box round every node, only to answer "outside" sooner. Unknown or endless: no box
const INF=[-1/0,-1/0,-1/0,1/0,1/0,1/0],hull=P=>{const b=[1/0,1/0,1/0,-1/0,-1/0,-1/0];for(const p of P)for(let k=0;k<3;k++){b[k]=Math.min(b[k],p[k]);b[k+3]=Math.max(b[k+3],p[k])}return b},boxes=new Map();
const box=id=>{if(boxes.has(id))return boxes.get(id);const o=N[id].op;let b=INF;switch(o.type){
 case"Cube":b=[0,0,0,o.size.x,o.size.y,o.size.z];break;
 case"Cylinder":b=[-o.radius,-o.radius,0,o.radius,o.radius,o.height];break;
 case"Sphere":b=[-1,-1,-1,1,1,1].map(v=>v*o.radius);break;
 case"Translate":{const c=box(o.child),{x,y,z}=o.offset;b=c.map((v,k)=>v+[x,y,z][k%3]);break}
 case"Rotate":{const c=box(o.child);if(c.every(Number.isFinite)){const[[cx,sx],[cy,sy],[cz,sz]]=cs(o.angles);b=hull([0,1,2,3,4,5,6,7].map(i=>{let x=c[i&1?3:0],y=c[i&2?4:1],z=c[i&4?5:2],t=y*cx-z*sx;z=y*sx+z*cx;y=t;t=x*cy+z*sy;z=-x*sy+z*cy;x=t;t=x*cz-y*sz;y=x*sz+y*cz;return[t,y,z]}))}break}
 case"Union":{const p=box(o.left),q=box(o.right);b=p.map((v,k)=>k<3?Math.min(v,q[k]):Math.max(v,q[k]));break}
 case"Difference":b=box(o.left);break;
 case"Intersection":{const p=box(o.left),q=box(o.right);b=p.map((v,k)=>k<3?Math.max(v,q[k]):Math.min(v,q[k]));break}
 case"Extrude":case"Loft":{const S=o.type==="Loft"?o.sketches.map(i=>N[i].op):[N[o.sketch].op],d=o.direction;if(S.every(k=>k.type==="Sketch2D"&&k.segments.every(e=>e.type==="Line")))b=hull(S.flatMap(k=>k.segments.flatMap(e=>{const p=["x","y","z"].map(a=>k.origin[a]+e.start.x*k.x_dir[a]+e.start.y*k.y_dir[a]);return d?[p,[p[0]+d.x,p[1]+d.y,p[2]+d.z]]:[p]})));break}}
 b=b.map((v,k)=>v+(k<3?-1e-6:1e-6));boxes.set(id,b);return b};
const comp=id=>{const f=shape(id),[x0,y0,z0,x1,y1,z1]=box(id);return x0===-1/0?f:(x,y,z)=>x>=x0&&x<=x1&&y>=y0&&y<=y1&&z>=z0&&z<=z1&&f(x,y,z)};
const shape=id=>{const o=N[id].op;switch(o.type){
 case"Empty":return()=>false;
 case"Cube":{const{x,y,z}=o.size;return(a,b,c)=>a>=0&&b>=0&&c>=0&&a<=x&&b<=y&&c<=z}
 case"Cylinder":{const r=o.radius**2,h=o.height;return(a,b,c)=>c>=0&&c<=h&&a*a+b*b<=r}
 case"Sphere":{const r=o.radius**2;return(a,b,c)=>a*a+b*b+c*c<=r}
 case"Torus":{const R=o.major_radius,q=o.minor_radius**2;return(a,b,c)=>(Math.hypot(a,b)-R)**2+c*c<=q}
 case"Cone":{const r0=o.radius_bottom,r1=o.radius_top,h=o.height;return(a,b,c)=>c>=0&&c<=h&&Math.hypot(a,b)<=r0+(r1-r0)*c/h}
 case"Translate":{const f=comp(o.child),{x,y,z}=o.offset;return(a,b,c)=>f(a-x,b-y,c-z)}
 case"Rotate":{const f=comp(o.child),[[cx,sx],[cy,sy],[cz,sz]]=cs(o.angles);return(x,y,z)=>{let t=y*cx+z*sx;z=-y*sx+z*cx;y=t;t=x*cy-z*sy;z=x*sy+z*cy;x=t;t=x*cz+y*sz;y=-x*sz+y*cz;return f(t,y,z)}}
 case"Mirror":{const f=comp(o.child),q=o.plane_origin,m=o.plane_normal,l=Math.hypot(m.x,m.y,m.z),n=[m.x/l,m.y/l,m.z/l];return(x,y,z)=>{const d=2*((x-q.x)*n[0]+(y-q.y)*n[1]+(z-q.z)*n[2]);return f(x-d*n[0],y-d*n[1],z-d*n[2])}}
 case"Union":{const f=comp(o.left),g=comp(o.right);return(a,b,c)=>f(a,b,c)||g(a,b,c)}
 case"Difference":{const f=comp(o.left),g=comp(o.right);return(a,b,c)=>f(a,b,c)&&!g(a,b,c)}
 case"Intersection":{const f=comp(o.left),g=comp(o.right);return(a,b,c)=>f(a,b,c)&&g(a,b,c)}
 case"LinearPattern":{const f=comp(o.child),d=o.direction,l=Math.hypot(d.x,d.y,d.z),v=[d.x,d.y,d.z].map(q=>q/l*o.spacing);return(a,b,c)=>{for(let i=0;i<o.count;i++)if(f(a-i*v[0],b-i*v[1],c-i*v[2]))return true;return false}}
 case"CircularPattern":{const f=comp(o.child),q=o.axis_origin,d=o.axis_dir,l=Math.hypot(d.x,d.y,d.z),k=[d.x/l,d.y/l,d.z/l];
  const R=[...Array(o.count).keys()].map(i=>{const t=-i*o.angle_deg/o.count*rad;return[Math.cos(t),Math.sin(t)]});
  return(a,b,c)=>{a-=q.x;b-=q.y;c-=q.z;const kd=k[0]*a+k[1]*b+k[2]*c,X=k[1]*c-k[2]*b,Y=k[2]*a-k[0]*c,Z=k[0]*b-k[1]*a;for(const[C,S]of R)if(f(a*C+X*S+k[0]*kd*(1-C)+q.x,b*C+Y*S+k[1]*kd*(1-C)+q.y,c*C+Z*S+k[2]*kd*(1-C)+q.z))return true;return false}}
 case"Extrude":{const k=N[o.sketch].op,d=o.direction,L=Math.hypot(d.x,d.y,d.z);if(k.type!=="Sketch2D"||o.twist_angle||(o.scale_end??1)!==1)throw new Error("cannot measure this extrude");const X=k.x_dir,Y=k.y_dir,Z={x:X.y*Y.z-X.z*Y.y,y:X.z*Y.x-X.x*Y.z,z:X.x*Y.y-X.y*Y.x},dz=d.x*Z.x+d.y*Z.y+d.z*Z.z;if(Math.abs(Math.abs(dz)-L)>1e-9)throw new Error("cannot measure a slanted extrude");
  const f=outline([...k.segments,...(k.holes||[]).flat()]),q=k.origin;return(a,b,c)=>{a-=q.x;b-=q.y;c-=q.z;const h=(a*Z.x+b*Z.y+c*Z.z)*Math.sign(dz);return h>=0&&h<=L&&f(a*X.x+b*X.y+c*X.z,a*Y.x+b*Y.y+c*Y.z)}}
 // loft between parallel outlines with the same number of corners: the outline in between is the straight mix of its two neighbours
 case"Loft":{const S=o.sketches.map(i=>N[i].op),k=S[0],X=k.x_dir,Y=k.y_dir,Z=[X.y*Y.z-X.z*Y.y,X.z*Y.x-X.x*Y.z,X.x*Y.y-X.y*Y.x],d=(u,x,y,z)=>u.x*x+u.y*y+u.z*z;if(o.closed||S.some(q=>q.segments.length!==k.segments.length||q.segments.some(e=>e.type!=="Line")||(q.holes||[]).length))throw new Error("cannot measure this loft");
  let R=S.map(q=>{const O=q.origin,ox=d(X,O.x,O.y,O.z),oy=d(Y,O.x,O.y,O.z);if(Math.abs(d(X,q.x_dir.x,q.x_dir.y,q.x_dir.z)-1)>1e-9||Math.abs(d(Y,q.y_dir.x,q.y_dir.y,q.y_dir.z)-1)>1e-9)throw new Error("cannot measure this loft");return{h:O.x*Z[0]+O.y*Z[1]+O.z*Z[2],p:Float64Array.from(q.segments.flatMap(e=>[ox+e.start.x,oy+e.start.y]))}});if(R[0].h>R[R.length-1].h)R.reverse();for(let i=1;i<R.length;i++)if(!(R[i].h>R[i-1].h))throw new Error("loft goes back on itself");
  const n=k.segments.length,m=R.length;
  // per pair of slices: which edges can cross a height y, in steps of 1 mm
  const slab=R.slice(1).map((G,l)=>{const P=R[l].p,Q=G.p;let y0=1/0,y1=-1/0;for(let i=1;i<2*n;i+=2){y0=Math.min(y0,P[i],Q[i]);y1=Math.max(y1,P[i],Q[i])}const B=Array.from({length:Math.floor(y1-y0)+1},()=>[]);for(let i=0;i<2*n;i+=2){const j=i?i-2:2*n-2,v=[P[i+1],Q[i+1],P[j+1],Q[j+1]];for(let q=Math.max(0,Math.floor(Math.min(...v)-y0-1e-9));q<=Math.min(B.length-1,Math.floor(Math.max(...v)-y0+1e-9));q++)B[q].push(i)}return{y0,B}});
  return(a,b,c)=>{const h=a*Z[0]+b*Z[1]+c*Z[2];if(h<R[0].h||h>R[m-1].h)return false;let l=0,g=m-1;while(g-l>1){const q=(l+g)>>1;if(R[q].h<=h)l=q;else g=q}const t=(h-R[l].h)/(R[g].h-R[l].h),P=R[l].p,Q=R[g].p,x=d(X,a,b,c),y=d(Y,a,b,c);let w=false;const e=slab[l].B[Math.floor(y-slab[l].y0)];if(!e)return false;for(const i of e){const j=i?i-2:2*n-2,px=P[j]+(Q[j]-P[j])*t,py=P[j+1]+(Q[j+1]-P[j+1])*t,qx=P[i]+(Q[i]-P[i])*t,qy=P[i+1]+(Q[i+1]-P[i+1])*t;if((qy>y)!==(py>y)&&qx+(y-qy)/(py-qy)*(px-qx)>x)w=!w}return w}}
 default:throw new Error("cannot measure "+o.type)}};
// even-odd test of a closed outline of lines and true arcs
function outline(S){const L=[],A=[];for(const s of S){if(s.type==="Line"){L.push([s.start.x,s.start.y,s.end.x,s.end.y]);continue}const c=s.center,r=Math.hypot(s.start.x-c.x,s.start.y-c.y);let a=Math.atan2(s.start.y-c.y,s.start.x-c.x),b=Math.atan2(s.end.y-c.y,s.end.x-c.x);if(!s.ccw)[a,b]=[b,a];let w=(b-a)%(2*Math.PI);if(w<=1e-12)w+=2*Math.PI;A.push([c.x,c.y,r,a,w])}
 return(x,y)=>{let n=0;for(const[a,b,c,d]of L)if((b>y)!==(d>y)&&a+(y-b)/(d-b)*(c-a)>x)n++;for(const[cx,cy,r,a,w]of A){const h=y-cy;if(Math.abs(h)>=r)continue;const g=Math.sqrt(r*r-h*h);for(const u of[g,-g])if(cx+u>x){let t=(Math.atan2(h,u)-a)%(2*Math.PI);if(t<0)t+=2*Math.PI;if(t<w)n++}}return n%2===1}}
if(!doc.roots.length)throw new Error("cannot measure an assembly: give each part its own drawing");
const roots=doc.roots.map(r=>comp(r.root)),inside=(x,y,z)=>roots.some(f=>f(x,y,z));
const B=readFileSync(stlf),nT=B.readUInt32LE(80);if(B.length!==84+50*nT)throw new Error("not a binary STL");
const T=new Float64Array(nT*9);for(let i=0;i<nT;i++)for(let k=0;k<9;k++)T[9*i+k]=B.readFloatLE(96+50*i+4*k);
const lo=[1/0,1/0,1/0],hi=[-1/0,-1/0,-1/0];for(let i=0;i<T.length;i++){lo[i%3]=Math.min(lo[i%3],T[i]);hi[i%3]=Math.max(hi[i%3],T[i])}
// edges
const id=new Map(),vid=i=>{const k=T[i]+","+T[i+1]+","+T[i+2];let v=id.get(k);if(v===undefined)id.set(k,v=id.size);return v},E=new Map();let degenerate=0;
for(let i=0;i<nT;i++){const v=[0,3,6].map(k=>vid(9*i+k));if(new Set(v).size<3){degenerate++;continue}for(let k=0;k<3;k++){const a=v[k],b=v[(k+1)%3],key=a<b?a+"_"+b:b+"_"+a,e=E.get(key)||[0,0,9*i+3*k];e[a<b?0:1]++;E.set(key,e)}}
const open=[...E.values()].filter(e=>e[0]!==e[1]),multi=[...E.values()].filter(e=>e[0]===e[1]&&e[0]>1).length;
// surface
const D=[.005,.01,.02,.05,.1,.2,.4,.8];
// a triangle whose normal test fails (rim facets, slivers) is measured by its distance: smallest ball round the point that holds both material and air
const DIR=[];for(let i=0;i<64;i++){const z=1-(2*i+1)/64,r=Math.sqrt(1-z*z),a=i*2.399963;DIR.push([r*Math.cos(a),r*Math.sin(a),z])}
const ball=p=>{const m=inside(...p);for(let h=0;h<D.length;h++)for(const d of DIR)if(inside(p[0]+D[h]*d[0],p[1]+D[h]*d[1],p[2]+D[h]*d[2])!==m)return h;return D.length};
// surface and lines are split over PARTS threads (default 8), the main thread adds them up
let hist=new Array(D.length+1).fill(0),pts=0,far=[],vol=0,area=0;
const fmt=p=>p.map(v=>+v.toFixed(2)).join(" ");
for(let t=0;t<T.length;t+=9){const A=[T[t],T[t+1],T[t+2]],u=[0,1,2].map(k=>T[t+3+k]-A[k]),v=[0,1,2].map(k=>T[t+6+k]-A[k]);let n=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];const l=Math.hypot(...n);vol+=(A[0]*n[0]+A[1]*n[1]+A[2]*n[2])/6;area+=l/2;if(l<1e-9||t/9%PARTS!==PART)continue;n=n.map(x=>x/l);
 const L=Math.max(Math.hypot(...u),Math.hypot(...v),Math.hypot(...u.map((x,k)=>x-v[k]))),m=Math.min(400,Math.max(1,Math.ceil(L/STEP)));
 const thin=l/L; if(thin<.004)continue; // height below 4 µm: normal not reliable, covered by the volume lines
 for(let i=0;i<m;i++)for(let j=0;j<m-i;j++){const a=(i+1/3)/m,b=(j+1/3)/m,p=[0,1,2].map(k=>A[k]+a*u[k]+b*v[k]);let h=0;for(;h<D.length;h++){const d=D[h];if(inside(p[0]-d*n[0],p[1]-d*n[1],p[2]-d*n[2])&&!inside(p[0]+d*n[0],p[1]+d*n[1],p[2]+d*n[2]))break}if(h>=2)h=Math.min(h,ball(p));hist[h]++;pts++;if(h>=4)far.push([h<D.length?D[h]:9,p])}}
// volume lines
const C=1;let bad=[],lines=0,odd=0,wrong=0,len=0,deep=0;
if(!isMainThread)for(let a=0;a<3;a++){const u=(a+1)%3,v=(a+2)%3,nu=Math.ceil((hi[u]-lo[u])/C)+1,bins=new Map();
 for(let t=0;t<T.length;t+=9){const U=[T[t+u],T[t+3+u],T[t+6+u]],V=[T[t+v],T[t+3+v],T[t+6+v]];for(let i=Math.floor((Math.min(...U)-lo[u])/C);i<=Math.floor((Math.max(...U)-lo[u])/C);i++)for(let j=Math.floor((Math.min(...V)-lo[v])/C);j<=Math.floor((Math.max(...V)-lo[v])/C);j++){const k=j*nu+i;(bins.get(k)||bins.set(k,[]).get(k)).push(t)}}
 const LS=Math.max(STEP,Math.sqrt((hi[u]-lo[u])*(hi[v]-lo[v])/60000));
 let col=0;for(let q=lo[u]-LS*.37;q<hi[u]+LS;q+=LS)if(col++%PARTS===PART)for(let r=lo[v]-LS*.41;r<hi[v]+LS;r+=LS){lines++;const X=[];for(const t of bins.get(Math.floor((r-lo[v])/C)*nu+Math.floor((q-lo[u])/C))||[]){const x=k=>T[t+3*k+u]-q,y=k=>T[t+3*k+v]-r,e0=x(1)*y(2)-x(2)*y(1),e1=x(2)*y(0)-x(0)*y(2),e2=x(0)*y(1)-x(1)*y(0),s=e0+e1+e2;if(!s||!((e0>=0&&e1>=0&&e2>=0)||(e0<=0&&e1<=0&&e2<=0)))continue;X.push([(e0*T[t+a]+e1*T[t+3+a]+e2*T[t+6+a])/s,s>0?1:-1])}
  X.sort((p,q)=>p[0]-q[0]);let w=0;for(const c of X)w+=c[1];if(w)odd++;
  let i=0;w=0;let run=0,start=0,want=false;const P=[0,0,0];P[u]=q;P[v]=r;const end=()=>{if(run){wrong++;const L=run*.05;len+=L;const p=[...P];p[a]=start+L/2;
    // how far from the drawing's surface: largest ball with one answer
    let d=0;for(const h of [.05,.1,.2,.4,.8,1.6]){let same=true;for(let i=-1;i<2&&same;i++)for(let j=-1;j<2&&same;j++)for(let k=-1;k<2;k++){const f=h/(Math.hypot(i,j,k)||1);if(inside(p[0]+i*f,p[1]+j*f,p[2]+k*f)!==want){same=false;break}}if(!same)break;d=h}
    if(d>=.2)deep++;if(d>=.1)bad.push([d,want?"material missing":"material too much",p])}run=0};
  for(let z=lo[a]-.5;z<hi[a]+.5;z+=.05){while(i<X.length&&X[i][0]<=z)w+=X[i++][1];P[a]=z;const m=inside(P[0],P[1],P[2]),s=w!==0;if(m!==s&&(X.every(c=>Math.abs(c[0]-z)>.03))){if(!run){start=z;want=m}run++}else end()}end()}}
if(!isMainThread){parentPort.postMessage({hist,pts,far,bad,lines,odd,wrong,deep});process.exit()}
for(const g of await Promise.all(Array.from({length:PARTS},(_,k)=>new Promise((ok,no)=>{let got;new Worker(fileURLToPath(import.meta.url),{argv:process.argv.slice(2),workerData:k}).on("message",m=>ok(got=m)).on("error",no).on("exit",()=>got||no(new Error("a part stopped without a result")))})))){hist=hist.map((v,i)=>v+g.hist[i]);pts+=g.pts;far=far.concat(g.far);bad=bad.concat(g.bad);lines+=g.lines;odd+=g.odd;wrong+=g.wrong;deep+=g.deep}
bad.sort((a,b)=>b[0]-a[0]);far.sort((a,b)=>b[0]-a[0]);
const ok=!open.length&&!hist.slice(4).some(Boolean)&&!deep&&!bad.length;
console.log(`${ok?"OK   ":"WRONG"} ${stlf.split("/").pop()}  size ${fmt(hi.map((h,k)=>h-lo[k]))} from ${fmt(lo)}  volume ${vol.toFixed(1)} mm3  ${nT} triangles`);
console.log(`  edges: ${open.length} open, ${multi} shared by more than two, ${degenerate} empty triangles${open.length?"  first: "+open.slice(0,4).map(e=>fmt([T[e[2]],T[e[2]+1],T[e[2]+2]])).join(" | "):""}`);
console.log(`  surface: ${pts} points, off by up to ${D.map((d,i)=>`${d}: ${hist[i]}`).join(", ")}, more: ${hist[D.length]}${far.length?"\n    worst: "+far.slice(0,6).map(f=>`${f[0]===9?">0.8":f[0]} at ${fmt(f[1])}`).join(" | "):""}`);
console.log(`  volume: ${lines} lines, ${odd} not closed, ${wrong} stretches differ, ${deep} of them 0.2 mm or more inside${bad.length?"\n    worst: "+bad.slice(0,6).map(b=>`${b[1]} (${b[0]} mm deep) at ${fmt(b[2])}`).join(" | "):""}`);
process.exitCode=ok?0:1;
