// Can the two RS05 push the shared desk line over the kit board's 20 V? Hand sums. node desk_volt.mjs
// RS05 manual: 0.94 Nm/Arms, 7.4 Vrms/krpm at the rotor, 480 rpm at 48 V, 15 to 60 V, 5.5 Nm peak, 11 A peak
const Kt=.94,Ke=Kt/Math.sqrt(3)*Math.SQRT2 // volt between two wires, peak, per rad/s at the output
const rpm=w=>w*60/2/Math.PI,dps=w=>w*180/Math.PI
console.log('peak back voltage per rad/s',Ke.toFixed(3),' 20 V only from',rpm(20/Ke).toFixed(0),'rpm; hand 450 deg/s gives',(Ke*7.85).toFixed(1),'V')
// guesses: head and rotor 0.006 kgm2, copper loss left out (so too high rather than too low), line capacitance unknown
const I=.006
for(const set of[18.5,17]){const hi=set*1.05,lo=set*.95,wm=hi/Ke;console.log(`\nset ${set}: ${lo.toFixed(2)} to ${hi.toFixed(2)} V, top speed about ${rpm(wm).toFixed(0)} rpm, ${(set*3).toFixed(0)} W at 3 A`)
 for(const[n,w0,T,hand]of[['normal stop, 40 deg/s, 0.5 Nm',.7,.5,0],['hand turns the head fast against the motor, 0.5 Nm, 0.2 s',7.85,.5,.2],['same on both axes, 0.5 + 0.35 Nm',7.85,.85,.2],['stop from full speed, 0.5 Nm',wm,.5,0],['stop from full speed, 5.5 Nm',wm,5.5,0]])for(const P of[0,5]){const r=[];for(const C of[1e-4,3e-4,1e-3]){let v=hi,w=w0,t=0,top=v;const dt=1e-5;while(hand?t<hand:w>0){const p=T*w-P;v=Math.sqrt(Math.max(hi*hi,v*v+2*p*dt/C));top=Math.max(top,v);if(!hand)w-=T/I*dt;t+=dt}r.push(top.toFixed(1))}console.log(`  ${n}, computer takes ${P} W: ${r.join(' / ')} V with 0.1 / 0.3 / 1 mF on the line`)}}
