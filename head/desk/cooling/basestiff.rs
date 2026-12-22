// Mini one-piece base, 3 mm plate, hand push of 50 N. Beam estimates. Held at the front screws (x 28.7) and the rear spine screws (x -42.4).
// Rear part: 60 mm wide, sticks out 18 mm behind the rear screws, air holes 3.5 mm at 4.6 mm spacing. Side strips: 12 mm wide beside the neck hole, 71 mm long.
// Printed PC 2.2 GPa, ASA 1.9 GPa at room temperature, 15% less at 60 C (guess). Stiffness of a holed plate at 48% solid across the holes: factor 0.35 (guess).
fn tee(w:f64,t:f64,rw:f64,rh:f64)->(f64,f64){let(a,b)=(w*t,rw*rh);let c=(a*t/2.+b*(t+rh/2.))/(a+b);let i=w*t.powi(3)/12.+a*(c-t/2.).powi(2)+rw*rh.powi(3)/12.+b*(t+rh/2.-c).powi(2);(i,c.max(t+rh-c))}
fn main(){let p=50.0f64;for (m,e) in [("PC",2200.0f64),("ASA",1900.)]{for (tn,k) in [("25 C",1.0f64),("60 C",0.85)]{let e=e*k;
 let(i,c)=tee(60.,3.,0.,0.);let ie=i*0.35;println!("{m} {tn}: rear edge, holes, no ribs: {:.2} mm, {:.0} MPa",p*18f64.powi(3)/(3.*e*ie),p*18.*c/(i*0.24));
 let(i2,c2)=tee(60.*0.35,3.,9.,4.);println!("{m} {tn}: rear edge, holes, three ribs 3 x 4: {:.2} mm, {:.0} MPa",p*18f64.powi(3)/(3.*e*i2),p*18.*c2/i2);
 for (n,r) in [("side strips, no ribs",0.0f64),("side strips, one rib 3 x 4 each",4.)]{let(i,c)=tee(12.,3.,if r>0.{3.}else{0.},r);println!("{m} {tn}: {n}: {:.2} mm, {:.0} MPa",p*71f64.powi(3)/(48.*e*2.*i),p*71./4.*c/(2.*i))}}}}
