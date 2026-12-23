// Does everything fit inside the agreed outside of the neck? Heights z over the tool plate's rest (foot edge 0), nod axis at 74. By hand, nothing measured on a part.
const smin=(a,b,w)=>{const h=Math.max(0,Math.min(1,.5+.5*(b-a)/w));return b+(a-b)*h-w*h*(1-h)}
// agreed outside: round foot and waist, then the soft shoulder
const Z=[0,2.5,5.5,11,16,21,27,32,88],B=[37.5,36.6,34.9,31.2,28.8,27.4,26.6,26.5,26.5]
const foot=z=>{let i=0;while(i<Z.length-2&&z>Z[i+1])i++;const t=(z-Z[i])/(Z[i+1]-Z[i]);return B[i]+t*(B[i+1]-B[i])}
const half=(q)=>q>=41?0:31*(1-(q/41)**2.5)**.4            // shoulder: half width in y at distance q from the nod axis
const reach=(y)=>Math.abs(y)>=31?0:41*(1-(Math.abs(y)/31)**2.5)**.4 // shoulder: distance from the nod axis at y
const out=[];const row=(what,has,needs)=>out.push([what,has.toFixed(1),needs.toFixed(1),(has-needs).toFixed(1)])
// RS05, from RobStride's own 3D file: body r 23, 44 long, socket mouth at 22.5, floor at 16.5, 5.0 to 10.2 over its back, 13.9 wide
const back=+(process.argv[2]??.6),front=back+44,mouth=22.5,deep=6,plug=11.8,bend=5   // plug length from a seller's listing, bend is lymb's figure
const tip=mouth-deep+plug,w=1.6
for(const z of [5,7.6,10.2]) row(`turn motor's plug at z ${(back+z).toFixed(1)}, corner`,foot(back+z)-w,Math.hypot(tip,6.95))
{let worst=9e9,at=0;const R=3,o=.9;for(let a=0;a<=90;a+=2){const c=a*Math.PI/180,x=tip+R*Math.sin(c)+o*Math.sin(c),z=back+7.6-R*(1-Math.cos(c))+o*Math.cos(c);const l=foot(z)-w-x;if(l<worst){worst=l;at=z}}row(`its wires, bent down at the plug, radius 3, tightest at z ${at.toFixed(1)}`,worst,0)}
row('waist: motor, 0.8 of air, wall 2.7 with the wires in it, see waist.mjs',foot(32),23+.8+2.7)
row('yoke plate between the motors (pad 0.8 + 4.5 + 0.3 of air), under the middle',74-23-front,5.6)
row('nod motor in the shoulder, half width at its rim',half(23),22+3)
row('nod output: arm hub on the disc (pad 0.8 + 5)',half(16),22+.8+5)
row("nod motor's plug and wires, plug end y 17",reach(17)-w,tip+bend)
// loop: both layers lie in the foot, beside the plug. Angles from the plug's middle
{const o=.9,rise=(0+.2+o)-(back-o);row('contact wires, 1.8, out under the motor and over the claws (top at 0): slope over 1.9 of way',1,Math.max(0,rise)/1.9)}
const plugHalf=Math.atan2(6.95+2,mouth)*180/Math.PI,s=plugHalf+5,T=190,extra=10
const f=t=>s+(t+(T+extra))/2 // from (f-s)+(f-s-t)=T+extra
row('loop: free angle from the plug round to the plug again',360-2*plugHalf,f(T)-s+5)
for(const z of [2,5,7]) row(`loop: fold radius at z ${z} (wire 1.8, inner wall r 24.4)`,(foot(z)-w-24.4)/2,3)
const M=5.5,r=20.75;const F=M/(r/1000)
console.log(out.map(o=>o[0].padEnd(66)+o.slice(1).map(x=>x.padStart(7)).join('')).join('\n'));console.log('columns: has, needs, left')
console.log(`fold runs from ${f(0).toFixed(0)} to ${f(T).toFixed(0)} degrees, plug zone is ±${plugHalf.toFixed(0)}`)
console.log(`turn stop: screw on r ${r} takes ${F.toFixed(0)} N at the motor's peak ${M} Nm; bending of an M3 core 2.4, 1.5 up: ${(F*1.5/(Math.PI*2.4**3/32)).toFixed(0)} MPa`)
