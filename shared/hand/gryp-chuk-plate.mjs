// gryp-chuk-plate.mjs ORDER : gryp's chuk plate with many-sided outlines, same numbers as gen_chuk3.py --gryp at 8bb664e7. ORDER = cuts by letter.
const F=n=>String(+n.toFixed(5)),R=Math.PI/180;const poly=P=>'#['+P.map(p=>F(p[0])+' '+F(p[1])).join('  ')+']';
const ring=(x,y,r,n)=>[...Array(n).keys()].map(i=>{const t=(i+.5)*2*Math.PI/n,k=r/Math.sqrt(Math.cos(Math.PI/n));return[x+k*Math.cos(t),y+k*Math.sin(t)]});
const arc=(r,a,b,s=2)=>{const n=Math.round(Math.abs(b-a)/s);return[...Array(n+1).keys()].map(i=>{const t=(a+(b-a)*i/n)*R;return[r*Math.cos(t),r*Math.sin(t)]})};
const ex=(z0,z1,P,H)=>`[extrude 0 0 ${F(z1-z0)} [sketch 0 0 ${F(z0)} 1 0 0 0 1 0 #[[polygon ${poly(P)}${H?` #[${H.map(poly).join(' ')}]`:''}]]]]`;
const o=[';; gryp\'s chuk plate, seated (top at z -6). DRAWING, do not make before the exported file has been measured.',';; 7 thick and lugs 2.35 thick for the final arm half (claws 6.0 behind the face, 3.6 between face and claw, spring 0.75). Round outlines are many-sided so the export stays within 0.01 mm.'];
const L=(n,t)=>o.push(`[let ${n} ${t}]`),scr=[[13.406,11.249],[15.155,-8.75],[-13.406,11.249],[-13.406,-11.249]];
L('body',ex(-13,-6,ring(0,0,24,180)));L('spigot',ex(-6.5,-4.6,ring(0,0,8,90)));
L('pocket',ex(-6.8,-5,[...arc(23,32,364),...arc(19.3,4,32)],[ring(0,0,17,180)]));
const each=(n,f)=>scr.forEach((s,i)=>L(n+i,f(s)));
each('shaft',s=>ex(-14,-5,ring(...s,1.7,32)));each('bore',s=>ex(-6.9,-5,ring(...s,3.1,48)));each('sink',s=>`[translate ${s[0]} ${s[1]} -8.55 [cone 1.7 3.35 1.66]]`);
[[19.25,0],[0,19.25],[0,-19.25]].forEach((s,i)=>L('button'+i,ex(-14,-10.5,ring(...s,3.25,48))));
L('slot','[translate -22 4 -14 [cube 3 8 9]]');L('latch',ex(-8.5,-5,ring(20.203,7.353,2.55,60)));
L('ramp','[rotate 0 0 16 [translate 20.4 0 -7.2 [rotate -15.593 0 0 [translate 0 -8 0 [cube 2.2 8 3]]]]]');
[[-20,40],[120,160],[240,280]].forEach(([a,b],i)=>L('lug'+i,ex(-8.55,-6.2,[...arc(28.1,a,b),...arc(23.5,b,a)])));
const M={p:['pocket'],h:[0,1,2,3].map(i=>'shaft'+i),b:[0,1,2,3].map(i=>'bore'+i),c:[0,1,2,3].map(i=>'sink'+i),k:[0,1,2].map(i=>'button'+i),s:['slot'],l:['latch'],r:['ramp']};
const seq=(process.argv[2]||'hbkcpslr+').split('').map(k=>k==='+'?['spigot','lug0','lug1','lug2'].map(x=>`[union ${x}]`).join(' '):M[k].map(x=>`[difference ${x}]`).join('\n  '));
o.push(`[pipe body\n  ${seq.join('\n  ')}]`);console.log(o.join('\n'));
