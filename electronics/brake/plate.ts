// How much do metal plates above and below weaken a small air coil? Image method, perfect conductor (worst case), turn by turn. Calculated, nothing measured. Run: node plate.ts
const mu=4e-7*Math.PI
const M=(a:number,x:number,D:number,K=48)=>{let s=0;for(let i=0;i<K;i++)for(let j=0;j<K;j++){const p=2*Math.PI*i/K,q=2*Math.PI*(j+.5)/K,dy=a*Math.cos(p)-a*Math.cos(q),dz=a*Math.sin(p)-a*Math.sin(q)+D;s+=Math.cos(p-q)/Math.hypot(x,dy,dz)}return mu/4/Math.PI*a*a*s*(2*Math.PI/K)**2}
const wh=(a:number,l:number,n:number)=>{const r=a/25.4e-3,L=l/25.4e-3;return r*r*n*n/(9*r+10*L)*1e-6}
for(const [name,a,l,n] of [["long: 14 turns, 14.7 mm",2.25e-3,14.7e-3,14],["short, my guess for 2222SQ-221: 9 turns, 5.2 mm",2.4e-3,5.2e-3,9]] as [string,number,number,number][]){const L0=wh(a,l,n),p=l/n
 // turns of an image: mirrored in the plate, so the tangential current along the axis keeps the coil's sense about its axis reversed: opposes
 const img=(D:number)=>{let s=0;for(let i=0;i<n;i++)for(let j=0;j<n;j++)s+=-Mimg(a,(i-j)*p,D);return s}
 const Mimg=(a:number,x:number,D:number,K=48)=>{let s=0;for(let i=0;i<K;i++)for(let j=0;j<K;j++){const u=2*Math.PI*i/K,q=2*Math.PI*(j+.5)/K;/* image: z -> 2d - z, horizontal current reversed, vertical kept */const y2=a*Math.cos(q),z2=D-a*Math.sin(q),jy=a*Math.sin(q),jz=a*Math.cos(q);const iy=-a*Math.sin(u),iz=a*Math.cos(u);s+=(iy*jy+iz*jz)/Math.hypot(x,a*Math.cos(u)-y2,a*Math.sin(u)-z2)}return -mu/4/Math.PI*s*(2*Math.PI/K)**2}
 console.log(`${name}: ${(L0*1e9).toFixed(0)} nH free`)
 for(const [t,up,dn] of [["rose's place: axis 6.0 mm under the plate, 7.4 above the case",6.0,7.4],["plate 1 mm above the coil, case as above",3.9,7.4],["copper right under the coil, plate as planned",6.0,2.95],["5 mm above the coil and below the board",7.9,9.5]] as [string,number,number][]){let d=0;const T=(up+dn)*1e-3
  d+=img(2*up*1e-3)+img(2*dn*1e-3)+0;console.log(`  ${t}: ${(d*1e9).toFixed(1)} nH (${(d/L0*100).toFixed(1)} %)`)}}
// Steel above and below (rose, 2026-12-22: motor backs 1.5 mm above the board's 8 mm, steel sheet below at a distance still open).
// Steel is a conductor AND magnetic: fast fields see mostly the conductor, slow ones the magnet. Real steel lies between the two limits
// g = -1 (perfect conductor, L falls) and g = +1 (perfect magnet, L rises). All repeated mirror images counted. Endless flat plates.
{const refl=(a:number,x:number,D:number,K=48)=>{let s=0;for(let i=0;i<K;i++)for(let j=0;j<K;j++){const u=2*Math.PI*i/K,q=2*Math.PI*(j+.5)/K;s+=(-Math.sin(u)*Math.sin(q)+Math.cos(u)*Math.cos(q))*a*a/Math.hypot(x,a*Math.cos(u)-a*Math.cos(q),a*Math.sin(u)-D+a*Math.sin(q))}return mu/4/Math.PI*s*(2*Math.PI/K)**2}
 const N=12
 for(const [name,a,l,n] of [["long, 14 turns",2.25e-3,14.7e-3,14],["short, 9 turns",2.4e-3,5.2e-3,9]] as [string,number,number,number][]){const L0=wh(a,l,n),p=l/n
  // pairs of turns i-j appear n-|k| times
  const all=(fn:(x:number)=>number)=>{let s=0;for(let k=-(n-1);k<n;k++)s+=(n-Math.abs(k))*fn(k*p);return s}
  const dL=(up:number,dn:number,g1:number,g2:number)=>{let s=0;const T=up+dn;for(let k=0;k<N;k++){s+=g1**(k+1)*g2**k*all(x=>-refl(a,x,2*(up+k*T)))+g1**k*g2**(k+1)*all(x=>-refl(a,x,2*(dn+k*T)));s+=2*(g1*g2)**(k+1)*all(x=>M(a,x,2*(k+1)*T))}return s}
  console.log(`steel, ${name}: change of L as conductor / as magnet / worst mix`)
  for(const gap of [1,3,5,10]){const up=5.05e-3,dn=(4.45+gap)*1e-3,v=[[-1,-1],[1,1],[-1,1],[1,-1]].map(([x,y])=>dL(up,dn,x,y)/L0*100);console.log(`  sheet ${gap} mm below the board: ${v[0].toFixed(1)} % / ${v[1].toFixed(1)} % / ${Math.min(...v).toFixed(1)} to ${Math.max(...v).toFixed(1)} %`)}}
 // stray field of a small coil (dipole lying parallel to the plates), against the same coil without plates
 const B=(x:number,y:number,z:number)=>{const r2=x*x+y*y+z*z;return (3*x*x/r2-1)/r2**1.5}
 for(const gap of [1,3,10])for(const r of [15,20,50]){const up=5.05,dn=4.45+gap,T=up+dn
  const F=(x:number,y:number,g:number)=>{let s=B(x,y,0);for(let k=0;k<200;k++)s+=-g*(B(x,y,2*(up+k*T))+B(x,y,2*(dn+k*T)))+2*B(x,y,2*(k+1)*T);return s*r**3/2}
  console.log(`  field at ${r} mm, sheet ${gap} mm below, times the free field on the axis: conductor ${F(r,0,-1).toFixed(2)} on the axis, ${F(0,r,-1).toFixed(2)} beside; magnet ${F(r,0,1).toFixed(2)}, ${F(0,r,1).toFixed(2)}`)}}
// heat of the short one, 0.6 mm wire
{const len=9*2*Math.PI*2.4e-3,A=Math.PI*.3e-3**2,R=1.72e-8*1.3*len/A,g=8960*len*A;console.log(`short coil, 0.6 mm wire: ${(R*1e3).toFixed(1)} mohm, ${(g*1e3).toFixed(2)} g, +${(25.4**2*R*.23/g/385).toFixed(0)} K in the longest fall, +${(25.4**2*R*.89/g/385).toFixed(0)} K until the cut-off (0.89 s)`)}
