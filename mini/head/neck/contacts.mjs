// Which contact meets which, right part and wrong part, during the whole 45 degree turn. By geometry from the contact map in shared/hand/README.md, nothing tested.
// Taken: the new plan. Nothing at 210, that is where an arm and its tool have their CAN pair.
// A pin at angle A slides over the ring from A+45 to A. A pad runs from its angle -2 to its angle + arc. Inside r 18.5, outside r 21.5.
const pad=(a,r,n,arc=30)=>({a,r,n,arc}),TIP=2.2 // half the pin's tip, in degrees
const arm=[[90,'in','ground'],[150,'in','48 V'],[210,'in','CAN high'],[210,'out','CAN low']]
const old=[pad(90,'in','ground',47),pad(90,'out','seated',4),pad(150,'in',"motors' plus"),pad(150,'out','ground'),pad(210,'in','USB'),pad(210,'out','USB'),pad(270,'in',"computer's plus"),pad(270,'out',"computer's plus"),pad(330,'in','ground')]
const neu=[pad(90,'in','ground',47),pad(90,'out','ground'),pad(150,'in',"motors' plus"),pad(150,'out','ground'),pad(270,'in',"computer's plus"),pad(270,'out',"computer's plus"),pad(330,'in','USB'),pad(330,'out','USB')]
const tool=[pad(90,'in','ground',47),pad(90,'out','enable, tied to ground',4),pad(150,'in','48 V'),pad(210,'in','CAN high'),pad(210,'out','CAN low')] // other places have no wire
const meet=(name,pins,ring)=>{const M=new Map;for(const[a,r,n]of pins)for(let left=45;left>=0;left-=.5)for(const p of ring){if(p.r!==r)continue;const d=(((a+left-p.a+180)%360)+360)%360-180;if(d>=-2-TIP&&d<=p.arc+TIP){const k=`${a} ${r}: ${n}  ->  ${p.n}`;const m=M.get(k)??[left,left];m[1]=left;M.set(k,m)}}console.log('\n'+name);for(const[k,m]of M)console.log('  '+k.padEnd(58),`from ${m[0]} before the lock to ${m[1]}`)}
const pins=R=>R.map(p=>[p.a,p.r,p.n])
for(const[n,H]of[['PLAN SO FAR',old],['NEW PLAN',neu]]){console.log('\n=== '+n);meet('head on the neck',pins(H),H);meet('head on an arm',arm,H);meet('arm tool on the neck',pins(H),tool)}
// the desk base has the same chuk: 18.5 V on both plus lines, USB without a wire
const base=[[90,'in','ground'],[90,'out','ground'],[150,'in','18.5 V'],[150,'out','ground'],[270,'in','18.5 V'],[270,'out','18.5 V']]
console.log('\n=== DESK BASE');meet('robot head on the desk base',base,neu);meet('arm tool on the desk base',base,tool)
