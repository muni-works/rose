// first-order steady head cooling: closed shell, metal spreader, ducted fan, both. Room 35 C. SI units, temperatures in C.
const TA:f64=35.0;const RHO:f64=1.13;const CP:f64=1007.;const SB:f64=5.67e-8;
fn hout(ts:f64,d:f64)->f64{let tf=(ts+TA)/2.+273.15;let dt=(ts-TA).abs().max(0.05);let nu=1.7e-5*(tf/310.).powf(1.7);let k=0.0268*(tf/310.);let pr:f64=0.71;let ra=9.81/tf*dt*d.powi(3)/(nu*nu)*pr;let n=2.+0.589*ra.powf(0.25)/(1.+(0.469/pr).powf(9./16.)).powf(4./9.);let(a,b)=(ts+273.15,TA+273.15);n*k/d+0.9*SB*(a*a+b*b)*(a+b)}
fn bis(mut lo:f64,mut hi:f64,f:impl Fn(f64)->f64)->f64{for _ in 0..80{let m=(lo+hi)/2.;if f(m)>0.{hi=m}else{lo=m}}(lo+hi)/2.}
struct H{name:&'static str,a:f64,d:f64,wall:f64,sb:f64}// skin area incl. base, diameter, wall, area of board that radiates/convects
// heat through skin when inside air is ti; hin covers convection + radiation inside
fn skin(h:&H,ti:f64,hin:f64)->(f64,f64){let k=0.2;let ts=bis(TA,ti.max(TA+0.001),|ts|hout(ts,h.d)*(ts-TA)-(ti-ts)/(1./hin+h.wall/k));(h.a*hout(ts,h.d)*(ts-TA),ts)}
fn closed(h:&H,p:f64,hin:f64)->(f64,f64){let ti=bis(TA,500.,|t|skin(h,t,hin).0-p);(ti,skin(h,ti,hin).1)}
struct F{name:&'static str,vmax:f64,pmax:f64}
// flow where fan curve (straight line, 85% of data sheet) meets vents + duct
fn flow(f:&F,ain:f64,aout:f64,duct:f64,kf:f64)->f64{bis(0.,f.vmax,|v|{let s=RHO/2.*((v/(0.62*ain)).powi(2)+(v/(0.62*aout)).powi(2)+3.0*(v/duct).powi(2)+kf*(v/ain).powi(2));s-0.85*f.pmax*(1.-v/f.vmax/0.92)})}
// mini 50x50x10 Sunon at 5 V: fins run the short way (width l), 57 long, fan circle r 24 overhangs the sink by l; only the fin share of the air cools the module
fn main(){let mu=1.9e-5;let ka=0.027;
 let area=|h:f64|2.*57.*1.6/2.2*h;let over=|l:f64|{let r=24.0f64;let d=l/2.;if d>=r{0.}else{2.*r*r*((d/r).acos()-(d/r)*(1.-(d/r).powi(2)).sqrt())}};
 let res=|h:f64,l:f64,v:f64|{let a=area(h)*1e-6;let dh=2.*1.6*h/(1.6+h)*1e-3;let u=v/a;let re=RHO*u*dh/mu;let xs=(l/2.*1e-3)/(dh*re*0.71);let nu=(4.5f64.powi(3)+(1.85*xs.powf(-1./3.)).powi(3)).powf(1./3.);let s=(57./2.2*2.*h*l+57.*1.6/2.2*l)*1e-6;let g=nu*ka/dh*s*0.95;let mc=RHO*CP*v;1./(mc*(1.-(-g/mc).exp()))};
 for lim in [75.0f64,85.]{for (vn,ai,ao) in [("hidden 630/800",630.,800.),("back 1095/1080",1095.,1080.),("bigger 1500/1500",1500.,1500.)]{for (h,l) in [(4.,40.),(4.,36.),(4.,32.),(5.,36.)]{print!("module limit {lim} | {vn} | fins {h}, sink {l} wide:");let du=area(h)+over(l);let share=area(h)/du;
 for (n,q,p) in [("idle",16.,5.),("15W trimmed",29.,15.),("15W all",33.,15.),("+charge",36.,15.)]{print!("  {n}");for k in [1.0f64,0.75]{let rr=0.05/0.95;let mut s=0.2f64;let mut ok=false;while s<2.5{let f=F{name:"",vmax:6.513e-3*s,pmax:37.4*s*s};let v=flow(&f,ai*1e-6,ao*1e-6,du*1e-6,6./9.)*k;let t=(q-3.2)/(RHO*CP*v);if TA+t*(1.+rr)<=55.&&TA+t*(0.5+rr)+p*(res(h,l,v*share)+0.35)<=lim{ok=true;break}s+=0.01}if ok{print!(" {:.0}%/{:.0}dB",s*100.,30.7+50.*s.log10())}else{print!(" no")}}}println!()}}}}
