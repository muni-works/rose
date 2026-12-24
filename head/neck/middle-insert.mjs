// REPLACED by tray.mjs, kept for reference only. can the nod motor's three pins pass the gap between the nod stops, and how much is left; disc turned so the gap is easiest
const R=Math.PI/180,ARM=4.8,sF=20*R,sB=19*R;let best=[-9]
for(let rot=0;rot<120;rot++)for(let dx=-5;dx<=5;dx+=.05){let w=9;const P=[0,1,2].map(i=>[9.5*Math.cos((rot+120*i)*R)+dx,9.5*Math.sin((rot+120*i)*R)])
 for(let h=0;h<=45;h+=.25)for(const[x,z]of P){const Z=z+h,X=x
  // distance to the two stop faces and the ring between r 17.6 and 24.5 (pin radius 2)
  for(const[s,t]of[[1,sF],[-1,sB]])for(let r=17.6;r<=24.5;r+=.7){const l=Math.sqrt(r*r-ARM*ARM),px=s*(ARM*Math.cos(t)+l*Math.sin(t)),pz=-ARM*Math.sin(t)+l*Math.cos(t);w=Math.min(w,Math.hypot(px-X,pz-Z)-2)}
  if(Math.hypot(X,Z)>17.6&&Math.hypot(X,Z)<24.5&&(Z<0))w=-1}
 if(w>best[0])best=[w,rot,dx]}
console.log('pins pass with',best[0].toFixed(2),'left on each side, disc turned to',best[1],'motor shifted sideways by',best[2].toFixed(2))
// closing the gap at the right upright: strip 24 wide on average, 3 thick, 20 free over the feet
const I=24*27/12;console.log('pulling one upright in by 0.1 at 20 over the feet:',(3*69000*I/8000*.1).toFixed(0),'N by hand')
