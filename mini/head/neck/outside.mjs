// Neck outside with a smaller bulge under the chin. Neck frame moved to the nod axis in x: x forward, y left, z over the foot, nod axis z 74. rf front radius, rb back radius of the shoulder.
import fs from 'fs'
export const smin=(a,b,w)=>{const h=Math.max(0,Math.min(1,.5+.5*(b-a)/w));return b+(a-b)*h-w*h*(1-h)}
const Zp=[-22,0,2.5,5.5,11,16,21,27,32,88],Bp=[37.5,37.5,36.6,34.9,31.2,28.8,27.4,26.6,26.5,26.5]
const pch=(X,Y)=>{const n=X.length,D=[],M=[];for(let i=0;i<n-1;i++)D.push((Y[i+1]-Y[i])/(X[i+1]-X[i]));M[0]=D[0];M[n-1]=D[n-2];for(let i=1;i<n-1;i++)M[i]=D[i-1]*D[i]<=0?0:2*D[i-1]*D[i]/(D[i-1]+D[i]);return x=>{let i=0;while(i<n-2&&x>X[i+1])i++;const h=X[i+1]-X[i],t=Math.max(0,Math.min(1,(x-X[i])/h)),u=t*t,v=u*t;return(2*v-3*u+1)*Y[i]+(v-2*u+t)*h*M[i]+(3*u-2*v)*Y[i+1]+(v-u)*h*M[i+1]}}
const B=pch(Zp,Bp),ss=(a,b,x)=>{const t=Math.max(0,Math.min(1,(x-a)/(b-a)));return t*t*(3-2*t)}
export const mk=(rf,rb,blend)=>{const se=(x,y,w)=>{const q=Math.hypot(x,w),r=rb+(rf-rb)*ss(-.5,.5,q>1e-6?x/q:0);return((q/r)**2.5+(Math.abs(y)/31)**2.5)**.4-1}
 const sd=(x,y,w)=>{const e=.05,g=Math.hypot(se(x+e,y,w)-se(x-e,y,w),se(x,y+e,w)-se(x,y-e,w),se(x,y,w+e)-se(x,y,w-e))/(2*e);return se(x,y,w)/Math.max(g,1e-4)}
 const f=(x,y,z)=>z>74?sd(x,y,z-74):smin(Math.hypot(x,y)-B(z),sd(x,y,z-74),blend);
 const R=(z,t)=>{const c=Math.cos(t),s=Math.sin(t);let lo=0,hi=60;for(let i=0;i<34;i++){const r=(lo+hi)/2;f(r*c,r*s,z)<0?lo=r:hi=r}return lo};return{f,R}}
export const write=(file,T)=>{const b=Buffer.alloc(84+50*T.length);b.writeUInt32LE(T.length,80);T.forEach((t,i)=>t.flat().forEach((v,k)=>b.writeFloatLE(v,96+50*i+4*k)));fs.writeFileSync(file,b)}
export const mesh=(R,z0,z1)=>{const n=240,Z=[];for(let z=z0;z<=z1+1e-6;z+=.7)Z.push(z);const P=Z.map(z=>Array.from({length:n},(_,i)=>{const t=2*Math.PI*i/n,r=R(z,t);return[r*Math.cos(t),r*Math.sin(t),z]})),T=[];for(let k=0;k+1<P.length;k++)for(let i=0;i<n;i++){const j=(i+1)%n;T.push([P[k][i],P[k][j],P[k+1][j]],[P[k][i],P[k+1][j],P[k+1][i]])}return T}
export const V={0:[41,41,2],1:[37,41,5],2:[37,37,5]},FL=74-17.3 // underside of the head, over the foot
// smallest opening in the flat underside that stays G clear of the neck at every nod
export const lip=(f,G=1.2)=>Array.from({length:120},(_,i)=>{const t=2*Math.PI*i/120;let r=24;for(;r<60;r+=.1){let ok=true;for(let a=-19;a<=20&&ok;a+=1.5){const A=a*Math.PI/180,x=r*Math.cos(t),y=r*Math.sin(t),X=x*Math.cos(A)-17.3*Math.sin(A),Z=74-x*Math.sin(A)-17.3*Math.cos(A);if(f(X,y,Z)<G)ok=false}if(ok)break}return r})
