// How to get 1 V of margin to 57 V at the ports? As peaks.ts, but with real switching edges (60 to 200 ns), over the damping resistors R91-R94, R14 (kick) and the highest resistance of the capacitors.
// Ports = bus + 0.75 V. Calculated, nothing measured. Run: node margin.ts ROW SEED TRIES [highest capacitor resistance, times 0.033 ohm]   ROW 0 to 5, see `rows`
const RT=400e3,RB=41675,RF=9.1e6,VO=12.09
const sim=(p:any,T=1.2e-3,h=25e-9)=>{const C=p.n*470e-6*p.c,esr=.033/p.n*p.esr,L=p.Lw/p.n;let vc=p.v0,il=0,vq=p.v0,v=p.v0,hi=0,sw=0
  const ic=[0,0],kc=[0,0],G=1/RT+1/RB+1/RF,d=[0,1,2,3].map(()=>({s:p.v0/RT/G,k:0,o:0,w:0,at:1})),hold=[-1,-1],y=[0,0]
  for(let t=0;t<T;t+=h){for(let i=0;i<4;i++){const q=d[i],vo=q.o?VO:0,ik=(vo-q.s-q.k)/(1.3e6*p.kr);q.k+=ik*h/(22e-12*p.kc);q.s+=(v/RT+vo/RF+ik-q.s*G)*h/(100e-12*p.cs)
    const up=p.on[i]/RT/G,dn=(p.on[i]-p.hy[i])/RT/G+VO/RF/G,w=q.s>up?1:q.s<dn?0:q.w;if(w!==q.w){q.w=w;q.at=t+p.dly+(i%2?0:w?1.5e-6:0)}if(t>=q.at)q.o=q.w}
    let out=0;for(let c=0;c<2;c++){if(p.Rch[c]>1e6)continue;if(d[2*c].o)hold[c]=t+1.3e-3;const g=hold[c]>t&&d[2*c+1].o?1:0;if(g!==y[c]){y[c]=g;sw++}
      kc[c]=g?Math.min(1,kc[c]+h/p.tf):Math.max(0,kc[c]-h/p.tf)
      if(kc[c]>0)ic[c]+=((v*kc[c]-1.4*(1-kc[c]))-p.Rch[c]*ic[c])/p.Lc*h;else ic[c]=Math.max(0,ic[c]-(1.4+p.Rch[c]*ic[c])/p.Lc*h);out+=ic[c]*kc[c]}
    const im=p.P/Math.max(45,v);v=vq+(im-il-out)*p.rb;vq+=(v-vq)/p.rb/p.Cb*h;il+=(v-vc-esr*il)/L*h;vc+=il/C*h;if(v>hi)hi=v}
  return{hi,kHz:sw/2/p.Rch.filter((r:number)=>r<1e6).length/T/1e3}}
const [row,sd,N,EH]=process.argv.slice(2).map(Number);let seed=1;const u=()=>(seed=seed*16807%2147483647)/2147483647,pick=(a:number,b:number)=>{const q=u();return q<.35?a:q<.7?b:a+(b-a)*u()}
const rows:any=[["common bus, 4 new, 20 C",4,.7,1.2,0],["common bus, 4 old, -10 C",4,3.6,8.8,0],["common bus, 1 of 4 open, old, -10 C",3,3.6,8.8,0],["split: 2 caps, 1 channel, new",2,.7,1.2,1],["split: 2 caps, 1 channel, old, -10 C",2,3.6,8.8,1],["split: 1 of 2 open as well, old, -10 C",1,3.6,8.8,1]]
const r=rows[row]
for(const R of [.22,.15,.1,.05])for(const K of [1,1.6,2.5]){seed=sd;const make=[(p:any)=>{p.P=pick(200,1000)},(p:any)=>{p.c=pick(.8,1.2)},(p:any)=>{p.esr=pick(EH?Math.min(1,r[2]):r[2],EH||r[3])},(p:any)=>{p.Lw=pick(20e-9,60e-9)},(p:any)=>{p.Cb=pick(5e-6,10e-6)},(p:any)=>{p.rb=R/4+pick(0,.01)},
  (p:any)=>{p.Rch=[pick(2.12,2.87)+.06,r[4]||u()<.4?1e9:pick(2.12,2.87)+.06]},(p:any)=>{p.Lc=(u()<.5?pick(.7,1.2):.22)*1e-6},(p:any)=>{p.on=[0,0,0,0].map(()=>pick(52.76,53.81))},(p:any)=>{p.hy=[0,0,0,0].map(()=>pick(.45,.8))},(p:any)=>{p.dly=pick(.6e-6,1.6e-6)},(p:any)=>{p.cs=pick(.93,1.12)},(p:any)=>{p.kr=K*pick(.98,1.02)},(p:any)=>{p.kc=pick(.92,1.08)},(p:any)=>{p.v0=pick(46,51.5)},(p:any)=>{p.tf=pick(60e-9,200e-9)}]
  let best:any,top=0,f=0;for(let i=0;i<N;i++){const p:any=i<N*.4||!best?{n:r[1]}:structuredClone(best);if(i<N*.4||!best)make.forEach(m=>m(p));else for(let k=0;k<1+i%3;k++)make[Math.floor(u()*make.length)](p);const x=sim(p);f=Math.max(f,x.kHz);if(x.hi>top){top=x.hi;best=p}}
  console.log(`${r[0]} | R ${R} | R14 x${K} | ports ${(top+.75).toFixed(1)} | ${f.toFixed(0)} kHz`)}
