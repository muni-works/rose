// DO NOT MAKE. node rail_openings.mjs
// left rail, weak-way bending from the arm's tilt M at z 271, post and rail as one beam from the deck (z 84) to the neck plate (z 320.5), free to tilt at both. One rail takes its arm alone. 6061-T6 276 MPa
const sec=(web,lip,t=3.2)=>{const r=web.map(([a,b])=>[b-a,0,t]).concat(lip?[[2*t,t,t+lip]]:[]);const A=r.reduce((s,[w,a,b])=>s+w*(b-a),0),c=r.reduce((s,[w,a,b])=>s+w*(b-a)*(a+b)/2,0)/A,I=r.reduce((s,[w,a,b])=>s+w*(b-a)**3/12+w*(b-a)*((a+b)/2-c)**2,0);return I/Math.max(c,t+lip-c)}
const full=[[-46,44]],open=[[-46,2.7],[36.7,44]]
for(const M of[105,50,10])for(const[n,w,l,z]of[['plain, at its top',full,0,206],['openings 34, no lip',open,0,190],['openings, lips 6',open,6,190],['openings, lips 10',open,10,190],['lower opening, lips 4',open,4,134]]){const m=M*1e3/(320.5-84)*(z-84);console.log(M+' N.m',n.padEnd(24),(m/sec(w,l)).toFixed(0)+' MPa, factor',(276/(m/sec(w,l))).toFixed(1))}
