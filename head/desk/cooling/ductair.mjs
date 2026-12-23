// Head as drawn with slots and duct: 39 holes like mouth and ears, 2.45 cm2, in the underside, duct behind the computer, hood over the kit's own fan. EYE HOLES OPEN. By hand, nothing measured. node ductair.mjs
// The hood can't touch the fan: all round it stays a gap, and warm air of the head gets sucked in there. That is in here, in kitslot.mjs it was not.
process.argv[2]='lib';const{good,mid,bad,bis}=await import('./kitslot.mjs')
const RHO=1.13,CP=1007,CD=.62,ROOM=25,EAR=2.94,NECK=4.6,EYE=2.09,OUT=EAR+NECK+EYE,MAX=50
const SLOT=2.45,DUCT=3.7,TURNS=3,GAPS=[1.4,1.8,2.2],LEAK=g=>Math.PI*3.2*g/10  // cm2; gap to the fan in mm, good / middle / bad
const FAN={low:[1.0,12],high:[2.62,35]},CASES=[['good',good],['middle',mid],['bad',bad]]
// slot air qs, leak ql, fan qs+ql. Fan curve a straight line, the cooler's fins halve the free flow
export const flow=(f,g,slot=SLOT,out=OUT)=>{const[V,p0]=FAN[f],v=V*1e-3,fin=p0*.5/(v*.5)**2,a=x=>x*1e-4
 const duct=q=>RHO/2*((q/(CD*a(slot)))**2+TURNS*(q/a(DUCT))**2),head=q=>RHO/2*(q/(CD*a(out)))**2,leak=q=>CD*a(LEAK(g))*Math.sqrt(2*(duct(q)+head(q))/RHO)
 const q=bis(0,v,q=>{const Q=q+leak(q);return duct(q)+head(q)+fin*Q*Q-p0*(1-Q/v)});return{q,l:leak(q)}}
// part m of the fan's air is warm air from the head: leak, plus what the slots draw back in from the neck gap
export const hot=(P,C,{q,l},c)=>{const t=P/(c.ua+RHO*CP*q*(1-c.back)),m=(l+q*c.back)/(q+l);return{air:ROOM+t,chip:ROOM+m*t+c.R*C}}
const A=CD*1e-4/Math.sqrt(1/NECK**2+1/(EAR+EYE)**2),rise=(P,c)=>bis(0,300,t=>t*(c.ua+RHO*CP*A*Math.sqrt(2*9.81*.068*t/310))-P)
const T=[[10,5],[15,10],[20,15],[30,25]]
console.log('BEFORE, no slots, eye holes open, no push from a fan: air at the nod motor / chip');for(const[P,C]of T)console.log(`  ${P} W in the head: `+CASES.map(([n,c])=>{const t=rise(P,c);return`${n} ${(ROOM+t).toFixed(0)} / ${(ROOM+t+c.R*C).toFixed(0)}`}).join('   '))
for(const f of['low','high']){console.log(`AFTER, fan ${f}: fresh air ${GAPS.map(g=>(flow(f,g).q*1e3).toFixed(2)).join(' / ')} l/s, warm air sucked in at the hood ${GAPS.map(g=>(flow(f,g).l*1e3).toFixed(2)).join(' / ')}`)
 for(const[P,C]of T)console.log(`  ${P} W in the head: `+CASES.map(([n,c],i)=>{const h=hot(P,C,flow(f,GAPS[i]),c);return`${n} ${h.air.toFixed(0)} / ${h.chip.toFixed(0)}`}).join('   '))
 console.log('  most power with the air at 50: '+CASES.map(([n,c],i)=>`${n} ${bis(0,90,P=>hot(P,P-5,flow(f,GAPS[i]),c).air-MAX).toFixed(0)} W`).join(', ')+'; warmest room at 20 W: '+CASES.map(([n,c],i)=>(MAX-hot(20,15,flow(f,GAPS[i]),c).air+ROOM).toFixed(0)).join(', '))}
