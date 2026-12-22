// lip ring on rose's plate, hard fall, by hand. Screws at R, edge out to E, force under the lip at r 31.5
const F=80/.0672+812,D=Math.PI/180,R=47,E=52,rf=31.5,A=8.78
console.log('force under the lip',F.toFixed(0),'N, of it straight pull 812')
for(const t of [3,4])for(const deg of [60,45]){const w=35.7*deg*D,M=F*(R-rf);console.log(`edge ${t} mm, over ${deg} deg: ${(6*M/w/t/t).toFixed(0)} MPa, factor ${(1000/(6*M/w/t/t)).toFixed(1)}`)}
const T=F*(E-rf)/(E-R)
for(const n of [8,10,12]){const g=15.5,step=(360-2*g)/(n-1),k=60/step;console.log(`${n} screws M4, every ${step.toFixed(1)} deg: ${(T/Math.max(1,k)).toFixed(0)} N each if 60 deg carry, factor to 8.8 proof (580 MPa) ${(A*580/(T/k)).toFixed(1)}; thread in 6061, 8 mm deep: factor ${(Math.PI*4*8*.6*160/(T/k)).toFixed(1)}`)}
console.log('screw beside the gap: edge distance',(R*Math.sin(15.5*D)-8).toFixed(1),'mm; distance to hole edge r 40 (screw middle)',R-40,'to outer edge',E-R)
console.log('-- M5');for(const n of [10,12]){const g=17.5,st=(360-2*g)/(n-1),q=T*st/60;console.log(`${n} screws M5, every ${st.toFixed(1)} deg: ${q.toFixed(0)} N, 8.8 factor ${(14.2*580/q).toFixed(1)}, thread 8 mm in 6061 factor ${(Math.PI*5*8*.6*160/q).toFixed(1)}`)}
console.log('beside the gap',(R*Math.sin(17.5*D)-8).toFixed(1))
console.log('two switches 13x5 in the middle take',(2*13*5/(Math.PI*18.5**2)*100).toFixed(0),'% of the contact area')
