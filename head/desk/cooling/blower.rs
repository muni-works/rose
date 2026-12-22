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
fn main(){for (n,v,p,db,ain,aout,h) in [("axial 60 x 15 Sunon, slots behind it",12.46f64,44.8f64,34.2f64,1050.0f64,1539.0f64,12.0f64),("blower 60 x 15 Orion ODB6015-12HHB",3.26,199.,46.2,1300.,1000.,12.),("blower 60 x 15 Orion, 8 mm fins",3.26,199.,46.2,1300.,1000.,8.),("blower 50 x 15 Sunon MF50151",2.55,241.,42.2,1300.,1000.,12.),("two blowers 50 x 15 Sunon",5.10,241.,45.2,1300.,1000.,12.)]{let fan=Fan{n,v,p,db,r:28.};let f=sink(h,28.,0.25);let a=(2./(1./ain/ain+1./aout/aout)).sqrt();
 for (w,k,rc,q,d) in [("dirty",1.5,0.05,1.0,4.0),("harsh",3.0,0.10,0.75,4.)]{let mut o=format!("{n} {w}, {a:.0} mm2:");for pl in [36.2f64,47.4]{let v=flow(&fan,1.,&f,a,2000.,d,k)*q;let r=|sp:f64|room(&f,flow(&fan,sp,&f,a,2000.,d,k)*q,rc,pl);let sp=|rt:f64|if r(1.)<rt{"no".into()}else{let q=bis(0.1,1.,|s|r(s)-rt);format!("{:.0}% {:.0}dB",q*100.,db+50.*q.log10())};o+=&format!(" [{pl} W {:.1} l/s at {:.0} Pa, warmest room {:.0}, cells at 35 C {:.0}; 25/30/35 C {} / {} / {}]",v*1e3,dropx(&f,v/q,a,d,k),r(1.),35.+cell(v,pl),sp(25.),sp(30.),sp(35.))}println!("{o}")}}}
fn dropx(f:&Sink,v:f64,a:f64,d:f64,k:f64)->f64{drop(f,v,a,2000.,d,k)}