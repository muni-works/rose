// first-order steady head cooling: closed shell, metal spreader, ducted fan, both. Room 35 C. SI units, temperatures in C.
static mut RT:f64=35.0;const RHO:f64=1.13;const CP:f64=1007.;const SB:f64=5.67e-8;
fn hout(ts:f64,d:f64)->f64{let tf=(ts+unsafe{RT})/2.+273.15;let dt=(ts-unsafe{RT}).abs().max(0.05);let nu=1.7e-5*(tf/310.).powf(1.7);let k=0.0268*(tf/310.);let pr:f64=0.71;let ra=9.81/tf*dt*d.powi(3)/(nu*nu)*pr;let n=2.+0.589*ra.powf(0.25)/(1.+(0.469/pr).powf(9./16.)).powf(4./9.);let(a,b)=(ts+273.15,unsafe{RT}+273.15);n*k/d+0.9*SB*(a*a+b*b)*(a+b)}
fn bis(mut lo:f64,mut hi:f64,f:impl Fn(f64)->f64)->f64{for _ in 0..80{let m=(lo+hi)/2.;if f(m)>0.{hi=m}else{lo=m}}(lo+hi)/2.}
struct H{name:&'static str,a:f64,d:f64,wall:f64,sb:f64}// skin area incl. base, diameter, wall, area of board that radiates/convects
// heat through skin when inside air is ti; hin covers convection + radiation inside
fn skin(h:&H,ti:f64,hin:f64)->(f64,f64){let k=0.2;let ts=bis(unsafe{RT},ti.max(unsafe{RT}+0.001),|ts|hout(ts,h.d)*(ts-unsafe{RT})-(ti-ts)/(1./hin+h.wall/k));(h.a*hout(ts,h.d)*(ts-unsafe{RT}),ts)}
fn closed(h:&H,p:f64,hin:f64)->(f64,f64){let ti=bis(unsafe{RT},500.,|t|skin(h,t,hin).0-p);(ti,skin(h,ti,hin).1)}
struct F{name:&'static str,vmax:f64,pmax:f64}
// flow where fan curve (straight line, 85% of data sheet) meets vents + duct
fn flow(f:&F,ain:f64,aout:f64,duct:f64,kf:f64)->f64{bis(0.,f.vmax,|v|{let s=RHO/2.*((v/(0.62*ain)).powi(2)+(v/(0.62*aout)).powi(2)+3.0*(v/duct).powi(2)+kf*(v/ain).powi(2));s-0.85*f.pmax*(1.-v/f.vmax/0.92)})}
fn main(){let mu=1.9e-5;let ka=0.027;let h=4.0f64;let l=40.0f64;let area=2.*57.*1.6/2.2*h;let r=24.0f64;let d=l/2.;let over=2.*r*r*((d/r).acos()-(d/r)*(1.-(d/r).powi(2)).sqrt());let du=area+over;let share=area/du;
 let res=|v:f64|{let a=area*1e-6;let dh=2.*1.6*h/(1.6+h)*1e-3;let u=v/a;let re=RHO*u*dh/mu;let xs=(l/2.*1e-3)/(dh*re*0.71);let nu=(4.5f64.powi(3)+(1.85*xs.powf(-1./3.)).powi(3)).powf(1./3.);let s=(57./2.2*2.*h*l+57.*1.6/2.2*l)*1e-6;let g=nu*ka/dh*s*0.95;let mc=RHO*CP*v;1./(mc*(1.-(-g/mc).exp()))};
 let f=F{name:"",vmax:6.513e-3,pmax:37.4};let v0=flow(&f,1008e-6,1280e-6,du*1e-6,0.82);
 for (n,q,p) in [("15 W mode, everything on",33.0f64,15.0f64),("10 W mode, realistic 25+3",28.,10.),("10 W mode, worst 36+3",39.,10.)]{for k in [1.0f64,0.75]{let v=v0*k;let t=(q-3.2)/(RHO*CP*v);let rr=0.05/0.95;let air=55.-t*(1.+rr);let md=75.-t*(0.5+rr)-p*(res(v*share)+0.35);
  let i2=((q+8.)/41.).powi(2);let cell=|r:f64|48.-(5.*q/33./k+0.2286*r*i2);println!("{n}, air x{k}: battery load {:.0} W, air limit {:.1} C room, module limit {:.1}, P28A cells new {:.1}, aged {:.1} -> new {:.1}, aged {:.1}",q+8.,air,md,cell(30.),cell(45.),air.min(md).min(cell(30.)),air.min(md).min(cell(45.)))}}}
