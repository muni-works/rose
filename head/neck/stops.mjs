// The three flat parts of the stops. Writes nod-block.loon (5.0 aluminium, two alike, one turned over), turn-stop.loon (2.0 steel) and turn-shim.loon (0.5 steel). Neck frame: x forward, y left, z up from the foot's edge.
// Nod: a printed finger, 20 wide, on the motor's disc meets a block 20 down and 19 back. Everything stays over z 60, so the head hides it. Turn: a low M3 head (5.5 across, 2.0 high) on the turn motor's fixed front meets two lugs at +-70.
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
 const LOW=2.75,h=Math.asin(LOW/A)/R+70,P=(r,a)=>[-r*Math.cos(a*R),r*Math.sin(a*R)],ar=(r,a,b)=>{const n=Math.ceil(Math.abs(b-a)/4);return Array.from({length:n+1},(_,i)=>P(r,a+(b-a)*i/n))}
 // the lug's face lies square to the screw's path, 2.75 off its middle at 70
 const fc=(r,s)=>{const m=70*R,q=[r,LOW];return[-(q[0]*Math.cos(m)-q[1]*Math.sin(m)),s*(q[0]*Math.sin(m)+q[1]*Math.cos(m))]}
 const L=[fc(15.2,1),fc(23,1),...ar(23,h+2,h+24).slice(1),...ar(15.5,h+30,360-h-30),...ar(23,-h-24,-h-2).slice(0,-1),fc(23,-1),fc(15.2,-1),...ar(15.5,-h+4,h-4)]
 const holes=[];for(let i=0;i<6;i++)holes.push(at(12*Math.cos(i*60*R),12*Math.sin(i*60*R),-1,'[cylinder 2.2 4]'));for(const a of[30,150,270])holes.push(at(9.5*Math.cos(a*R),9.5*Math.sin(a*R),-1,'[cylinder 2.03 4]'))
 const area=p=>p.reduce((s,a,i)=>{const b=p[(i+1)%p.length];return s+a[0]*b[1]-b[0]*a[1]},0),ccw=p=>area(p)<0?p.slice().reverse():p
 fs.writeFileSync(D+'/turn-stop.loon',flat(2,ccw(L),holes,'Neck, turn-stop plate, 2.0 steel, cut flat. Between shim and tray.'))
 const c=ar(15.5,0,356);fs.writeFileSync(D+'/turn-shim.loon',flat(.5,ccw(c),holes,'Neck, shim 0.5 under the turn-stop plate, so its lugs stay clear of the motor\'s fixed front.'))
 // block must not reach out of the agreed neck where one can see it (under z 57), nor off its own screws
 const lo=Math.min(...[1,-1].flatMap(s=>out.map(p=>AX+ear(s).g(p)[1])));console.log('block: lowest point z',lo.toFixed(1),'| screws',Math.hypot(hole[0]-A,hole[1]).toFixed(1),'apart | second screw from the motor\'s axis',E,'| ear screws at',[1,-1].map(s=>[ear(s).x,ear(s).z].map(v=>v.toFixed(2)).join()).join(' and '))
 // load: finger force across the face at its middle, shared by two M3
 for(const F of[800,1700]){const m=rot([HALF,(u0+u1)/2],MID*R),n=rot([1,0],MID*R),c=[(A+hole[0])/2,hole[1]/2],M=F*((m[0]-c[0])*n[1]-(m[1]-c[1])*n[0]),d=[hole[0]-A,hole[1]],l=Math.hypot(...d);const q=[1,-1].map(s=>Math.hypot(F*n[0]/2-s*M/l*d[1]/l,F*n[1]/2+s*M/l*d[0]/l));console.log(`${F} N on the face: screws ${q.map(v=>v.toFixed(0)).join(' and ')} N across, a 10.9 M3 gives at about 2,700; press on the 2.0 sheet ${(Math.max(...q)/6).toFixed(0)} MPa, on the finger ${(F/(T*(u1-u0-.5))).toFixed(0)}`)}
}
