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
fn flow(f:&F,ain:f64,aout:f64,duct:f64)->f64{bis(0.,f.vmax,|v|{let s=RHO/2.*((v/(0.62*ain)).powi(2)+(v/(0.62*aout)).powi(2)+3.0*(v/duct).powi(2));s-0.85*f.pmax*(1.-v/f.vmax/0.92)})}
fn main(){
 let hs=[H{name:"mini",a:0.052,d:0.119,wall:0.003,sb:0.0},H{name:"pro",a:0.107,d:0.173,wall:0.0035,sb:0.0}];
 println!("CLOSED, 20 W (inside h 6/8/10) and by handbook k 3.5 for plastic boxes");
 for h in &hs{for hin in [6.,8.,10.]{let c=closed(h,20.,hin);println!("  {} hin {hin}: inside {:.0} C (+{:.0}), skin {:.0} C",h.name,c.0,c.0-TA,c.1)}println!("  {} k=3.5: inside +{:.0} K; k=5.5: +{:.0} K; effective k of model {:.2}",h.name,20./(3.5*h.a),20./(5.5*h.a),20./(h.a*(closed(h,20.,8.).0-TA)));let _=h.sb;}
 println!("METAL SPREADER: heat out through the skin at a skin limit, perfect spread and 65% (realistic)");
 for h in &hs{for ts in [43.,48.,55.,60.]{let q=h.a*hout(ts,h.d)*(ts-TA);println!("  {} skin {ts}: {:.1} W perfect, {:.1} W at 65%",h.name,q,0.65*q)}}
 println!("FAN: flow and max heat for an exhaust air rise of 10 / 13 / 15 K");
 let l=1./3600.;let fans=[F{name:"40x10",vmax:8.9*l,pmax:1.95*9.81},F{name:"40x20",vmax:9.4*l,pmax:2.26*9.81},F{name:"60x15",vmax:23.4*l,pmax:2.43*9.81},F{name:"2x 40x20 side by side",vmax:18.8*l,pmax:2.26*9.81}];
 for f in &fans{for (ai,ao) in [(300.,300.),(500.,500.),(700.,700.),(1000.,1000.),(1500.,1500.)]{let v=flow(f,ai*1e-6,ao*1e-6,if f.vmax>12.*l{9e-4}else{6e-4});let c=RHO*CP*v;println!("  {:22} vents {ai}/{ao} mm2: {:.2} L/s ({:.1} CFM) | {:.0} / {:.0} / {:.0} W",f.name,v*1e3,v*2118.9,c*10.,c*13.,c*15.)}}
}
