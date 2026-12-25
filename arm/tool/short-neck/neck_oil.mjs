// Oil dampers with oil that thins when moved fast. By hand model, nothing measured. node neck_oil.mjs
// Viscosity n0 in 1,000 cSt (about Pa s). Holds up to 3000/n0 per second, above that it falls with rate^-0.43. From Gelest for 100,000 cSt: 30 per second, 8,200 left at 10,000. For thicker oil that's a guess
// Warm 60 deg: n0 x 0.53. Cold 10 deg: x 1.3. Gap and filling +-20 % (guess)
const D=Math.PI/180,K=75e3
const mu=(n,g)=>{const k=3000/n;return n*(g>k?(g/k)**-.43:1)}
const ring=(h,gap,r=.02435)=>(n,w)=>2*Math.PI*r**3*h/gap*mu(n,r*w/gap)*w
const disc=(ro,ri,gap,faces)=>(n,w)=>{let s=0;const N=24,d=(ro-ri)/N;for(let i=0;i<N;i++){const r=ri+(i+.5)*d;s+=2*Math.PI*r**3*d/gap*mu(n,r*w/gap)*w}return faces*s}
const peak=({T,J,r,run,M})=>{let a=0,w=0,F=0;const s=run*D,dt=5e-6;for(let t=0;t<6;t+=dt){const f=a>s?K*(a-s)*r:0;w+=(T-Math.sign(w)*M(Math.abs(w))-f*r)/J*dt;a+=w*dt;if(f>F)F=f;if(a>s&&w<=0)break}return F}
const worst=o=>Math.max(...[2,10,o.max].map(run=>peak({...o,run})))
const speed=(T,M)=>{let lo=0,hi=20;for(let i=0;i<50;i++){const m=(lo+hi)/2;M(m)<T?lo=m:hi=m}return lo/D}
const ax={nod:{J:.0056,max:38.4,r:.031,push:.40,second:.40,free:.26},turn:{J:.0056,max:190,r:.055,push:.42,second:.42,free:.36}}
const HOT=.53,COLD=1.3
const run=(name,a,part,whole,list)=>{console.log(`\n${name}`);for(const n of list){const p=(f,n,k)=>w=>k*f(n,w)
 const F=worst({...a,T:a.push,M:p(whole,n*HOT,.8)}),F1=worst({...a,T:a.push,M:p(part,n*HOT,.8)}),F2=worst({...a,T:a.second,M:p(whole,n*HOT,.8)})
 console.log(`  ${n},000 cSt: at 25 deg/s ${whole(n,25*D).toFixed(2)} Nm, 10 deg/s ${whole(n,10*D).toFixed(2)} | warm: whole ${F.toFixed(0)} N, half the oil ${F1.toFixed(0)}, one clutch stuck, second set alike, ${F2.toFixed(0)} | speed left at 25 / 10 C: ${speed(a.free*.85,p(whole,n,1)).toFixed(0)} / ${speed(a.free*.85,p(whole,n*COLD,1.2)).toFixed(0)} deg/s`)}}
run('nod, one disc each side, 16 / 8, gap 0.2 (skul)',ax.nod,disc(.016,.008,2e-4,2),disc(.016,.008,2e-4,4),[500,1000])
run('nod, two discs each side',ax.nod,disc(.016,.008,2e-4,4),disc(.016,.008,2e-4,8),[300,1000])
run('nod, two discs each side, 20 / 12',ax.nod,disc(.020,.012,2e-4,4),disc(.020,.012,2e-4,8),[300,400])
run('turning, ring 20 high in two halves, gap 0.3',ax.turn,ring(.01,3e-4),ring(.02,3e-4),[300,700])
run('turning, two rings in one another',ax.turn,ring(.02,3e-4),ring(.04,3e-4),[100,200])
