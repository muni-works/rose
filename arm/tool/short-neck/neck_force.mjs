// Peak push on a finger by clutch and oil damper alone: motor at full power for good, program hung. By hand model, nothing measured. node neck_force.mjs
// Head on a stiff neck. The slipping clutch pushes with its whole torque, the damper brakes with c times speed, the finger is a spring of 75 N/mm
const K=75e3,D=Math.PI/180
const peak=({T,c,r,J,run,k=K})=>{let a=0,w=0,F=0;const s=run*D,dt=2e-6;for(let t=0;t<8;t+=dt){const f=a>s?k*(a-s)*r:0;w+=(T-c*w-f*r)/J*dt;a+=w*dt;if(f>F)F=f;if(a>s&&w<=0)break}return F}
const worst=o=>Math.max(...[.01,2,5,10,20,o.max].filter(x=>x<=o.max).map(run=>peak({...o,run})))
const axes={nod:{J:.0056,max:38.4,r:.031,extra:.04},turn:{J:.0056,max:190,r:.055,extra:0}}
const show=(n,o)=>{const F=worst(o);return `${n}: ${F.toFixed(0)} N`}
for(const[n,a]of Object.entries(axes)){const T1=n==='nod'?.36:.42,Told=n==='nod'?.50:.63
 console.log(`\n${n}, finger ${a.r*1e3} mm from the axis`)
 console.log(' clutch alone, set / widest',[T1,Told].map(T=>show(T,{...a,T:T+a.extra,c:0})).join(', '))
 console.log(' stuck clutch, 5.5 Nm, damper 1.0 ',show('',{...a,T:5.5,c:1}))
 for(const T of [T1,Told,.75])console.log(` torque ${T}: `+[.1,.2,.3,.5,.8,1.2].map(c=>`c ${c} ${worst({...a,T:T+a.extra,c}).toFixed(0)} N`).join(', ')+`, steady ${((T+a.extra)/a.r).toFixed(0)}`)
 for(const T of [T1,Told]){let c=.05;while(worst({...a,T:T+a.extra,c})>36&&c<5)c+=.05;console.log(` least damper for 36 N at ${T} Nm: ${c.toFixed(2)} Nm s, top speed ${((T+a.extra)/c/D).toFixed(0)} deg/s`)}}
// The oil: 100,000 cSt silicone. Thins above about 30 per second (Gelest: 8,200 left at 10,000), to 53 % from 25 to 60 deg, up to 1.3 at 10 deg (guess from its temperature figure), +-20 % for gap and filling (guess)
console.log('\noil damper and the speeds that are left')
const ring=(h,g,mu)=>2*Math.PI*mu*h*24.35e-3**3/g
console.log(` turning, oil gap 0.3 between sleeve and neck, 20 mm high, 100,000 cSt: ${ring(.02,3e-4,98).toFixed(2)} Nm s. Wanted ${'2.2'}, so ${(2.2/ring(.02,3e-4,98)*100).toFixed(0)},000 cSt`)
const hot=.65*.53*.8,cold=1.3*1.2,c0=1.09
console.log(` one chamber: ${c0} at 25 deg, at worst hot and fast ${(c0*hot).toFixed(2)}, cold and slow ${(c0*cold).toFixed(2)}`)
for(const[n,T,left]of [['nod',.30,.04],['turn',.36,0]])for(const k of [1,2])console.log(` ${n}, ${k} chamber${k>1?'s':''}: ${((T-left)*.85/(k*c0*cold)/D).toFixed(0)} deg/s cold, ${((T-left)*.85/(k*c0*1.2)/D).toFixed(0)} at 25 deg`)
console.log('\none part failed, program hung, motor at full power')
const one=c0*hot
for(const[n,a]of Object.entries(axes)){const T1=n==='nod'?.36:.42
 console.log(` ${n}: all whole ${worst({...a,T:T1+a.extra,c:2*one}).toFixed(0)} N, one chamber empty ${worst({...a,T:T1+a.extra,c:one}).toFixed(0)} N, first clutch stuck and second at 0.70 ${worst({...a,T:.70+a.extra,c:2*one}).toFixed(0)} N, no oil at all ${worst({...a,T:T1+a.extra,c:0}).toFixed(0)} N`)
 console.log(`   option 2, one chamber: whole ${worst({...a,T:T1+a.extra,c:one}).toFixed(0)} N, clutch stuck and the motor's own limit holds at 0.6 +0.15: ${worst({...a,T:.75+a.extra,c:one}).toFixed(0)} N, clutch stuck and limit gone ${worst({...a,T:5.5,c:one}).toFixed(0)} N`)
 console.log(`   1.5 times the inertia, all whole ${worst({...a,J:a.J*1.5,T:T1+a.extra,c:2*one}).toFixed(0)} N, one chamber ${worst({...a,J:a.J*1.5,T:T1+a.extra,c:one}).toFixed(0)} N`)}
console.log('\nheat in a slipping clutch at full speed (480 rpm at 48 V): '+[48,20].map(v=>`${v} V ${(.42*50*v/48).toFixed(0)} W`).join(', '))
console.log('capacitors, 500 uF each guessed, down to 15 V at 2 W: '+[20,48].map(v=>`${v} V ${(.5*500e-6*(v*v-225)/2*1e3).toFixed(0)} ms`).join(', '))
