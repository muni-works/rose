// One RS05 turns the head, one nods it, straight on the joints: no clutch, gear, spring or board (Cam, 23 December). How hard does it press on a finger?
// Hand model, nothing measured. node neck_direct.mjs [inertia factor]
// The motor holds a set speed with at most the set torque. Finger: spring of 75 N per mm (hart's figure). Head 0.94 kg, inertia 0.0056 kg m2 (guess, rotor not in it).
// RS05 by the maker's manual of 13 July 2026: 5.5 Nm peak, 480 rpm +-10 % without load at 48 V, 15 to 60 V. Speed taken as proportional to the voltage.
const D=Math.PI/180,K=75e3,PEAK=5.5,free=v=>480*6*v/48,JF=+(process.argv[2]||1)
const peak=({J,r,T,V,W=0,run,full})=>{let a=0,w=0,F=0;const s=run*D,v=V*D,dt=2e-6;for(let t=0;t<20;t+=dt){const f=a>s?K*(a-s)*r:0,q=full?T*Math.max(0,1-w/v):Math.max(-T,Math.min(T,J*(v-w)/dt-W+f*r));w+=(q+W-f*r)/J*dt;a+=w*dt;if(f>F)F=f;if(a>s&&w<=0)break}return F}
// torque just to hold the head at 19 back (balance.mjs): expected 0.21, heavy 0.29; motor's own drag about 0.13 (gryp, guess)
const DRAG=.13,ax={nod:{T:.5,W:.21,V:[10,20,40],short:5,long:30,at:[['neck, tightest place',.031],['edge of the head',.100]]},turn:{T:.35,W:0,V:[20,40,60],short:5,long:90,at:[['near the neck',.055],['edge of the head',.075]]}}
for(const[n,x]of Object.entries(ax))for(const[where,r]of x.at){const o={J:.0056*JF,r,T:x.T,W:x.W},p=q=>Math.max(...[2,10,20].map(run=>peak({...o,...q,run}))).toFixed(0)
 console.log(`${n}, ${where} (${r*1e3} mm)
  limits hold, ${x.T} Nm: lasting ${((x.T+x.W)/r).toFixed(0)} N, first hit ${x.V.map(V=>V+' deg/s '+p({V})+' N').join(', ')}
  sender hangs, motor times out and goes limp: lasting at most ${(Math.max(0,x.W-DRAG)/r).toFixed(0)} N, first hit as above
  motor ignores its limits: lasting ${((PEAK+x.W)/r).toFixed(0)} N, first hit after ${x.short} / ${x.long} degrees of swing: ${[15,20,48].map(u=>u+' V '+[x.short,x.long].map(run=>peak({...o,T:PEAK,V:free(u),run,full:1}).toFixed(0)).join(' / ')+' N').join(', ')}`)}
