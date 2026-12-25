// Lifting by the shell, by hand formulas. PA12 45 MPa. Robot 28 kg (mini/SUPPORT.md), head and neck 1.2 kg. Worst split: all of it on one half, two sides share
const g=9.81
for(const[n,kg]of[['head and neck',1.2],['whole robot',28]]){const F=kg*g,s=F/2
 // upward: shell -> lug -> thread post of the frame, all pressed together. Front half's lug bends over 5.1 from its web, 7.2 wide, 5 high
 const lug=s*5.1/(7.2*25/6)
 // post held by bar (to the arm's block) and strut (up to the frame): strut rises 12.5 over 22 on the left, 8 over 16 on the right
 const st=Math.max(Math.hypot(22,12.5)/12.5,Math.hypot(16,8)/8)*s/(Math.PI*3.6**2)
 // downward: the screw pulls on its thread in the frame, the head presses on a ring 3.4..5.5
 const seat=s/(Math.PI/4*(5.5**2-3.4**2))
 console.log(`${n}: ${F.toFixed(0)} N, per screw ${s.toFixed(0)} N, lug ${lug.toFixed(1)} MPa (reserve ${(45/lug).toFixed(1)}), strut ${st.toFixed(1)} MPa (${(45/st).toFixed(1)}), under the screw's head ${seat.toFixed(1)} MPa`)}
// catch: 11 wide, 1.9 thick, nose 9.1 from the web, has to give 0.5
const I=11*1.9**3/12,k=3*1700*I/9.1**3;console.log(`catch: ${(k*.5).toFixed(0)} N to bend it, strain ${(1.5*1.9*.5/9.1**2*100).toFixed(1)} %`)
