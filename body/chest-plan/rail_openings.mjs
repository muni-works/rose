// Left side rail of the narrow chest, by hand. DO NOT MAKE. node rail_openings.mjs
// Web x -46..44, z 84..206, 6061-T6 276 MPa. Rib = both upright edges stand out, 5.4 wide like the tabs above them. Opening 34 mm, middle x 19.7
// Loads per rail: arm tilt M at z 271 (beam from deck z 84 to neck plate z 320.5, free to tilt at both), sideways push S at the neck plate (stiff frame: half the height as lever, at the deck), fore-aft push X at the neck plate (stands alone on the deck)
const props=(strips,ribs,t,rib,w=5.4)=>{const r=[...strips.map(([a,b])=>[a,b,0,t]),...(rib?ribs.map(a=>[a,a+w,t,t+rib]):[])];const A=r.map(([a,b,c,d])=>(b-a)*(d-c)),s=A.reduce((x,y)=>x+y,0),cx=r.reduce((x,[a,b],i)=>x+A[i]*(a+b)/2,0)/s,cy=r.reduce((x,[, ,c,d],i)=>x+A[i]*(c+d)/2,0)/s
 let Iw=0,Is=0;r.forEach(([a,b,c,d],i)=>{Iw+=(b-a)*(d-c)**3/12+A[i]*((c+d)/2-cy)**2;Is+=(d-c)*(b-a)**3/12+A[i]*((a+b)/2-cx)**2});return{weak:Iw/Math.max(cy,t+rib-cy),strong:Is/Math.max(44-cx,cx+46),g:s*122*2.7e-3}}
const full=[[-46,44]],open=[[-46,2.7],[36.7,44]],ribs=[-46,38.6],H=236.5
const cases={'in the support: arms 10 N.m, strap 1,190 N at 22 / 36 degrees':[10,223,350],'arms 50 N.m, same push':[50,223,350],'worst fall outside: arm 105 N.m, 900 N in all':[105,450,450]}
const types=[['today 3.2',3.2,0],['4.5 thick',4.5,0],['5 thick',5,0],['3.2, ribs 6',3.2,6],['3.2, ribs 10',3.2,10],['4, ribs 8',4,8]]
for(const[c,[M,S,X]]of Object.entries(cases)){console.log('\n'+c);for(const[n,t,rib]of types){const at=(z,sec)=>{const p=props(sec,ribs,t,rib);const m=M*1e3/H*(z-84),s=S*Math.abs(z-84-H/2),x=X*(320.5-z);return{arm:m/p.weak,side:s/p.weak,fore:x/p.strong}}
 const out=[];for(const[k,z,sec,r]of[['deck',84,full],['low opening',118,open],['high opening',173,open],['top',206,full]]){const q=at(z,sec);const withPanel=q.arm+q.fore,all=withPanel+q.side;out.push(`${k} ${(276/withPanel).toFixed(1)} (${(276/all).toFixed(1)})`)}
 console.log('  '+n.padEnd(14),out.join('  '),' ',props(full,ribs,t,rib).g.toFixed(0)+' g')}}
console.log('\nfirst number: front plate reaches both rails and takes the sideways push. In brackets: the rails take it alone')
