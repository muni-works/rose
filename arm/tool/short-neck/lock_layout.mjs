// Do contacts, springs, latch and switches of the flat lock fit side by side? By hand, angles in degrees, the head's half opens by turning +45. node lock_layout.mjs
const R=180/Math.PI,TURN=45,tip=1.5,pad=3,gap=1,ok=(n,b,t='')=>console.log((b?'ok   ':'NO   ')+n,t)
// contacts: rings of pins on the head, pads on the torso. Power doubled, 14 deg apart, the same net may touch its own second pad
const rings=[{r:16,pins:[['48 V head',0,1],['ground head',71,1],['48 V motors',142,1],['ground motors',213,1]]},{r:11.5,pins:[['CAN H',0],['CAN L',62],['SEAT1',124],['SEAT2',186]]},{r:7,pins:[['net +',0],['net -',72],['net ground',144]]}]
const open=6,hold=26 // switch B opens at 3 deg, at 6 with tolerances. Power pads run on for 26
for(const{r,pins}of rings){const d=mm=>mm/r*R,pads=[],P=[]
 for(const[n,a,two]of pins)for(const o of two?[0,14]:[0]){P.push([n,a+o]);pads.push([n,a+o-d(pad/2),a+o+(two?Math.max(d(pad/2),hold+d(tip/2)):d(pad/2))])}
 let worst=1e9,who='';for(const[n,a]of P)for(const[m,x,y]of pads)if(m!==n)for(const s of [0,360]){const lo=a-d(tip/2),hi=a+TURN+d(tip/2);const f=Math.max(x+s-hi,lo-(y+s));if(f<worst){worst=f;who=`${n} / ${m}`}}
 const end=Math.max(...P.map(p=>p[1]))+TURN+d(tip/2)
 ok(`ring r ${r}: no pin passes over another net's pad`,worst*r/R>=gap-.05,`least distance ${(worst*r/R).toFixed(1)} mm (${who}), unswept ${(360-end-d(pad/2)).toFixed(0)} deg from ${end.toFixed(0)}`)
 if(r===16){const need=(12/r)*R+2*d(gap);ok('latch tongue, 12 wide, reaches in where no pin sweeps',360-end-d(pad/2)>=need,`needs ${need.toFixed(0)} deg`)}}
for(const a of [3,open])console.log(`B opens at ${a} deg: ${((hold-a)/R/15*1e3).toFixed(1)} ms at 15 rad/s, ${((hold-a)/R/8*1e3).toFixed(0)} at 8`)
ok('first pin is off its long pad once open',(TURN-14-hold-tip/2/16*R)/R*16>.5,((TURN-14-hold-tip/2/16*R)/R*16).toFixed(1)+' mm')
// switch B, 13 x 5, on the head, lies across at r 6.5 to 11.5, middle at 290 deg. Its post on the torso, 2 wide, just ahead of it. Switch A from r 13.5
{const mid=290,ri=6.5,ra=11.5,half=6.5,rect=(x,y)=>{const a=-mid/R,X=x*Math.cos(a)-y*Math.sin(a),Y=x*Math.sin(a)+y*Math.cos(a);return Math.hypot(Math.max(ri-X,X-ra,0),Math.max(Math.abs(Y)-half,0))}
 let m=99,who='';for(const{r,pins}of rings)for(const[n,a,two]of pins)for(const o of two?[0,14]:[0]){const d=rect(r*Math.cos((a+o)/R),r*Math.sin((a+o)/R))-tip/2;if(d<m){m=d;who=n}}
 ok('switch B clear of all pins',m>.5,`${m.toFixed(1)} mm to ${who}`);ok('switch B clear of switch A',13.5-Math.hypot(ra,half)>.2,(13.5-Math.hypot(ra,half)).toFixed(1)+' mm')
 const px=8.5,py=half+1.4,pr=Math.hypot(px,py),pa=mid-Math.atan2(py,px)*R;let c=99;for(const{r,pins}of rings)for(const[n,a,two]of pins)for(const o of two?[0,14]:[0])for(let t=0;t<=TURN;t+=.5)c=Math.min(c,Math.hypot(r*Math.cos((a+o+t)/R)-pr*Math.cos(pa/R),r*Math.sin((a+o+t)/R)-pr*Math.sin(pa/R))-tip/2-1)
 ok('its post is never met by a pin',c>.5,`at ${pa.toFixed(0)} deg, ${c.toFixed(1)} mm. 3 deg are only ${(3/R*pr).toFixed(2)} mm there`)}
// gap between the lugs, r 24.8 to 27.8. Lug 40 wide, claw 37, three each
const lugSweep=[-20,65],nextClaw=120-18.5,free=[lugSweep[1]+1,nextClaw-1],L=(free[1]-free[0])/R*26.3
console.log(`spring sector ${free[0]} to ${free[1].toFixed(1)}, ${L.toFixed(1)} mm long`)
ok('tongue beside the locked lug, down while turning',21+12/26.3*R+1<=free[0],`ends at ${(21+12/26.3*R).toFixed(0)} deg`)
const E=2e5,w=3.2,l=L-1,smax=1400;for(const t of [.5,.6,.7]){const d=smax*l*l/(6*E*t),F=4*E*w*t**3*d/l**3;console.log(`flat spring ${t} mm: notch ${d.toFixed(2)} mm, ${F.toFixed(0)} N, three ${(3*F*24.8/1e3).toFixed(1)} Nm, two ${(2*F*24.8/1e3).toFixed(1)}, notch worn by 0.1 mm ${(3*F*(d-.1)/d*24.8/1e3).toFixed(1)}`)}
