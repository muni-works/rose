// The computer's board on its four springs: it tilts on the brass and slides until the screw meets the hole's wall. By calculation, nothing tested.
// Everything springy is squeezed into the 20 places where board and posts meet, then the contact is solved there.
// node board-springs.mjs 'board on springs' 10 .15 2   (which runs of board-pushes.json, newton per spring, play each way, radius of the brass). About 20 s.
import fs from 'fs'
import{run,U1}from'./board.mjs'
const MU=+(process.env.MU??.2),ids=['LF','RF','LR','RR'],[,,RUNS='board on springs',...ARG]=process.argv,mx=r=>Math.max(...Object.values(r.out).map(o=>o.strain))
const sol=(A,b)=>{const n=b.length;A=A.map((r,i)=>[...r,b[i]]);for(let i=0;i<n;i++){let p=i;for(let k=i+1;k<n;k++)if(Math.abs(A[k][i])>Math.abs(A[p][i]))p=k;[A[i],A[p]]=[A[p],A[i]];for(let k=i+1;k<n;k++){const f=A[k][i]/A[i][i];for(let j=i;j<=n;j++)A[k][j]-=f*A[i][j]}}for(let i=n-1;i>=0;i--){let s=A[i][n];for(let k=i+1;k<n;k++)s-=A[i][k]*A[k][n];A[i][n]=s/A[i][i]}return A.map(r=>r[n])}
const {C,base}=U1 // slip of each place from a unit force there, and the soft spring used to find it
const cases=Object.entries(JSON.parse(fs.readFileSync(new URL('board-pushes.json',import.meta.url),'utf8'))[RUNS]).map(([n,{F,move:mv}])=>{const r=run(F,mv,Array(20).fill(base)),d0=[];for(let p=0;p<4;p++)for(const q of[0,1,3,4,5])d0.push(r.ub[6*p+q]-r.ua[6*p+q]);return{n,F,mv,d0,tight:mx(run(F,mv))}})
{const[W=10,GAP=.15,RB=2]=ARG.map(Number);let w=[0,0];console.log(`-- ${W} N, play ${GAP}, brass r ${RB}, friction ${MU}`)
 for(const c of cases){let ks=Array.from({length:20},(_,i)=>i%5<2?50:i%5<4?3000:20),d,ch,n=0
  for(;n<4000;n++){// d = d0 - C (ks-base) d
   const A=C.map((r,i)=>r.map((v,j)=>v*(ks[j]-base)+(i===j?1:0)));d=sol(A,c.d0);ch=0
   for(let p=0;p<4;p++){const s=Math.hypot(d[5*p],d[5*p+1]),t=Math.hypot(d[5*p+2],d[5*p+3]),f1=W*MU*Math.min(s/.005,1)+3000*Math.max(0,s-GAP),k1=Math.max(.5,f1/Math.max(s,1e-7)),k2=Math.max(.5,W*RB*Math.min(t/3e-4,1)/Math.max(t,1e-9));for(const[i,k]of[[0,k1],[1,k1],[2,k2],[3,k2]]){const o=ks[5*p+i];ch=Math.max(ch,Math.abs(k/o-1));ks[5*p+i]=o*(k/o)**(n<200?.3:.08)}}if(ch<.01)break}
  const r=run(c.F,c.mv,ks),a=mx(r),h=c.n.includes('100')?1:0;w[h]=Math.max(w[h],a);console.log(' ',c.n.padEnd(8),'tight',c.tight.toFixed(0).padStart(5),'spring',a.toFixed(0).padStart(4),'| slide',[0,1,2,3].map(p=>Math.hypot(d[5*p],d[5*p+1]).toFixed(2)).join('/'),'tilt deg',[0,1,2,3].map(p=>(57.3*Math.hypot(d[5*p+2],d[5*p+3])).toFixed(2)).join('/'),'| side',Object.values(r.out).map(o=>o.side.toFixed(0)).join('/'),'across',Object.values(r.out).map(o=>o.across.toFixed(1)).join('/'))}
console.log('  worst 50 N',w[0].toFixed(0),'| 100 N',w[1].toFixed(0))}
