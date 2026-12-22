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

// air straight through upright fins, 48 wide, 70 long, one way: gap g, fin t, height h
fn res2(h:f64,g:f64,t:f64,v:f64)->(f64,f64){let ar=48.*g/(g+t)*h;let l=70.0f64;let dh=2.*g*h/(g+h)*1e-3;let u=v/(ar*M);let re=RHO*u*dh/1.9e-5;let xs=(l*1e-3)/(dh*re*0.71);let nu=(4.5f64.powi(3)+(1.85*xs.powf(-1./3.)).powi(3)).powf(1./3.);let s=(48./(g+t)*2.*h*l+48.*g/(g+t)*l)*M;let k=nu*0.027/dh*s*0.92;let mc=RHO*CP*v;let xp=(l*1e-3)/(dh*re);let fr=((3.44/xp.sqrt()).powi(2)+(22.0f64).powi(2)).sqrt()/re;let dp=RHO/2.*u*u*(4.*fr*l*1e-3/dh+1.2);(1./(mc*(1.-(-k/mc).exp())),dp)}
fn main(){for (n,v,p,db) in [("2 x Noctua NF-A4x20",5.22f64,22.2f64,17.9f64),("Noctua NF-A6x15 (if it fitted)",6.5,23.8,19.8)]{for (h,g) in [(12.0f64,1.6f64),(12.,2.5),(16.,1.6),(16.,2.5),(20.,2.5)]{let t=0.6;for (w,k,rc,q,d) in [("dirty",1.5,0.05,1.0,4.0),("harsh",3.0,0.10,0.75,4.)]{let a=1300.0f64;
  let fl=|sp:f64|bis(0.,v*1e-3*sp,|x|{let u=x/(a*M);RHO/2.*(2.*(u/0.62).powi(2)+3.3*d*(x/(2000.*M)).powi(2)+k*u*u)+res2(h,g,t,x).1-0.85*p*sp*sp*(1.-x/(v*1e-3*sp)/0.92)})*q;
  let rm=|sp:f64,pl:f64|{let x=fl(sp);let rr=rc/(1.-rc);let dt=pl/(RHO*CP*x);let air=dt*(1.+rr);let m=dt*rr+20.*(res2(h,g,t,x).0+0.35);(75.-m).min(60.-air)};// fans sit in the hot air: Noctua's limit taken as 60
  let sp=|rt:f64,pl:f64|if rm(1.,pl)<rt{"no".to_string()}else{let s=bis(0.2,1.,|s|rm(s,pl)-rt);format!("{:.0}% {:.0}dB",s*100.,db+50.*s.log10())};
  println!("{n}, fins {h} gap {g} {w}: {:.1} l/s, fins {:.0} Pa | warmest room 36 W {:.0}, 47 W {:.0} | 36 W in 25/30/35 C {} / {} / {} | air out at 35 C, 36 W {:.0}",fl(1.)*1e3,res2(h,g,t,fl(1.)).1,rm(1.,36.2),rm(1.,47.4),sp(25.,36.2),sp(30.,36.2),sp(35.,36.2),35.+36.2/(RHO*CP*fl(1.)))}}}}