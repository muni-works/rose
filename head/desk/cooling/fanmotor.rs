// Mini head, 41 W, fan stops at t=0, hardware cut at 53 s (latest): mixed air in the head and the EL05 turn motor's case, also after the cut. Rough, extends fanstop.rs. Usage: fanmotor [share of the bare heat loss that is left with a cage, default 1].
// Heat until the cut: module 15 W, other electronics 18 W less cells and motor (13 W on the boards), cells 3.2 W, motor 1.5 W; after it only the motor's 0.9 W standby (its supply comes from the body, not from the head).
// The motor sees the fully mixed air here. It sits low, by the intake, where the air should be cooler. Motor 120 J/K (gryp's estimate), bare case 0.0080 m2.
fn main(){for room in [30.0f64,35.]{println!("room {room} C");for (n,cm,cb,hb,hs,hw,vent,near,hm) in [("kind",90.0f64,90.0f64,14.0f64,14.0f64,10.0f64,0.25f64,4.0f64,14.0f64),("middle",65.,65.,10.,10.,8.,0.12,5.,9.),("harsh",50.,45.,8.,8.,6.,0.04,8.,7.)]{
 let(ab,ahs,aw,am)=(0.020f64,0.022f64,0.045f64,0.0080f64*std::env::args().nth(1).map_or(1.,|s|s.parse::<f64>().unwrap()));let d=room-30.;let(mut ta,mut tm,mut tb,mut tw,mut tc)=(44.4+d,81.0+d,44.4+d+13./(3.0*hb*0.020),38.0+d,52.6+d);let mut mc=room+near+1.5/(hm*am);let(m0,mut at,mut am_,mut over,mut mp)=(mc,0.0f64,0.0f64,0.0f64,0.0f64);let dt=0.01;
 for i in 0..=360000{let t=i as f64*dt;let on=if t<53.{1.}else{0.};if i==5300{at=ta}
  let qb=hb*ab*(tb-ta);let qh=hs*ahs*(tm-ta);let qw=hw*aw*(ta-tw);let qv=vent*1.007*(ta-room);let qc=8.*0.02*(ta-tc);let qm=hm*am*(mc-ta);
  ta+=dt*(qb+qh-qw-qv-qc+qm)/1.5;tm+=dt*(15.*on-qh)/cm;tb+=dt*(13.*on-qb)/cb;tw+=dt*(qw-8.*0.05*(tw-room))/60.;tc+=dt*(3.2*on+qc)/140.;mc+=dt*(if on>0.{1.5}else{0.9}-qm)/120.;
  am_=am_.max(ta);if ta>50.{over+=dt}mp=mp.max(mc)}
 println!("  {n}: air at the cut {at:.0}, highest {am_:.0}, over 50 C for {:.0} min; motor case {m0:.0} before, {mp:.0} at most",over/60.)}}}
