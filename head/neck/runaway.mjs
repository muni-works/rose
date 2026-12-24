// Nod motor runs away through the 39 degrees between the stops: what limit in the motor keeps the printed stop finger whole. By hand, nothing tested.
// The hit is a moving weight on a spring: F = drive + sqrt(drive^2 + 2 E k). Finger breaks at r 24 from the axis.
const r=.024,Z=31.5,at800=15.0,Fbreak=800*Z/at800,I=.68*(.045**2+.05**2) // heavy guess of the head, its centre 45 off the axis, about 50 across its own middle
const travel=39*Math.PI/180
console.log(`head about the nod axis ${I.toFixed(4)} kgm2 with the heavy guess. Finger breaks at about ${Fbreak.toFixed(0)} N warm; allowed here ${(Fbreak/2).toFixed(0)}, half of that`)
const rotor=+(process.argv[2]??I) // the motor's own rotor seen through its gear is not published here: taken as big as the head
for(const k of[500,1000,3000])for(const T of[5.5,1.6,.5]){const J=I+rotor,w=Math.sqrt(2*T*travel/J),E=T*travel,Fd=T/r;console.log(`k ${k} N/mm, ${T} Nm the whole way: ${w.toFixed(0)} rad/s, ${E.toFixed(2)} J, hit ${(Fd+Math.sqrt(Fd*Fd+2*E*k*1000)).toFixed(0)} N`)}
console.log('speed limited, torque limit T, hit at that speed (k 3000):')
for(const T of[.5,1.6,5.5])for(const deg of[20,90,180,360]){const w=deg*Math.PI/180,E=.5*(I+rotor)*w*w,Fd=T/r;console.log(`  ${T} Nm, ${deg} deg/s: ${(Fd+Math.sqrt(Fd*Fd+2*E*3e6)).toFixed(0)} N`)}
