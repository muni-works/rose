// Which fan and how much opening does the mini's head need, for any shape? Module at 20 W, 12 mm fins. Target: 47 W at the plug, 30 C room, dusty.
// Fan curves: straight line from the maker's largest pressure to largest flow, 85 % of the pressure, 92 % of the flow (as in heat20.rs). Dust: the foam's resistance times 4. Everything calculated.
const RHO:f64=1.13;const CP:f64=1007.;const M:f64=1e-6;
fn bis(mut lo:f64,mut hi:f64,f:impl Fn(f64)->f64)->f64{for _ in 0..80{let m=(lo+hi)/2.;if f(m)>0.{hi=m}else{lo=m}}(lo+hi)/2.}
struct Fan{n:&'static str,v:f64,p:f64,db:f64,r:f64}
struct Sink{h:f64,ar:f64,by:f64}// fin channels, open area of the fan beside the fins
fn sink(h:f64,r:f64,open:f64)->Sink{let d=20.0f64;Sink{h,ar:2.*57.*1.6/2.2*h,by:open*2.*r*r*((d/r).acos()-(d/r)*(1.-(d/r).powi(2)).sqrt())}}
fn res(f:&Sink,v:f64)->f64{let(h,l)=(f.h,40.0f64);let dh=2.*1.6*h/(1.6+h)*1e-3;let re=RHO*v/(f.ar*M)*dh/1.9e-5;let xs=(l/2.*1e-3)/(dh*re*0.71);let nu=(4.5f64.powi(3)+(1.85*xs.powf(-1./3.)).powi(3)).powf(1./3.);let s=(57./2.2*2.*h*l+57.*1.6/2.2*l)*M;let g=nu*0.027/dh*s*0.95;let mc=RHO*CP*v;1./(mc*(1.-(-g/mc).exp()))}
// a: inlet = outlet mm2, foam mm2, dirt: times the foam's clean resistance, k: loss of the turns
fn drop(f:&Sink,v:f64,a:f64,foam:f64,dirt:f64,k:f64)->f64{RHO/2.*(2.*(v/(0.62*a*M)).powi(2)+3.*(v/((f.ar+f.by)*M)).powi(2)+3.3*dirt*(v/(foam*M)).powi(2)+k*(v/(a*M)).powi(2))}
fn flow(fan:&Fan,sp:f64,f:&Sink,a:f64,foam:f64,dirt:f64,k:f64)->f64{bis(0.,fan.v*1e-3*sp,|v|drop(f,v,a,foam,dirt,k)-0.85*fan.p*sp*sp*(1.-v/(fan.v*1e-3*sp)/0.92))}
fn hot(f:&Sink,v:f64,rc:f64,plug:f64)->(f64,f64){let rr=rc/(1.-rc);let t=plug/(RHO*CP*v);(t*(1.+rr),t*(0.5+rr)+20.*(res(f,v*f.ar/(f.ar+f.by))+0.35))}// air at the fan and module outside, above the room
fn room(f:&Sink,v:f64,rc:f64,plug:f64)->f64{let(a,m)=hot(f,v,rc,plug);(55.-a).min(75.-m)}
fn cell(v:f64,plug:f64)->f64{let pi=std::f64::consts::PI;let am=pi*0.057*0.051+pi*0.0285f64.powi(2);let hc=pi*0.0216*0.065*10.;5.*(plug+3.2)/33.*1.43e-3/v+0.6*1.46/(9.*am)*0.023/(hc+0.023)}
// Noctua NF-A6x15 lying flat between nod motor and cells. In through the opening round the neck (about 2,000 mm2), out under the back edge (1,050).
// Speed and noise the fan needs for a given heat and room. Noise from the maker's figure at full speed (free air, 1 m), 50 log10 of the speed. A fan working against resistance, on a mount, in a shell is louder: not in it.
fn main(){let a=(2.0f64/(1./2000.0f64.powi(2)+1./1050.0f64.powi(2))).sqrt();let f=sink(12.,28.,0.25);
 for fan in [Fan{n:"50x10 Sunon",v:6.513,p:37.4,db:30.7,r:24.},Fan{n:"60x15 Noctua",v:6.5,p:23.8,db:19.8,r:28.}]{for (w,k,rc,q,d) in [("clean",3.0f64,0.05f64,1.0f64,1.0f64),("dirty",3.0,0.05,1.0,4.0),("harsh",4.5,0.10,0.75,4.)]{for p in [18.0f64,25.,30.,36.2,47.4]{let mut o=format!("{} {w} {p} W:",fan.n);for rt in [22.0f64,25.,30.]{let g=|s:f64|room(&f,flow(&fan,s,&f,a,2000.,d,k)*q,rc,p)-rt;if g(1.)<0.{o+=&format!(" | {rt} C: not enough")}else{let s=bis(0.15,1.,g);o+=&format!(" | {rt} C: {:.0} % {:.0} dB(A)",s*100.,(fan.db+50.*s.log10()).max(0.))}}println!("{o}")}}}
 // desk base 5.3 kg, foot r 79
 let hold=5.3*9.81*0.079;let nod=0.0031*5.77*30f64.to_radians()/0.0625+0.16;let i=0.95/12.*(0.126f64.powi(2)+0.12f64.powi(2))+0.95*0.008f64.powi(2);let turn=i*5.77*90f64.to_radians()/0.25;println!("tips at {hold:.1} Nm; fast nod gives {nod:.2} Nm at the axis; 90 deg turn in 0.5 s {turn:.2} Nm round the upright axis, foot at friction 0.4 holds {:.1} Nm",0.4*5.3*9.81*0.079*0.9)}
