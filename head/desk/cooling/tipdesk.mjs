// Does the desk head tip? By hand, nothing weighed. Flat steel disc 22 thick, edge rounded 10 all round, standing on a closed ring 10 inside the rim.
// run: TOP='-19,101.4;-10,102.8;0,103.8;10,105.6;20,106.3' node tipdesk.mjs
// Pocket for lock and boards: r 38 x 19 and 80 x 30 x 13 (guess, the base is not laid out). Neck with turn motor 0.25 kg over the middle. Nod axis 96 over the desk, 74 over the disc.
// Nodding part: balance point 8 behind and 44 above the nod axis (before the new shell). Push level at the head's highest point, straight across the ring's nearest edge, head turned to the worst side.
const g=9.81,ro=7.85e-6,rad=Math.PI/180,AX=96
const vol=(R,h)=>{let V=0;const n=400;for(let i=0;i<n;i++){const z=h*(i+.5)/n,e=Math.min(z,h-z),r=e>=10?R:R-10+Math.sqrt(100-(10-e)**2);V+=Math.PI*r*r*h/n}return V}
const disc=(R,h)=>(vol(R,h)-Math.PI*38*38*(h-3)-80*30*13)*ro
const pts=process.env.TOP.split(';').map(s=>s.split(',').map(Number)) // nod, highest point over the nod axis
for(const h of[22])for(const D of[200,202,204,206,208,210,212]){const R=D/2,f=R-10,b=disc(R,h);let o=[];for(const[n,m]of[['light',.685],['expected',.916],['heavy',1.25]]){let w=[1e9];for(const[a,top]of pts){const x=-8*Math.cos(a*rad)+44*Math.sin(a*rad),H=AX+top;const F=g*((b+.25)*f+m*(f-Math.abs(x)))/H;if(F<w[0])w=[F,a,H]}o.push(`${n} ${w[0].toFixed(1)} N (nod ${w[1]}, top ${w[2].toFixed(0)}), slides at ${((b+.25+m)*g*.5).toFixed(0)} with friction 0.5`)}console.log(`${D} across, disc ${b.toFixed(2)} kg: ${o.join('; ')}`)}
