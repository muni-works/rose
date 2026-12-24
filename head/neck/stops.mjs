// The nod stop's flat part. Writes nod-block.loon (5.0 aluminium, two alike, one turned over). Neck frame: x forward, y left, z up from the foot's edge.
// Nod: a printed finger, 20 wide, on the motor's disc meets a block 20 down and 19 back. Everything stays over z 60, so the head hides it. The turn stop is a groove in the tray (tray.mjs).
import fs from 'fs'
const R=Math.PI/180,f=v=>+v.toFixed(4),AX=74,Y=24.1,T=5,HALF=10,A=20.75,RI=20,RO=29.5,E=26.2
export const FACE=55 // tray's ring is open between these two angles, from straight up
// block drawn for a finger tipped 19.5: its own frame has the motor's screw at (0,0). Angles from straight up, the face lies 10 off the finger's middle
const MID=19.5,rot=(p,a)=>[p[0]*Math.cos(a)+p[1]*Math.sin(a),-p[0]*Math.sin(a)+p[1]*Math.cos(a)] // clockwise by a
const face=u=>rot([HALF,u],MID*R),hole=[E*Math.sin(60*R),E*Math.cos(60*R)]
const arc=(r,a,b)=>{const n=Math.ceil(Math.abs(b-a)/3);return Array.from({length:n+1},(_,i)=>{const t=(a+(b-a)*i/n)*R;return[r*Math.sin(t),r*Math.cos(t)]})}
const ang=p=>Math.atan2(p[0],p[1])/R,u0=Math.sqrt(RI*RI-HALF*HALF),u1=Math.sqrt(RO*RO-HALF*HALF)
const out=[face(u0),...arc(RO,ang(face(u1)),86),[25.5,-3.6],[18.2,-3.6],...arc(17,96,72),...arc(RI,66,ang(face(u0))+1.5)]
// turned about the motor's screw until the face stands at the wanted angle
export const ear=s=>{const d=((s>0?20:19)-MID)*R,g=([x,z])=>{const q=rot([x-A,z],d);return[s*(q[0]+A),q[1]]},h=g(hole);return{x:h[0],z:AX+h[1],a:Math.abs(ang(h)),g}}
if(process.argv[1].endsWith('stops.mjs')){const D=process.argv[2]??'.',pts=p=>p.map(q=>q.map(f).join(' ')).join('  ')
 const flat=(h,p,cuts,what)=>`;; ${what} DRAWING, do not make, nothing tested. Written by stops.mjs.
[pipe [extrude 0 0 ${h} [sketch 0 0 0 1 0 0 0 1 0 #[[polygon #[${pts(p)}]]]]]
${cuts.map(q=>'  [difference '+q+']').join('\n')}]
`,at=(x,y,z,s)=>`[translate ${f(x)} ${f(y)} ${f(z)} ${s}]`
 const cs=([x,y])=>[at(x,y,-1,'[cylinder 1.7 7]'),at(x,y,-.1,'[cone 3.2 1.7 1.5]'),at(x,y,T-1.4,'[cone 1.7 3.2 1.5]')]
 fs.writeFileSync(D+'/nod-block.loon',flat(T,out.slice().reverse(),[...cs([A,0]),...cs(hole)],'Neck, nod stop block, 5.0 aluminium plate, cut flat, both holes sunk from both sides. Two alike, the back one turned over.'))
 // block must not reach out of the agreed neck where one can see it (under z 57), nor off its own screws
 const lo=Math.min(...[1,-1].flatMap(s=>out.map(p=>AX+ear(s).g(p)[1])));console.log('block: lowest point z',lo.toFixed(1),'| screws',Math.hypot(hole[0]-A,hole[1]).toFixed(1),'apart | second screw from the motor\'s axis',E,'| ear screws at',[1,-1].map(s=>[ear(s).x,ear(s).z].map(v=>v.toFixed(2)).join()).join(' and '))
 // load: finger force across the face at its middle, shared by two M3
 for(const F of[800,1700]){const m=rot([HALF,(u0+u1)/2],MID*R),n=rot([1,0],MID*R),c=[(A+hole[0])/2,hole[1]/2],M=F*((m[0]-c[0])*n[1]-(m[1]-c[1])*n[0]),d=[hole[0]-A,hole[1]],l=Math.hypot(...d);const q=[1,-1].map(s=>Math.hypot(F*n[0]/2-s*M/l*d[1]/l,F*n[1]/2+s*M/l*d[0]/l));console.log(`${F} N on the face: screws ${q.map(v=>v.toFixed(0)).join(' and ')} N across, a 10.9 M3 gives at about 2,700; press on the tray's 2.0 upright ${(Math.max(...q)/6).toFixed(0)} MPa, on the finger ${(F/(T*(u1-u0-.5))).toFixed(0)}`)}
}
