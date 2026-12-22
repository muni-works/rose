// Mini head, 41 W, 30 C room, fan stops at t=0: air at the board, module outside, cells. Lumped masses, guesses given as a kind and a harsh set.
// Heat: module 15 W into heatsink, 13 W other electronics on the boards, 1.5 W motor, cells 3.2 W. Start: airtable's steady values with 25% less air, 900 mm2 of foam.
fn main(){for (n,cm,cb,hb,hs,hw,vent) in [("kind",90.0f64,90.0f64,14.0f64,14.0f64,10.0f64,0.25f64),("middle",65.,65.,10.,10.,8.,0.12),("harsh",50.,45.,8.,8.,6.,0.04)]{
 // cm module+heatsink J/K, cb boards J/K, h W/m2K for boards, heatsink, wall; vent: flow left by itself, g/s
 let(ab,ahs,aw)=(0.020f64,0.022f64,0.045f64);let(mut ta,mut tm,mut tb,mut tw,mut tc)=(44.4f64,81.0f64,44.4+13./(3.0*hb*0.020),38.0f64,52.6f64);let dt=0.01;print!("{n}: ");
 for i in 0..=12000{let t=i as f64*dt;if [0,2000,4000,6000,12000].contains(&i){print!("{t:.0} s: air {ta:.0}, module outside {tm:.0}, boards {tb:.0}, cells {tc:.1} | ")}
  let qb=hb*ab*(tb-ta);let qh=hs*ahs*(tm-ta);let qw=hw*aw*(ta-tw);let qv=vent*1.007*(ta-30.);let qc=8.*0.02*(ta-tc);
  ta+=dt*(qb+qh-qw-qv-qc+1.5)/1.5;tm+=dt*(15.-qh)/cm;tb+=dt*(13.-qb)/cb;tw+=dt*(qw-1.5)/60.;tc+=dt*(3.2+qc)/140.;}
 println!()}}
