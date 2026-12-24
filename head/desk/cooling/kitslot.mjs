// Head with a slot in the underside behind the neck and a printed duct from it to the suction side of the kit's own fan. By hand, nothing measured. node kitslot.mjs
// In: slot. Out: ears 2.94 cm2 and the gap round the neck 4.6. Eyes closed, mouth closed by the speaker. All powers in W, room 25.
const RHO=1.13,CP=1007,CD=.62,G=9.81,EAR=2.94,NECK=4.6,SKIN=.0608,ROOM=25,DUCT=4
const U=(hi,ho)=>1/(1/hi+.0025/.25+1/ho),bis=(lo,hi,f)=>{for(let i=0;i<70;i++){const m=(lo+hi)/2;f(m)>0?hi=m:lo=m}return(lo+hi)/2}
// fan: free flow l/s, pressure Pa. The cooler's fins halve the free flow (guess). High: 40 mm Orin Nano fan sold by Seeed (AD4010B05M-P09, 5.55 CFM, 3.59 mmH2O). Low: guess for the kit's own, smaller one. Straight line between
const FAN={low:[1.0,12],high:[2.62,35]}
const loss=(q,slot,out,turns)=>RHO/2*((q/(CD*slot*1e-4))**2+(q/(CD*out*1e-4))**2+turns*(q/(DUCT*1e-4))**2)
const flow=(f,slot,out,turns)=>{const[V,p]=FAN[f],v=V*1e-3,fin=p*.5/(v*.5)**2;return bis(0,v,q=>fin*q*q+loss(q,slot,out,turns)-p*(1-q/v))}
// P all in, C the chip's share, back: part of the drawn-in air that is the head's own warm air, R chip to cooler air K/W
const hot=(P,C,q,back,ua,R)=>{const w=RHO*CP*q,t=P/(ua+w*(1-back));return{air:ROOM+t,chip:ROOM+back*t+R*C}}
const good={ua:U(30,13)*SKIN,back:.1,R:1},mid={ua:U(19,10.5)*SKIN,back:.25,R:1.5},bad={ua:U(12,8)*SKIN,back:.5,R:2}
export{flow,hot,good,mid,bad,bis}
if(process.argv[2]!=='lib'){
for(const slot of[3,4,5]){for(const f of['low','high']){const q=flow(f,slot,EAR+NECK,3);console.log(`slot ${slot} cm2, fan ${f}: ${(q*1e3).toFixed(2)} l/s`);for(const[P,C]of[[15,10],[20,15],[30,25]])console.log(`   ${P} W in all: air in the head / chip  `+[['good',good],['middle',mid],['bad',bad]].map(([n,c])=>{const h=hot(P,C,q,c.back,c.ua,c.R);return n+' '+h.air.toFixed(0)+' / '+h.chip.toFixed(0)}).join('   '))}}
// fan speed cut to 60 percent for quiet: flow goes with speed
console.log('without slot, fan only stirs:');const A=CD*1e-4/Math.sqrt(1/NECK**2+1/EAR**2);for(const[P,C]of[[15,10],[20,15],[30,25]])console.log(`   ${P} W in all: `+[good,mid,bad].map(c=>{const t=bis(0,300,t=>t*(c.ua+RHO*CP*A*Math.sqrt(2*G*.068*t/310))-P);return(ROOM+t).toFixed(0)+' / '+(ROOM+t+c.R*C).toFixed(0)}).join('   '))
// time until the chip slows down at 99 with 25 W on it, starting warm from 15 W in all. Chip with cooler 120 J/K, head's inside 190 J/K (guess)
const LIM=99,run=(q,c,slot)=>{let a=slot?hot(15,10,q,c.back,c.ua,c.R).air-ROOM:bis(0,300,t=>t*(c.ua+RHO*CP*A*Math.sqrt(2*G*.068*t/310))-15),b=(slot?c.back:1)*a+c.R*10;for(let s=0;s<14400;s++){const w=slot?RHO*CP*q*(1-c.back):RHO*CP*A*Math.sqrt(2*G*.068*a/310),h=(b-(slot?c.back:1)*a)/c.R;b+=(25-h)/120;a+=(h+5-a*(c.ua+w))/190;if(b+ROOM>LIM)return(s/60).toFixed(0)+' min'}return'never (4 h)'}
console.log('25 W on the chip, warm start:',[['no slot',0,0],['slot 4, fan low',flow('low',4,EAR+NECK,3),1],['slot 4, fan high',flow('high',4,EAR+NECK,3),1]].map(([n,q,s])=>n+': '+[good,mid,bad].map(c=>run(q,c,s)).join(' / ')).join('; '))
// lasting power: chip under 85 and air under 45, 5 W beside the chip
for(const f of['low','high']){const q=flow(f,4,EAR+NECK,3);console.log('for good with slot 4, fan',f,':',[good,mid,bad].map(c=>{let P=5;while(P<60){const h=hot(P+.5,P-4.5,q,c.back,c.ua,c.R);if(h.air>45||h.chip>85)break;P+=.5}return P+' W in all'}).join(' / '))}}
