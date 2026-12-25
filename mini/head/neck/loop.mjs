// The cable where the neck turns: how hard it is bent and how long it may last. By hand, nothing tested; a rough life estimate, good to a factor of 3 or so at best.
const TURN=190,D=[['22 gauge, 19 x 0.160 (AS22759/32)',.16],['26 gauge, 19 x 0.102 (AS22759/32)',.102],['fine wire, 0.05 strands',.05]]
// universal slopes, copper (tensile 220, E 117,000, ductility 1): strain range = 3.5*s/E*N^-.12 + N^-.6
const strain=N=>3.5*220/117e3*N**-.12+N**-.6,life=e=>{let a=0,b=9;for(let i=0;i<60;i++){const m=(a+b)/2;strain(10**m)>e?a=m:b=m}return 10**a}
const show=n=>n>3e6?'over 3 million':(+n.toPrecision(1)).toLocaleString('en')
console.log(`A  one loop that rolls: fold moves ${TURN/2} degrees, ${(TURN/2*Math.PI/180*29).toFixed(0)} mm of wire goes through it on a full turn. One turn = one bend.`)
for(const R of[3.6,5.4])for(const[n,d]of D){const e=d/2*(1/R+1/25);console.log(`   fold radius ${R}, ${n}: strand stretches ${(e*100).toFixed(1)} %, about ${show(life(e))} turns`)}
// flat coil of n turns round the motor: length stays, so radius changes as it winds up. Four thick wires on top of each other (4.6 high, under the plug), the four thin ones beside them
const h=TURN/720,t=1.143+.864,foot=35.1 // half the travel in turns; outside radius 5 up
for(const[inner,wall]of[[24.4,1.6],[23.4,1.2]]){let best=[99];for(let n=1.2;n<5;n+=.1){const a=inner+t*(n+h)/2,b=a*(n+h)/(n-h),o=b+t*(n-h)/2+wall+.5;if(o<best[0])best=[o,n,a,b]}
 const[o,n,a,b]=best;console.log(`B  coil, inside ${inner}, wall ${wall}: ${n.toFixed(1)} turns, radius ${a.toFixed(1)} to ${b.toFixed(1)}; outside has to be ${o.toFixed(1)} at 5 up with 0.5 of air, is ${foot}: ${(o-foot).toFixed(1)} more; edge is 37.5`)
 const e=.08*(1/a-1/b);console.log(`   22 gauge strand stretches ${(e*100).toFixed(2)} %: ${show(life(e))} turns`)}
