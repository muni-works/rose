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
struct S{n:&'static str,vmax:f64,pmax:f64,db:f64,ai:f64,ao:f64,du:f64,rs:f64,v0:f64,skin:f64}
fn main(){let l=1./3600.;let ss=[S{n:"mini, 40x20 fan",vmax:9.4*l,pmax:22.2,db:14.9,ai:1000e-6,ao:800e-6,du:5e-4,rs:1.6,v0:1.5e-3,skin:4.6},S{n:"pro, 60x15 fan",vmax:23.4*l,pmax:23.8,db:19.8,ai:2000e-6,ao:1500e-6,du:9e-4,rs:0.94,v0:2.5e-3,skin:9.1}];
 let modes=[("40 W",40.,59.,42.,119.),("34 W",34.,52.,37.,100.),("25 W",25.,42.,28.,69.),("20 W",20.,36.,24.,58.),("15 W",15.,30.,20.,48.)];// name, module, board total, U5 over plate, U5 over strong air (40 and 25 from nogn, rest scaled)
 println!("room 35; +3 W yaw motor, +3 W charging losses; exhaust <= 55; module face <= 75; U5 <= 110; 10% recirculated");
 for s in &ss{println!("{}  vents in/out {:.0}/{:.0} mm2",s.n,s.ai*1e6,s.ao*1e6);for (m,pm,pt,upl,uair) in &modes{let p=pt+6.;for (lab,plate,skin) in [("fan",false,0.),("fan+plate",true,0.7*s.skin)]{let mut o=String::new();for k in [0.75,1.0,1.25]{// flow uncertainty
 let ok=|sp:f64|{let f=F{name:"",vmax:s.vmax*sp,pmax:s.pmax*sp*sp};let v=flow(&f,s.ai,s.ao,s.du)*k;let c=RHO*CP*v;let rc=0.1/0.9;let q=p-skin;let ex=TA+q/c*(1.+rc);let r=s.rs*(s.v0/v).powf(0.4);let mean=TA+q/c*(0.5+rc);let face=mean+pm*r;let u=if plate{mean+8.+upl}else{mean+uair};(ex<=55.&&face<=75.&&u<=110.,ex,face,u,v)};
 let mut sp=0.4;while sp<4.0&&!ok(sp).0{sp+=0.05}let r=ok(sp);if sp>=4.{o+=" | no speed works"}else{o+=&format!(" | {:.2}x, {:.1} L/s, {:.0} dBA, out {:.0} face {:.0} U5 {:.0}",sp,r.4*1e3,s.db+50.*sp.log10(),r.1,r.2,r.3)}}println!("  {m} mode ({p:.0} W in head) {lab}:{o}")}}}
}
