// Rough section of the flat lock for neck 2a (FLAT_LOCK.md), by hand, not to build from. node flat_lock_section.mjs [out.svg]. h = height, 20 = surface of disc or skin, 15.5 = plate's top. Rectangles [name,r0,r1,h0,h1]
import {writeFileSync} from 'node:fs'
const D=Math.PI/180
const top=[['turning foot over the skin',34,37.5,20.3,26,'#cfd6dd'],['turning wall outside the bearing',31,35,13,20.3,'#cfd6dd'],['bearing 50x62x6',25,31,12.6,18.6,'#8fa3b5'],['plug, stands still',23,33.3,19,25.3,'#3b9a5f'],
 ['motor',0,23,14,58,'#555'],['bearing seat',23.2,25,12.5,20,'#4a78b8'],['long sleeve',23.2,24.2,20,56,'#4a78b8'],['slide ring',24.2,25.2,50,55,'#7b3fa0'],['neck wall',25.3,26.5,37,58,'#cfd6dd'],['hub',21.8,24.8,6.2,12.5,'#4a78b8'],['lug',24.8,27.6,6.2,9.4,'#4a78b8'],['motor floor',0,22,12.5,13.9,'#4a78b8'],['contacts',0,18.5,4,12.4,'#ddd']]
const torso=[['claw with shoulder',25,35.4,9.6,12.4,'#d9a52c'],['torso wall',27.8,29.8,3.2,9.6,'#d9a52c'],['slim tube',23.8,25.6,-23,6,'#d9a52c'],['ledge under the lugs',21.8,28.2,3.2,6,'#d9a52c'],['flange',25.6,32.4,-23,-20,'#d9a52c']]
const latch=[['latch arm',25,41.5,5,8,'#e67e22'],['latch tab',38.5,41.5,8,20,'#e67e22']]
const lean=[...top,...torso],crush=['crush ring',30.8,32.3,-20,1.5,'#c0392b']
const still=[['lip',30.7,35.7,1.5,9.5,'#c0392b'],['plate',40,75,4.5,15.5,'#bbb'],['skin',42,75,16,20,'#eee'],['shoulder motor',43,58.5,-84.5,-19.5,'#444']]
const px=35.7,ph=9.5
const pts=(r0,r1,h0,h1,s=.25)=>{const P=[];for(let a=0;a<=1;a+=s/Math.max(r1-r0,s))P.push([r0+a*(r1-r0),h0],[r0+a*(r1-r0),h1]);for(let a=0;a<=1;a+=s/Math.max(h1-h0,s))P.push([r0,h0+a*(h1-h0)],[r1,h0+a*(h1-h0)]);P.push([r1,h1],[r0,h1],[r1,h0]);return P}
const rot=([x,h],t)=>{const c=Math.cos(t*D),s=Math.sin(t*D),X=x-px,H=h-ph;return[px+X*c+H*s,ph-X*s+H*c]}
const dist=([x,h],[,r0,r1,h0,h1])=>{const f=(x0,x1)=>{const dx=Math.max(x0-x,x-x1),dh=Math.max(h0-h,h-h1);return dx<0&&dh<0?Math.max(dx,dh):Math.hypot(Math.max(dx,0),Math.max(dh,0))};return Math.min(f(r0,r1),f(-r1,-r0))}
const res={}
for(let t=0;t<=15.31;t+=.3)for(const b of still)for(const a of lean){for(const p of pts(...a.slice(1,5)))for(const m of [1,-1]){const d=dist(rot([m*p[0],p[1]],t),b),k=b[0];if(!res[k]||d<res[k].d)res[k]={d,a:a[0],t}}}
for(const[k,v]of Object.entries(res))console.log(k.padEnd(16),v.d.toFixed(2),'mm to',v.a,'at',v.t.toFixed(1),'deg')
const far=rot([-32.4,-20],15.3);console.log('far flange top rises to',far[1].toFixed(1),'lip bottom 1.5, room for folded ring',(1.5-far[1]).toFixed(1));console.log('depth below plate top',(15.5+23).toFixed(1))
// latch: on one side only, leaning toward it (+) and away (-). Notch out to r N in plate and skin, gap in the lip
for(const m of [1,-1]){let far=0,low=99,sh=99;for(let t=0;t<=15.31;t+=.3)for(const a of latch)for(const p of pts(...a.slice(1,5))){const q=rot([m*p[0],p[1]],t);if(q[1]>4.5&&q[1]<20)far=Math.max(far,Math.abs(q[0]));if(Math.abs(q[0])>30.7&&Math.abs(q[0])<35.7)low=Math.min(low,q[1]);sh=Math.min(sh,dist(q,still[3]))}console.log('latch, leaning',m>0?'toward':'away','reaches r',far.toFixed(1),'lowest inside the lip',low.toFixed(1),'air to shoulder',sh.toFixed(1))}
{const M=80,F=2500+812,pr=(n,v)=>console.log(n.padEnd(52),v.toFixed(0),'MPa, factor',(1000/v).toFixed(1))
 const b=(f,arm,wid,t)=>f*arm/(wid*t*t/6),w40=40*D*24.8,w37=37*D*27.8
 console.log('worst lug, one of three not carrying, plus straight pull:',F,'N')
 pr('lug, bending and shear',Math.hypot(b(F,1.5,w40,3.2),1.73*F/w40/3.2));pr('claw',Math.hypot(b(F,1.5,w37,2.8),1.73*F/w37/2.8))
 pr('torso wall 2.0 mm, takes the claw moment alone',b(F,1.5+1,w37,2)+F/w37/2);pr('same at 1.6 mm',b(F,1.5+.8,w37,1.6)+F/w37/1.6)
 const Ff=M/.0672+812;pr('flange 3 mm, over 60 deg',b(Ff,6,29,3));pr('tube 1.8 mm at the flange, alone',b(Ff,6,29,1.8));pr('tube 1.8 mm at the flange, moment shared with the flange ring by half',b(Ff,3,29,1.8))
 pr('shoulder 2.8 mm on the lip, over 60 deg',b(Ff,3.4,34,2.8));pr('same, latch gap there: two corners of 8 mm',b(Ff/2,3.4,8+5.6,2.8))
 const L=(52.5-15.6)/1000,R=M/L+812;console.log('bearing with slide ring: radial',R.toFixed(0),'N of about',(14*26*3.5**2).toFixed(0),'factor',(14*26*3.5**2/R).toFixed(1),'slide ring',(R/50/5).toFixed(1),'MPa');pr('long sleeve 1 mm, a fifth cut away for wires',M*1e3/(Math.PI*23.7**2*.8))}
console.log('bearing alone, ball N by hand',(4*80/(26*.056)/Math.sin(20*D)).toFixed(0),'of about',(5*14*3.5**2).toFixed(0))
const S=4,svg=(t,ox,robot)=>{const X=x=>ox+x*S,Y=h=>345-h*S,poly=(P,c)=>`<polygon points="${P.map(([x,h])=>X(x).toFixed(1)+','+Y(h).toFixed(1)).join(' ')}" fill="${c}" stroke="#222" stroke-width=".6"/>`;let o='';const box=(b,f,tt)=>{for(const m of [1,-1])o+=poly([[m*b[1],b[3]],[m*b[2],b[3]],[m*b[2],b[4]],[m*b[1],b[4]]].map(p=>tt?rot(p,tt):p),b[5])}
 if(robot)for(const b of still)box(b);else{box(['',0,60,-2,3,'#bbb']);box(['',36,60,3,20,'#eee'])}
 for(const b of lean){if(!robot&&(b[0]==='flange'))continue;const c=[...b];if(!robot&&b[0]==='slim tube')continue;box(c,0,t)}for(const b of latch)o+=poly([[b[1],b[3]],[b[2],b[3]],[b[2],b[4]],[b[1],b[4]]].map(p=>t?rot(p,t):p),b[5]);if(robot&&!t)box(crush);return o}
writeFileSync(process.argv[2]||'/tmp/flat_lock.svg',`<svg xmlns="http://www.w3.org/2000/svg" width="1320" height="640" font-family="sans-serif" font-size="17"><rect width="100%" height="100%" fill="white"/><clipPath id="a"><rect x="0" y="60" width="430" height="560"/></clipPath><clipPath id="b"><rect x="440" y="60" width="430" height="560"/></clipPath><clipPath id="c"><rect x="880" y="60" width="430" height="560"/></clipPath><g clip-path="url(#a)">${svg(0,215,false)}</g><g clip-path="url(#b)">${svg(0,655,true)}</g><g clip-path="url(#c)">${svg(15.3,1095,true)}</g><text x="20" y="30">Desk, disc 22 mm</text><text x="460" y="30">Robot, standing on the skin</text><text x="900" y="30">Robot, hard fall, 15.3 degrees</text><text x="20" y="52" font-size="13">Rough section, not a drawing to build from. Blue: head's half. Yellow: torso's half. Red: lip, crush ring. Green: plug. Orange: latch, at one spot only. Purple: slide ring.</text></svg>`)
