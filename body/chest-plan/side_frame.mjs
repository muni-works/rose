// Narrow chest's side frame, seen from the front, by hand-made beam sum (2D, small deflections). DO NOT MAKE. node frame.mjs
// Two uprights at y +-60, each = one rail below, two posts above. Deck z 84 (hinged or fixed), neck plate z 316 stiff. Arm's tilt M = pair of forces at lymb's screw heights 232 and 308, on one side; push S sideways at the neck plate
const Ea=69e3,Es=205e3
const solve=(A,b)=>{const n=b.length;for(let i=0;i<n;i++){let p=i;for(let j=i+1;j<n;j++)if(Math.abs(A[j][i])>Math.abs(A[p][i]))p=j;[A[i],A[p]]=[A[p],A[i]];[b[i],b[p]]=[b[p],b[i]];for(let j=i+1;j<n;j++){const f=A[j][i]/A[i][i];if(!f)continue;for(let k=i;k<n;k++)A[j][k]-=f*A[i][k];b[j]-=f*b[i]}}const x=Array(n).fill(0);for(let i=n-1;i>=0;i--){let s=b[i];for(let k=i+1;k<n;k++)s-=A[i][k]*x[k];x[i]=s/A[i][i]}return x}
const I=(w,t)=>w*t**3/12
const run=({M,S,both,bars,down,plate,fixed,tp=6,bar=[10,8]})=>{
 const Z=[84,110,146,176,206,215,232,236.5,270,308,316],n=Z.length,N=2*n,K=Array.from({length:3*N},()=>Array(3*N).fill(0)),F=Array(3*N).fill(0),els=[]
 const add=(a,b,EA,EI)=>{const P=i=>[i<n?-60:60,Z[i%n]],[y1,z1]=P(a),[y2,z2]=P(b),L=Math.hypot(y2-y1,z2-z1),c=(y2-y1)/L,s=(z2-z1)/L,k=EI/L**3,e=EA/L
  const l=[[e,0,0,-e,0,0],[0,12*k,6*k*L,0,-12*k,6*k*L],[0,6*k*L,4*k*L*L,0,-6*k*L,2*k*L*L],[-e,0,0,e,0,0],[0,-12*k,-6*k*L,0,12*k,-6*k*L],[0,6*k*L,2*k*L*L,0,-6*k*L,4*k*L*L]],R=[[c,s,0,0,0,0],[-s,c,0,0,0,0],[0,0,1,0,0,0],[0,0,0,c,s,0],[0,0,0,-s,c,0],[0,0,0,0,0,1]],id=[3*a,3*a+1,3*a+2,3*b,3*b+1,3*b+2]
  for(let i=0;i<6;i++)for(let j=0;j<6;j++){let t=0;for(let p=0;p<6;p++)for(let q=0;q<6;q++)t+=R[p][i]*l[p][q]*R[q][j];K[id[i]][id[j]]+=t}
  els.push({a,b,l,R,id})}
 const rail=8.2e3/* mm4, 3.2 web with 10 mm ribs and opening, weak way */,post=2*I(12,tp),tab=2*I(12,5.4)
 for(const s of[0,n])for(let i=0;i<n-1;i++){const m=(Z[i]+Z[i+1])/2;let EI,EA=Ea*300;if(m<176)EI=Ea*rail;else if(m<206)EI=Ea*rail+(down?Es*post:0);else EI=(m<257?Ea*tab*(m<206?1:down?0:1):0)*(m>212||!0?1:0)+(down||m>212?Es*post:0);if(m>290)EI=Es*2*I(12,10);add(s+i,s+i+1,EA,EI)}
 add(n-1,N-1,1e9,Ea*I(114,10)*1)
 if(bars)add(7,n+7,Ea*2*bar[0]*bar[1],Ea*2*I(bar[0],bar[1])) // bar flat: bar[1] = height, two bars front and back
 const fix=(i)=>{for(let k=0;k<3*N;k++)K[i][k]=K[k][i]=0;K[i][i]=1;F[i]=0}
 const f=M*1e3/76;for(const s of both?[0,n]:[n]){const sg=both&&s===0?-1:1;F[3*(s+9)]+=sg*f;F[3*(s+6)]-=sg*f}F[3*(N-1)]+=S/2;F[3*(n-1)]+=S/2
 for(const s of[0,n]){fix(3*s);fix(3*s+1);if(fixed)fix(3*s+2);if(plate){fix(3*(s+1));fix(3*(s+2));if(s===0){fix(3*(s+3));fix(3*(s+4))}}}
 const x=solve(K.map(r=>[...r]),[...F]);const Mz={};for(const e of els){const u=e.id.map(i=>x[i]),l=e.R.map(r=>r.reduce((t,v,i)=>t+v*u[i],0)),g=e.l.map(r=>r.reduce((t,v,i)=>t+v*l[i],0));for(const[k,m]of[[e.a,g[2]],[e.b,g[5]]]){const key=k%n===k||1?`${k<n?'R':'L'}${Z[k%n]}`:'';if(e.b-e.a===1)Mz[key]=Math.max(Mz[key]??0,Math.abs(m)/1e3);else if(e.b===n+7&&e.a===7)Mz.bar=Math.max(Mz.bar??0,Math.abs(m)/1e3)}}
 return{Mz,top:x[3*(N-1)]}}
const W=t=>12*t*t/6
for(const[t,M,S]of[['support, 10 N.m + 446 N',10,446],['50 N.m + 446 N',50,446],['worst fall, 105 N.m + 900 N',105,900]]){console.log('\n'+t);
 for(const[n,o]of[['as drawn',{}],['+ plate to both rails',{plate:1}],['+ plate, bars z 232',{plate:1,bars:1}],['+ plate, posts to 176',{plate:1,down:1}],['+ plate, bars, posts to 176',{plate:1,bars:1,down:1}],['same, posts 8 thick',{plate:1,bars:1,down:1,tp:8}],['no plate, bars, posts to 176',{bars:1,down:1}]]){let w={},top=0;for(const both of[0,1])for(const fixed of[0,1])for(const sg of[1,-1]){const r=run({M,S:S*sg,both,fixed,...o});for(const k in r.Mz)w[k.replace(/[LR]/,'')]=Math.max(w[k.replace(/[LR]/,'')]??0,r.Mz[k]);top=Math.max(top,Math.abs(r.top))}
 const tp=o.tp??6,at206=o.down?w[206]*1e3/2/W(tp):w[206]*1e3/2/W(5.4)
 console.log(n.padEnd(30),'moment N.m: 146',w[146].toFixed(0),' 206',w[206].toFixed(0),' 232',w[232].toFixed(0),'| at 206',o.down?'steel':'6061',at206.toFixed(0),'MPa f',((o.down?900:276)/at206).toFixed(1),'| post 232',(w[232]*1e3/2/W(tp)).toFixed(0),'f',(900/(w[232]*1e3/2/W(tp))).toFixed(1),w.bar?'| bar '+(w.bar*1e3/2/(10*64/6)).toFixed(0)+' MPa':'','| neck plate moves',top.toFixed(1),'mm')}}
// ---- screw holes, steel 900 MPa, 8 mm strap ALONE (the post beside it isn't counted). Net section, times one stress peak of 2.2 everywhere (audit), plus fore-aft bending at the hole's side
console.log('\n8 mm steel strap alone, factor to yield, in brackets with a peak of 2.2')
const SPOTS=[['M5 below 206, 12 wide',[176,206],12,5.5],['same, front left 13.5 wide',[176,206],13.5,5.5],['plain, above the block, front left 9.5',[215],9.5,0],['M4 at 226, 12 wide',[232],12,4.5],['same, front left 9.5 wide',[232],9.5,4.5],['same, front left 14.5 wide',[232],14.5,4.5]]
for(const[t,M,S,X]of[['support, 10 N.m',10,446,10],['support, limp arms on their stops, 105 N.m',105,446,10],['worst fall, 105 N.m',105,900,13]]){const w={};for(const both of[0,1])for(const fixed of[0,1])for(const sg of[1,-1]){const r=run({M,S:S*sg,both,fixed,plate:1,bars:1,down:1,tp:8});for(const k in r.Mz)w[k.slice(1)]=Math.max(w[k.slice(1)]??0,r.Mz[k])}
 console.log(t+'  (per strap at 206: '+(w[206]/2).toFixed(1)+' N.m)');for(const[n,z,b,d]of SPOTS){const m=Math.max(...z.map(q=>w[q])),net=m*500/((b-d)*64/6),fa=.9*X*1e3/(8*b*b/6);console.log('  '+n.padEnd(40),(900/(net+fa)).toFixed(1),d?'('+(900/(2.2*net+fa)).toFixed(1)+')':'')}}
