// Room limits for the mini's head with the module at 20 or 25 W, for any head shape: only fan, fins and openings count.
// Same model as concepts/battery.rs (8 mm fins). New: nogn's plug power is electronics only, so all of it becomes heat in the head; turn motor and cells come on top but not through the fins.
// usage: heat20
const RHO:f64=1.13;const CP:f64=1007.;
fn bis(mut lo:f64,mut hi:f64,f:impl Fn(f64)->f64)->f64{for _ in 0..80{let m=(lo+hi)/2.;if f(m)>0.{hi=m}else{lo=m}}(lo+hi)/2.}
struct Fin{h:f64,ar:f64,du:f64}
fn fin(h:f64)->Fin{let ar=2.*57.*1.6/2.2*h;let(r,d)=(24.0f64,20.0f64);let over=2.*r*r*((d/r).acos()-(d/r)*(1.-(d/r).powi(2)).sqrt());Fin{h,ar,du:ar+over}}
// degrees per watt from the fins to the air
fn res(f:&Fin,v:f64)->f64{let(h,l)=(f.h,40.0f64);let a=f.ar*1e-6;let dh=2.*1.6*h/(1.6+h)*1e-3;let u=v/a;let re=RHO*u*dh/1.9e-5;let xs=(l/2.*1e-3)/(dh*re*0.71);let nu=(4.5f64.powi(3)+(1.85*xs.powf(-1./3.)).powi(3)).powf(1./3.);let s=(57./2.2*2.*h*l+57.*1.6/2.2*l)*1e-6;let g=nu*0.027/dh*s*0.95;let mc=RHO*CP*v;1./(mc*(1.-(-g/mc).exp()))}
// m3/s; sp fan speed, ai/ao inlet and outlet mm2, k/ak loss and area of the turns
fn flow(f:&Fin,sp:f64,ai:f64,ao:f64,k:f64,ak:f64)->f64{let m=1e-6;bis(0.,6.513e-3*sp,|v|{let q=RHO/2.*((v/(0.62*ai*m)).powi(2)+(v/(0.62*ao*m)).powi(2)+3.*(v/(f.du*m)).powi(2)+6.*(v/(900.0f64.min(ai)*m)).powi(2)*0.55+k*(v/(ak*m)).powi(2));q-0.85*37.4*sp*sp*(1.-v/(6.513e-3*sp)/0.92)})}
// warmest room: (air at the fan 55, module outside 75, cell 48 while the body feeds)
fn room(f:&Fin,v:f64,rc:f64,plug:f64,orin:f64)->[f64;3]{let pi=std::f64::consts::PI;let am=pi*0.057*0.051+pi*0.0285f64.powi(2);let hc=pi*0.0216*0.065*10.;let motor=1.46/(9.*am)*0.023/(hc+0.023);let rr=rc/(1.-rc);let t=plug/(RHO*CP*v);let q=plug+3.2;[55.-t*(1.+rr),75.-t*(0.5+rr)-orin*(res(f,v*f.ar/f.du)+0.35),48.-5.*q/33.*1.43e-3/v-motor*0.6]}
fn main(){let paths=[("good path",850.0f64,700.0f64,1.5f64,700.0f64,0.05f64),("worse path",650.,500.,3.0,500.,0.10)];
 let cases=[("OLD sum, 33 W heat, module 15",29.8f64,15.0f64),("20 W module, realistic, 36.2 W",36.2,20.),("20 W module, worst, 47.4 W",47.4,20.),("25 W module, realistic, 42.0 W",42.,25.),("25 W module, worst, 53.2 W",53.2,25.)];
 for h in [8.0f64,12.]{let f=fin(h);for (n,ai,ao,k,ak,rc) in paths{let v0=flow(&f,1.,ai,ao,k,ak);println!("fins {h} mm, {n}: {:.2} l/s clean, {:.2} with a quarter less for dust",v0*1e3,v0*750.);for (c,p,o) in cases{let a=room(&f,v0,rc,p,o);let b=room(&f,v0*0.75,rc,p,o);let lo=|x:[f64;3]|x[0].min(x[1]).min(x[2]);println!("   {c}: clean {:.1} | dusty {:.1}  (air {:.1}, module outside {:.1}, cells {:.1})",lo(a),lo(b),b[0],b[1],b[2])}}}
 // how much air is needed for a room, module 75 / air 55 / cells 48, 5 % drawn back in
 let f=fin(8.);for rt in [25.0f64,30.,35.]{let mut o=format!("air needed, clean, 8 mm fins, for a {rt} C room:");for (c,p,w) in &cases[1..]{let v=bis(1e-4,2e-2,|v|{let r=room(&f,v,0.05,*p,*w);r[0].min(r[1]).min(r[2])-rt});o+=&format!(" | {}: {:.2} l/s",c.split(',').take(2).collect::<Vec<_>>().join(","),v*1e3)}println!("{o}")}
 // most watts at the plug for a room, dusty
 for (n,ai,ao,k,ak,rc) in paths{let v=flow(&f,1.,ai,ao,k,ak)*0.75;for rt in [25.0f64,30.,35.]{let mut o=format!("{n}, dusty, {rt} C room, most at the plug:");for w in [10.0f64,15.,20.,25.]{let p=bis(1.,99.,|p|{let r=room(&f,v,rc,p,w);rt-r[0].min(r[1]).min(r[2])});o+=&format!(" module {w:.0} W: {}",if p<w+9.{format!("doesn't work ({p:.0})")}else{format!("{p:.0} W")});}println!("{o}")}}
 for h in [8.0f64,12.,16.]{let f=fin(h);for rt in [25.0f64,30.,35.]{let mut o=format!("air needed WITH a quarter lost to dust, {h} mm fins, {rt} C room:");for (c,p,w) in &cases[1..]{let v=bis(1e-4,3e-2,|v|{let r=room(&f,v*0.75,0.05,*p,*w);r[0].min(r[1]).min(r[2])-rt});o+=&format!(" | {}: {:.1}",c.split(',').take(2).collect::<Vec<_>>().join(","),v*1e3)}println!("{o}")}}
 // camera depth: board 26 x 26 at y 22, everything behind it must clear motor with cage (r 27 round x 4, up to z 88) and second board (x up to 21, y up to 22.5, z 94.5 up), 1 mm gap; cover and wall 3 mm in front
 for ez in [88.0f64,92.,95.,98.,102.,106.]{let mut o=format!("eye z {ez}:");for (b,d) in [(11.0f64,10.0f64),(26.,20.),(26.,25.)]{let(y,lo,hi)=((22.0f64-b/2.).max(0.),ez-b/2.,ez+b/2.);let mut back=-20.0f64;if lo<89.{back=back.max(5.+(27.0f64*27.-y*y).max(0.).sqrt())}if hi>93.5&&y<23.5{back=back.max(22.)}o+=&format!(" | {b} wide, {d} deep: front of the face at x {:.0}",back+d+3.)}println!("{o}")}
 let v=flow(&f,1.,850.,700.,1.5,700.)*0.75;let r=res(&f,v*f.ar/f.du)+0.35;println!("module: {:.2} C per watt from its outside to the air, so 30 W instead of 20 lasts until +{:.0} C, instead of 25 +{:.0} C",r,10.*r,5.*r);}
