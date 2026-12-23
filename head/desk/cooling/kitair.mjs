// Air through the final shell (shell/shell-front.loon, shell-rear.loon) with the kit board in it, by hand. Nothing measured. node kitair.mjs
// Openings: ears 2 x 1.47 cm2 (35 holes each), neck gap 230 x 2 mm. Eyes: 15 across, less the camera's lens 8.5 x 8.5. The mouth is closed by the speaker and its silicone.
const EAR=2.94,NECK=4.6,EYE=2*(Math.PI*.75**2-.85**2),RHO=1.13,CP=1007,CD=.62,DZ=.068,SKIN=.0608
const U=(hi,ho)=>1/(1/hi+.0025/.25+1/ho)                          // wall 2.5 of PA12
const eff=(a,b)=>1/Math.sqrt(1/a**2+1/b**2)*1e-4*CD
const rise=(P,A,fan,UA)=>{let lo=0,hi=400;for(let i=0;i<60;i++){const t=(lo+hi)/2,q=Math.max(fan*1e-3,A*Math.sqrt(2*9.81*DZ*t/310));if(t*(UA+RHO*CP*q)>P)hi=t;else lo=t}return lo}
console.log('eyes open',EYE.toFixed(1),'cm2 of',(EYE+EAR+NECK).toFixed(1))
for(const[n,out]of[['eyes open',EAR+EYE],['eyes closed',EAR]]){const A=eff(NECK,out);console.log(n,': pressure needed for 1.2 l/s',(RHO/2*(1.2e-3/A)**2).toFixed(0),'Pa')
 for(const P of[15,20,30]){const r=[[12,8],[19,10.5],[30,13]].map(([hi,ho])=>rise(P,A,0,U(hi,ho)*SKIN).toFixed(0));console.log('  '+P+' W in the head, no push from a fan: air in the head',r[1],'warmer than the room (',r[2],'to',r[0],')')}}
for(const f of[.3,.6,1.2])console.log('if a fan really moved',f,'l/s: 30 W',rise(30,0,f,U(19,10.5)*SKIN).toFixed(0),'warmer (with the skin counted)')
