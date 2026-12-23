// Third way: a gear between RS05 and clutches, so the head can't be fast even with the motor at full speed. By hand model, nothing measured. node neck_slow.mjs
// RS05: 480 rpm without load at 48 V (maker, +-10 %), taken as proportional to the voltage. Behind the gear two clutches in series, both set alike
const D=Math.PI/180,K=75e3,free=v=>480*6*v/48
const peak=({T,J,r,run,v,extra=0})=>{let a=0,w=0,F=0;const s=run*D,V=v*D,dt=2e-6;for(let t=0;t<20;t+=dt){const f=a>s?K*(a-s)*r:0
 // clutch: drags the head up to the gear's speed, brakes it if it's faster. The leftover weight helps
 const need=J*(V-w)/dt-extra+f*r,q=Math.max(-T,Math.min(T,need));w+=(q+extra-f*r)/J*dt;a+=w*dt;if(f>F)F=f;if(a>s&&w<=0)break}return F}
const ax={nod:{J:.0056,r:.031,T:.36,extra:.04,n:80},turn:{J:.0056,r:.055,T:.42,n:50}}
for(const[n,a]of Object.entries(ax)){console.log(`\n${n}, extra gear ${a.n}:1, finger at ${a.r*1e3} mm`)
 for(const[name,V]of[['desk 20 V',20],['robot 48 V',48],['60 V, most the motor is listed for',60],['60 V, 10 % faster',66],['94 V, brake board dead, not listed',94]]){const v=free(V)/a.n
  const p=o=>Math.max(...[1,5,15].map(run=>peak({...a,v,run,...o}))).toFixed(0)
  console.log(`  ${name}: at most ${v.toFixed(0)} deg/s, ${p({})} N, with 1.5 times the inertia ${p({J:a.J*1.5})} N, both clutches stuck ${p({T:5.5*a.n*.5})} N`)}
 console.log(`  lasting push ${((a.T+(a.extra||0))/a.r).toFixed(0)} N, heat in a slipping clutch at 48 V ${(a.T*free(48)/a.n*D).toFixed(2)} W, by hand 100 mm from the axis ${(a.T/.1).toFixed(1)} N`)}
