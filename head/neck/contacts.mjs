// Which chuk pin touches which pad while a tool turns in, put in the right way or a third of a turn off? By angle and radius, pins 3 degrees wide. node contacts.mjs
// The tool turns by +45 into its lock (lug from the gap at 280..360 to the claw at 0). A pin of the arm half at angle a then sits at a+s in the tool's own frame, s = 45 at entry, 0 locked. An earlier version had a-s, the wrong way round.
// drawn: pads as gen_chuk3.py draws them, from a-arc to a+2. turned: from a-2 to a+arc, the way the turn needs them.
const pin={gnd:[90,18.5],seated:[90,21.5],mot48:[150,18.5],usb:[210,0],pc19:[270,0],gnd2:[330,18.5]}
const head={gnd:[90,18.5,47],seated:[90,21.5,4],motor:[150,18.5,30],usb:[210,0,30],pc19:[270,0,30],gnd2:[330,18.5,30]}
const arm={GND:[90,18.5,47],EN:[90,21.5,4],'48V':[150,18.5,30],MOT_A:[150,21.5,30],CAN:[210,0,30],MOT_B:[330,21.5,30]}
for(const way of['drawn','turned']){console.log(way);for(const[tn,tool]of[['head',head],['arm tool',arm]])for(const off of[0,120,240]){const hit={}
 for(let s=45;s>=0;s-=.5)for(const p in pin)for(const q in tool){const[a,r]=pin[p],[c,R,arc]=tool[q];if(r&&R&&r!==R)continue;const at=((a+s-off-c+900)%360)-180,[lo,hi]=way=='drawn'?[-arc,2]:[-2,arc];if(at>=lo-3.2&&at<=hi+3.2){const k=p+' on '+q;hit[k]??=[s,s];hit[k][1]=s}}
 console.log(' ',tn,'put in',off,'off:',Object.entries(hit).map(([k,v])=>`${k} (${v[0]} to ${v[1]} before lock)`).join(', ')||'nothing')}}
