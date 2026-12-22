// Mini: use the spine wall itself, as 2 mm aluminium, to cool the yaw motor. Middle guesses of yawheat.rs, slow motion without a break.
// Wall: |y| 25 (the battery legs start at 26), z 40 to 116, 10% lost to holes. The board side is guessed to be half as good, because the warm board faces it.
fn main(){let pi=std::f64::consts::PI;let h=9.0f64;let area=pi*0.057*0.051+pi*0.0285f64.powi(2);let w=0.050*0.076*0.9;let p=1.46;let link=0.023;let hc=pi*0.0216*0.065*(h+1.);
 // plate's own drop: heat enters along 50 mm of height, runs 25 mm to each side through 2 mm aluminium
 let eta={let m=(2.*h/(150.*0.002f64)).sqrt();let l=0.025;(m*l).tanh()/(m*l)};println!("wall {:.0} cm2 a side, fin efficiency {eta:.2}",w*1e4);
 for (n,ga,joint) in [("bare motor",0.0f64,0.0f64),("spine wall, motor side only",w*h*eta,1.0),("spine wall, both sides",w*1.5*h*eta,1.0),("two loose plates of 60 cm2 a side, as in the table",0.012*h*0.8,0.)]{let g=if ga>0.{1./(1./ga+joint)}else{0.};let up=p/(h*area+g);let c=up*link/(hc+link);println!("{n}: housing +{up:.0} K over the air, {:.0} C in a 25 C room, cell beside it +{c:.1} K",30.+up);
  for (l,a) in [(41,[34.5f64,31.0,26.6]),(36,[37.1,34.4,34.9]),(47,[31.1,26.6,25.9])]{print!("   {l} W: {:.0}/{:.0}",(a[0]-c).min(a[2]).floor(),(a[1]-c).min(a[2]).floor())}println!()}}
