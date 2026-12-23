// Which chuk pin touches which pad while a tool turns in by 45 degrees, put in the right way or a third of a turn off? By angle and radius, pins 3 degrees wide. node contacts.mjs
const pin={gnd:[90,18.5],seated:[90,21.5],mot48:[150,18.5],usb:[210,0],pc19:[270,0],gnd2:[330,18.5]}
const head={gnd:[90,18.5,47],seated:[90,21.5,4],motor:[150,18.5,30],usb:[210,0,30],pc19:[270,0,30],gnd2:[330,18.5,30]}
const arm={GND:[90,18.5,47],EN:[90,21.5,4],'48V':[150,18.5,30],MOT_A:[150,21.5,30],CAN:[210,0,30],MOT_B:[330,21.5,30]}
for(const[tn,tool]of[['head',head],['arm tool',arm]])for(const off of[0,120,240]){const hit=new Set
 for(let s=45;s>=0;s-=.5)for(const p in pin)for(const q in tool){const[a,r]=pin[p],[c,R,arc]=tool[q];if(r&&R&&r!==R)continue;const at=((a-s-off-c+540+360)%360)-180;if(at>=-arc-3.2&&at<=2+3.2)hit.add(p+' on '+q)}
 console.log(tn,'put in',off,'off:',[...hit].join(', ')||'nothing')}
