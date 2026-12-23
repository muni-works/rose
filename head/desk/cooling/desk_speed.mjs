// Fastest speed from which both axes can stop together without the shared desk line passing 20 V. Starts at 19.4 V (highest with the PPSTrigger at 18.5). By hand, nothing measured. node desk_speed.mjs
// Charger can't take anything back. Known (RobStride RS05 manual): 0.94 Nm per Arms, line 15 to 60 V. Guesses: C line capacitance, J head and rotor about one axis, R ohm per phase, D drag, Q what two drives use, computer on at least 5 W.
const V0=19.4,VM=20,Kt=.94,deg=Math.PI/180,T0=[.5,.35]
// torque each axis brakes with: worst of many up to its limit. G: weight pushing the nod axis on, over its whole way of 39 degrees, then the stop
const top=(w0,o)=>{let worst=V0;for(let k=1;k<=20;k++){let E=0,hi=0;const dt=1e-4,ax=o.lim.map((L,i)=>({T:L*k/20,w:w0,G:i?0:o.G,a:0}))
 // way down at even speed first
 const pw=(T,w)=>T*w-3*o.R*(T/Kt)**2
 {const g=Math.max(0,o.G-o.D),p=pw(g,w0)-o.P-o.Q;E=Math.max(0,p*(39*deg/w0));hi=E}
 for(let t=0;t<5&&ax.some(a=>a.w>0);t+=dt){let p=-o.P-o.Q;for(const a of ax)if(a.w>0){const T=a.T+a.G;p+=pw(Math.min(T,Math.max(a.T,a.G)+a.T),a.w);a.w-=Math.max(.02,a.T+o.D)/o.J*dt}E=Math.max(0,E+p*dt);hi=Math.max(hi,E)}
 worst=Math.max(worst,Math.sqrt(V0*V0+2*hi/o.C))}return worst}
const best=o=>{let b=0;for(let w=2;w<=400;w+=w<60?1:5){if(top(w*deg,o)>=VM)break;b=w}return b>=400?'400+':b}
const cases=[['no losses at all',{R:0,D:0,Q:0}],['0.5 ohm, no drag, drives use nothing',{R:.5,D:0,Q:0}],['0.5 ohm, drag 0.13, drives 0.35 W',{R:.5,D:.13,Q:.35}],['1 ohm, drag 0.13, drives 0.35 W',{R:1,D:.13,Q:.35}]]
for(const[P,n]of[[5,'computer on (5 W)'],[0,'computer off']])for(const G of[0,.29])for(const[l,c]of cases)console.log(`${n}, ${G?'nod lowering a heavy head first':'level'}, ${l}: deg/s at 0.1 / 0.3 / 1 mF, J 0.006 then 0.012: `+[.006,.012].map(J=>[1e-4,3e-4,1e-3].map(C=>best({...c,P,G,J,C,lim:T0})).join(' / ')).join('  |  '))
console.log('highest V at 20 / 40 deg/s, 0.3 mF, J 0.012:');for(const P of[5,0])for(const G of[0,.29])for(const[l,c]of cases)console.log(' ',P?'on ':'off',G?'lowering':'level   ',l+':',[20,40].map(w=>top(w*deg,{...c,P,G,J:.012,C:3e-4,lim:T0}).toFixed(2)).join(' / '))
console.log('torque limit not working (5.5 Nm), speed limit working, computer on, 0.5 ohm, J 0.012, 0.1/0.3/1 mF:',[1e-4,3e-4,1e-3].map(C=>best({R:.5,D:0,Q:0,P:5,G:0,J:.012,C,lim:[5.5,5.5]})).join(' / '))
