// Highest voltage at nerv's ports with BOTH cables: motor (current source, Cm) - limb cable - port (2.2 uF + extra) - diode (0.5 V + 13 mohm: 0.75 V at 19 A) - extra at nerv's brake
// socket - brake cable - this board (as margin.ts: real edges, damping, four deciders). Worst corners searched. Calculated, nothing measured.
// The motor's own capacitance is taken as only 1 uF unless given: nobody has measured it.
// Run: node chain.ts ROW PLAN PORT_uF SOCKET_uF SEED TRIES [ohm of the extra capacitors] [motor uF] [step ns] [ms simulated] [share] [nH]
//   share (0 to 1, default 1): part of the power that comes back through THIS port. The rest comes through another port with 20 uF, 0.5 ohm and its own diode.
//   nH (default 0): inductance of the tracks between port and its extra capacitor
//   [coil uH] (very last): nerv's coil between plug and port, 0.1 uF at the plug. "plug" is the voltage there
//   [bad ohm] [bad uF]: one more capacitor with this resistance, 40 nH, beside the others
//   ROW 3 = two capacitors, old, -10 C: with [bad ohm] one open, one bad, two others. ROW 0 = four new, 20 C; 1 = four old, -10 C; 2 = one of four open, old, -10 C.
//   PLAN 0 = as drawn; 1 = 0.15 ohm damping + air coil; 2 = as 1, and no start above 0.165 ohm per capacitor
const RT=400e3,RB=41675,RF=9.1e6,VO=12.09
const sim=(p:any,h:number,T=1.2e-3)=>{const C=p.n*470e-6*p.c,esr=.033/p.n*p.esr,L=p.Lw/p.n,sh=p.sh,i0=p.P*sh/p.v0,j0=p.P*(1-sh)/p.v0;let vb=p.v0,ib=0,vc=p.v0,il=0,vq=p.v0,v=p.v0
  let vg=p.v0+.75,ig=p.P*sh/p.v0,plug=0;let vm=p.v0+.75,vp=vm,vn=p.v0,vpx=vm,vnx=p.v0,iL=i0,id=i0,ik=i0+j0,vq2=vm,vx2=vm,id2=j0,ix=0,port=0,mot=0,bus=0,late=0
  const ic=[0,0],kc=[0,0],G=1/RT+1/RB+1/RF,d=[0,1,2,3].map(()=>({s:p.v0/RT/G,k:0,o:0,w:0,at:1})),hold=[-1,-1]
  for(let t=0;t<T;t+=h){for(let i=0;i<4;i++){const q=d[i],vo=q.o?VO:0,i2=(vo-q.s-q.k)/(1.3e6*p.kr);q.k+=i2*h/(22e-12*p.kc);q.s+=(v/RT+vo/RF+i2-q.s*G)*h/(100e-12*p.cs)
    const up=p.on[i]/RT/G,dn=(p.on[i]-p.hy[i])/RT/G+VO/RF/G,w=q.s>up?1:q.s<dn?0:q.w;if(w!==q.w){q.w=w;q.at=t+p.dly+(i%2?0:w?1.5e-6:0)}if(t>=q.at)q.o=q.w}
    let out=0;for(let c=0;c<2;c++){if(p.Rch[c]>1e6)continue;if(d[2*c].o)hold[c]=t+1.3e-3;const g=hold[c]>t&&d[2*c+1].o
      kc[c]=g?Math.min(1,kc[c]+h/p.tf):Math.max(0,kc[c]-h/p.tf)
      if(kc[c]>0)ic[c]+=((v*kc[c]-1.4*(1-kc[c]))-p.Rch[c]*ic[c])/p.Lc*h;else ic[c]=Math.max(0,ic[c]-(1.4+p.Rch[c]*ic[c])/p.Lc*h);out+=ic[c]*kc[c]}
    // chain: motor, limb cable, port, diode (one way), socket, brake cable. Extra capacitors (x) have a resistance Rx, the small ones 5 mohm
    vm+=(p.P*sh/Math.max(45,vm)-iL)*h/p.Cm;iL+=(vm-(p.co?vg:vp)-p.Rl*iL)/p.Ll*h
    if(p.co){vg+=(iL-ig)*h/.1e-6;ig+=(vg-vp-.002*ig)/p.co*h;if(vg>plug)plug=vg}const iin=p.co?ig:iL
    if(p.Lx)ix+=(vp-vpx-p.Rx*ix)/p.Lx*h;const ip=p.Cp?p.Lx?ix:(vp-vpx)/p.Rx:0;vpx+=p.Cp?ip*h/p.Cp:0;vp+=(iin-id-ip)*h/2.2e-6
    id=Math.max(0,id+(vp-.5-vn-.013*id)/20e-9*h)
    if(sh<1){const i2=(vq2-vx2)/.5;vx2+=i2*h/20e-6;vq2+=(p.P*(1-sh)/Math.max(45,vq2)-id2-i2)*h/2.2e-6;id2=Math.max(0,id2+(vq2-.5-vn-.013*id2)/20e-9*h)}else id2=0
    const inn=p.Cn?(vn-vnx)/p.Rx:0;vnx+=p.Cn?inn*h/p.Cn:0;vn+=(id+id2-ik-inn)*h/.2e-6;ik+=(vn-v-p.Rk*ik)/p.Lk*h
    if(p.bad){ib+=(v-vb-p.bad*ib)/40e-9*h;vb+=ib/(p.badC*p.c)*h}v=vq+(ik-il-ib-out)*p.rb;vq+=(v-vq)/p.rb/p.Cb*h;il+=(v-vc-esr*il)/L*h;vc+=il/C*h
    if(vp>port){port=vp;late=t}if(vm>mot)mot=vm;if(v>bus)bus=v}
  return{port,mot,bus,late,plug}}
const [row,plan,pu,su,sd,N,Rx=.2,mu=1,ns=20,ms=1.2,sh=1,nh=0,bad=0,badC=470,coil=0]=process.argv.slice(2).map(Number);let seed=sd;const u=()=>(seed=seed*16807%2147483647)/2147483647,pick=(a:number,b:number)=>{const q=u();return q<.35?a:q<.7?b:a+(b-a)*u()}
const r=[[4,.7,1.2],[4,3.6,8.8],[3,3.6,8.8],[2,3.6,8.8]][row],R=plan?.15:.22
const make=[(p:any)=>{p.P=pick(200,1000)},(p:any)=>{p.c=pick(.8,1.2)},(p:any)=>{p.esr=pick(r[1],plan===2?Math.min(5,r[2]):r[2])},(p:any)=>{p.Lw=pick(20e-9,60e-9)},(p:any)=>{p.Cb=pick(5e-6,10e-6)},(p:any)=>{p.rb=R/4+pick(0,.01)},
  (p:any)=>{p.Rch=[pick(2.12,2.87)+.06,u()<.4?1e9:pick(2.12,2.87)+.06]},(p:any)=>{p.Lc=(plan?pick(.2,.25):pick(.7,1.2))*1e-6},(p:any)=>{p.on=[0,0,0,0].map(()=>pick(52.76,53.81))},(p:any)=>{p.hy=[0,0,0,0].map(()=>pick(.45,.8))},(p:any)=>{p.dly=pick(.6e-6,1.6e-6)},
  (p:any)=>{p.cs=pick(.93,1.12)},(p:any)=>{p.kr=pick(.98,1.02)},(p:any)=>{p.kc=pick(.92,1.08)},(p:any)=>{p.v0=pick(46,51.5)},(p:any)=>{p.tf=pick(60e-9,200e-9)},(p:any)=>{p.Lk=pick(.1e-6,.2e-6)},(p:any)=>{p.Rk=pick(.005,.015)},(p:any)=>{p.Ll=pick(.3e-6,.8e-6)},(p:any)=>{p.Rl=pick(.01,.04)}]
let best:any,top:any={port:0},mot=0,plugs=0;for(let i=0;i<N;i++){const p:any=i<N*.4||!best?{n:r[0],Cm:mu*1e-6,Cp:pu*1e-6,Cn:su*1e-6,Rx,sh,Lx:nh*1e-9,bad,badC:badC*1e-6,co:coil*1e-6}:structuredClone(best);if(i<N*.4||!best)make.forEach(m=>m(p));else for(let k=0;k<1+i%3;k++)make[Math.floor(u()*make.length)](p)
  const x=sim(p,ns*1e-9,ms*1e-3);mot=Math.max(mot,x.mot);plugs=Math.max(plugs,x.plug);if(x.port>top.port){top=x;best=p}}
const f=sim(best,ns*.4e-9,ms*1e-3)
console.log(`row ${row} plan ${plan} port +${pu} socket +${su} uF ${Rx} ohm motor ${mu} uF share ${sh} track ${nh} nH | port ${top.port.toFixed(2)} (finer step ${f.port.toFixed(2)}) at ${(top.late*1e6).toFixed(0)} us, motor ${mot.toFixed(1)}${coil?`, plug ${plugs.toFixed(1)} (coil ${coil} uH)`:""}, bus ${top.bus.toFixed(2)}`)
