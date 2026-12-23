// Section through the neck's waist, 35 over the foot's edge (outside r 26.5 from 32 up to the shoulder). Writes waist.svg and prints the room left. Nothing measured on a part.
import fs from 'fs'
const OUT=26.5,SKIN=1.2,GAP=.8,MOTOR=23,PRINT=.3 // outside agreed; print tolerance on every wall, as asked
const IN=MOTOR+GAP,FLOOR=OUT-SKIN
const big=1.143,small=.864                        // AS22759/32, biggest finished diameter: 22 gauge .043+.002 in, 26 gauge .032+.002 in
const wires=[['computer +',big,'#c62828'],['ground',big,'#222'],['ground',big,'#222'],['motor +',big,'#ef6c00'],['USB',small,'#2e7d32',2],['CAN',small,'#1565c0',2]]
const A=[-50,-30,-10,10,30,50]
const lip=FLOOR-big-.05-IN
const say=(n,v,w)=>console.log(n.padEnd(46)+v.toFixed(2).padStart(6)+w.toFixed(2).padStart(8))
console.log(''.padEnd(46)+'  drawn   worst');say('skin outside the slot',SKIN,SKIN-PRINT);say('shell to motor',GAP,GAP-PRINT);say('wire to motor, wire lying on the slot floor',FLOOR-big-MOTOR,FLOOR-big-MOTOR-PRINT);say('wire to motor, wire pushed in against the lip',IN+lip-MOTOR,IN+lip-MOTOR-PRINT);say('lip that holds the wire',lip,lip)
const I=3.5,Rm=.054*1.13;console.log(`22 gauge at ${I} A (the kit's plug limit), about ${Rm.toFixed(3)} ohm/m at 60 degrees (by hand): ${(I*I*Rm).toFixed(2)} W per metre, ${(I*Rm*.4*1.5).toFixed(2)} V over 0.4 m there and back (two grounds)`)
const o=[],pol=(cx,cy,s)=>(r,a)=>{const t=a*Math.PI/180;return[cx+s*r*Math.sin(t),cy-s*r*Math.cos(t)]}
const ringp=(P,r0,r1,a0,a1)=>{const p=[];for(let i=0;i<=60;i++)p.push(P(r1,a0+(a1-a0)*i/60));for(let i=60;i>=0;i--)p.push(P(r0,a0+(a1-a0)*i/60));return p.map(q=>q.map(v=>v.toFixed(1)).join(',')).join(' ')}
const draw=(P,s,a0,a1,labels)=>{o.push(`<polygon points="${ringp(P,labels?20.6:0,MOTOR,a0,a1)}" fill="#c9ccd1" stroke="#555"/><polygon points="${ringp(P,IN,OUT,a0,a1)}" fill="#f6f6f3" stroke="#222"/>`)
 wires.forEach(([n,d,c,two],k)=>{if(A[k]<a0||A[k]>a1)return;const w=((two||1)*d+.12)/2,R=FLOOR-d/2-.02,da=v=>v/R*180/Math.PI,m=(two?two*d*.42:d*.4) // slot half width, mouth half width
  o.push(`<polygon points="${ringp(P,FLOOR-d-.05,FLOOR,A[k]-da(w),A[k]+da(w))}" fill="#fff" stroke="#222"/><polygon points="${ringp(P,IN-.02,FLOOR-d-.04,A[k]-da(m),A[k]+da(m))}" fill="#fff" stroke="none"/>`)
  for(const e of two?[-d/2,d/2]:[0]){const[x,y]=P(R,A[k]+da(e));o.push(`<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${(d/2*s).toFixed(1)}" fill="${c}"/>`)}
  if(labels){const[x,y]=P(OUT+.45,A[k]);o.push(`<text x="${x}" y="${y}" text-anchor="middle">${n}</text>`)}})}
const s=9;draw(pol(270,350,s),s,-180,180,0);o.push(`<path d="M270 ${350+IN*s+1}V${350+OUT*s-1}" stroke="#f6f6f3" stroke-width="3"/><path d="M270 350V${350+MOTOR*s-1}" stroke="#c9ccd1" stroke-width="3"/>`)
const S=60,P=pol(930,1790,S);draw(P,S,-14.5,14.5,1)
const dim=(r0,r1,a,t)=>{const p=P(r0,a),q=P(r1,a);o.push(`<path d="M${p}L${q}" stroke="#b00" stroke-width="2.5"/>`);for(const v of[p,q])o.push(`<circle cx="${v[0]}" cy="${v[1]}" r="3" fill="#b00"/>`);o.push(`<text x="${(p[0]+q[0])/2+9}" y="${(p[1]+q[1])/2+5}" fill="#b00" font-weight="600">${t}</text>`)}
dim(FLOOR,OUT,-10.0,'skin 1.2');dim(MOTOR,IN,-5.4,'0.8');dim(MOTOR,OUT-SKIN-big,10,`${(FLOOR-big-MOTOR).toFixed(1)}`);dim(IN,OUT,0,'wall 2.7')
const tx=(x,y,t,w=400,z=16)=>o.push(`<text x="${x}" y="${y}" font-weight="${w}" font-size="${z}">${t}</text>`)
tx(40,40,"Neck's waist from above, 35 mm over its foot",700,20);tx(225,355,'motor');tx(215,376,'(stands still)');tx(900,520,'motor (stands still)');tx(560,90,'Two of the six slots, enlarged',700);tx(560,112,'The shell and its wires turn together. A lip on each side holds the wire in.')
fs.writeFileSync('waist.svg',`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1340 640" font-family="sans-serif" font-size="15"><rect width="1340" height="640" fill="#fff"/>${o.join('\n')}</svg>\n`)
