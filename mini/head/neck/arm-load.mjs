// 100 N forward on the crown, neck on its nod stop: what reaches the head frame's lower bars. By hand as round bars, nothing tested.
// The shell hangs on four points: threaded posts in front (x 12.5) and pegs at the back (x -56.9), left and right. Head frame of reference, nod axis z 50, crown z 157.
const M=100*(157-50)/1000,span=12.5+56.9,F=M*1000/span/2,W=r=>Math.PI*r**3/4,LIM=45 // PA12, MPa
console.log(`tilting ${M.toFixed(1)} Nm, ${F.toFixed(0)} N up or down at each of the four points if left and right share it evenly`)
for(const[n,r,L]of[['rear peg, 2.4 radius, 14 out',2.4,13.9],['rear bar at the joint, 3.0 radius, 44 out',3.01,43.9],['front bar at the joint, 3.8 radius, 25 out',3.8,25.5]]){const s=F*L/W(r);console.log(`   ${n}: ${s.toFixed(0)} MPa, holds about ${(100*LIM/s).toFixed(0)} N on the crown`)}
// the same as an aluminium bar 4 thick and h high, part of the neck's arm; all of it on the left arm, which has the stop
for(const h of[8,9,10]){const s=2*F*43.9/(4*h*h/6);console.log(`   aluminium bar 4 x ${h}, whole load on one side: ${s.toFixed(0)} MPa, reserve ${(276/s).toFixed(1)}`)}
